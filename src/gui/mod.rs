//! Interface web : application d'une page (HTML/CSS/JS embarqués) + API JSON + flux SSE.
//!
//! * Aucun JavaScript ni CSS externe : les ressources de `src/gui/assets/` sont compilées dans le binaire.
//! * La génération de projets est un *job* : le thread de travail exécute `scaffold::execute`,
//!   les événements sont conservés (rejouables) et diffusés en SSE à `/api/jobs/:id/events`.
//! * Le serveur n'écoute que sur 127.0.0.1 ; les requêtes `POST` exigent une `Origin`/`Host` locale ;
//!   la destination d'un projet est toujours `sites/<nom>` (jamais un chemin fourni par le client) ;
//!   le lint n'accepte que des chemins sous le dossier courant ou sous `sites/`.
//! * Le client n'insère jamais de texte non échappé dans le DOM (`textContent` / helper `h()`).

mod auth;
mod export;
mod jobs;

use crate::engine::{self, composer};
use crate::library::{self, RuleDraft};
use crate::parser::Rule;
use crate::profiles::Profile;
use crate::scaffold::astro::{self, PackageManager, Template, TsLevel};
use crate::scaffold::laravel::{Database, Starter};
use crate::scaffold::platform;
use crate::scaffold::projects;
use crate::scaffold::rust as rust_gen;
use crate::scaffold::theme;
use crate::scaffold::toolchain;
use crate::scaffold::tools;
use crate::scaffold::{self, Framework, Request};
use axum::{
    extract::{Path as UrlPath, Query, State},
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::{
        sse::{Event as SseEvent, KeepAlive, Sse},
        Html, IntoResponse, Response,
    },
    routing::{delete, get, post},
    Json, Router,
};
use futures_util::stream::{self, Stream};
use jobs::{lock, Job, JobStatus, Jobs};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::convert::Infallible;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Instant;

pub const DEFAULT_PORT: u16 = 3000;

const INDEX_HTML: &str = include_str!("assets/index.html");
const APP_CSS: &str = include_str!("assets/app.css");
const APP_JS: &str = include_str!("assets/app.js");
const FAVICON: &str = include_str!("assets/favicon.svg");

// ---------------------------------------------------------------------------
// Échappement HTML (utilisé pour les rares réponses HTML côté serveur)
// ---------------------------------------------------------------------------

pub fn esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            c => out.push(c),
        }
    }
    out
}

#[derive(Clone)]
struct AppState {
    port: u16,
    jobs: Arc<Jobs>,
    /// Jeton d'accès (voir [`auth`]) ; `None` : pas de contrôle (tests et intégrations en processus).
    token: Option<Arc<str>>,
}

// ---------------------------------------------------------------------------
// Utilitaires
// ---------------------------------------------------------------------------

/// Exécute un travail bloquant hors du runtime async ; une tâche interrompue donne une réponse 500, pas un panic.
async fn blocking<T: Send + 'static>(
    f: impl FnOnce() -> T + Send + 'static,
) -> Result<T, Box<Response>> {
    tokio::task::spawn_blocking(f).await.map_err(|e| {
        Box::new(error(
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("tâche interrompue : {e}"),
        ))
    })
}

async fn blocking_response(f: impl FnOnce() -> Response + Send + 'static) -> Response {
    blocking(f).await.unwrap_or_else(|r| *r)
}

async fn blocking_json(f: impl FnOnce() -> Value + Send + 'static) -> Response {
    match blocking(f).await {
        Ok(v) => Json(v).into_response(),
        Err(r) => *r,
    }
}

fn error(status: StatusCode, msg: impl std::fmt::Display) -> Response {
    (status, Json(json!({ "error": format!("{msg}") }))).into_response()
}

/// Refuse un `POST` dont l'`Origin` ou le `Host` n'est pas l'hôte local de ce serveur.
fn same_origin(headers: &HeaderMap, port: u16) -> bool {
    let allowed = [
        format!("127.0.0.1:{port}"),
        format!("localhost:{port}"),
        format!("[::1]:{port}"),
    ];
    let origin_ok = match headers.get(header::ORIGIN).and_then(|v| v.to_str().ok()) {
        None => true,
        Some(origin) => allowed.iter().any(|a| origin == format!("http://{a}")),
    };
    let host_ok = match headers.get(header::HOST).and_then(|v| v.to_str().ok()) {
        None => true,
        Some(host) => allowed.iter().any(|a| a == host),
    };
    origin_ok && host_ok
}

/// Toutes les routes (pages, API en lecture, SSE) : `Host` local obligatoire, contre le rebinding DNS
/// (un site tiers qui ferait résoudre son nom vers 127.0.0.1 ne peut rien lire). Les `POST` vérifient en plus l'`Origin`.
async fn local_host_only(
    State(st): State<AppState>,
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> Response {
    let mut host_only = HeaderMap::new();
    if let Some(h) = req.headers().get(header::HOST) {
        host_only.insert(header::HOST, h.clone());
    }
    if !same_origin(&host_only, st.port) {
        return error(StatusCode::FORBIDDEN, "hôte refusé");
    }
    next.run(req).await
}

fn denied_page() -> Response {
    let mut res = (
        StatusCode::UNAUTHORIZED,
        Html(
            "<!doctype html><meta charset=\"utf-8\"><title>AlphaRust</title>\
             <p>Accès refusé : ouvrez l'adresse complète affichée dans le terminal par <code>alpharust gui</code> \
             (elle contient <code>?token=…</code>).</p>",
        ),
    )
        .into_response();
    res.headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    res
}

/// Jeton d'accès (voir [`auth`]) : l'URL d'ouverture le dépose en cookie, puis chaque requête le présente
/// (cookie ou `X-AlphaRust-Token`). `/healthz` reste libre : il ne révèle rien.
async fn require_token(
    State(st): State<AppState>,
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> Response {
    let Some(expected) = st.token.clone() else {
        return next.run(req).await;
    };
    let path = req.uri().path().to_string();
    if path == "/healthz" {
        return next.run(req).await;
    }
    if let Some(t) = auth::from_query(req.method(), &path, req.uri().query()) {
        if auth::same(&t, &expected) {
            let mut res = Response::new(axum::body::Body::empty());
            *res.status_mut() = StatusCode::SEE_OTHER;
            res.headers_mut()
                .insert(header::LOCATION, HeaderValue::from_static("/"));
            if let Ok(v) = HeaderValue::from_str(&auth::cookie_header(&expected)) {
                res.headers_mut().insert(header::SET_COOKIE, v);
            }
            return res;
        }
    }
    match auth::presented(req.headers()) {
        Some(t) if auth::same(&t, &expected) => next.run(req).await,
        _ if path == "/" => denied_page(),
        _ => error(
            StatusCode::UNAUTHORIZED,
            "jeton d'accès manquant ou invalide",
        ),
    }
}

/// Chemin analysable : sous le dossier courant ou sous `sites/` (après résolution des liens).
fn safe_path(raw: &str) -> Result<PathBuf, String> {
    let raw = if raw.trim().is_empty() {
        "."
    } else {
        raw.trim()
    };
    let p = PathBuf::from(raw);
    let abs = if p.is_absolute() {
        p
    } else {
        std::env::current_dir().map_err(|e| e.to_string())?.join(p)
    };
    let canon = abs
        .canonicalize()
        .map_err(|_| format!("chemin introuvable : {raw}"))?;
    let mut roots = Vec::new();
    if let Ok(cwd) = std::env::current_dir().and_then(|d| d.canonicalize()) {
        roots.push(cwd);
    }
    if let Ok(s) = crate::paths::sites_dir().canonicalize() {
        roots.push(s);
    }
    if roots.iter().any(|r| canon.starts_with(r)) {
        Ok(canon)
    } else {
        Err(format!(
            "chemin refusé : {raw} (seuls le dossier courant et sites/ sont analysables)"
        ))
    }
}

/// Outils + verdict (`Err` = message d'installation) en une seule détection.
fn tools_json(req: &Request) -> (Value, Option<String>) {
    let tools = scaffold::preflight(req);
    let missing = scaffold::preflight_check(&tools)
        .err()
        .map(|e| format!("{e:#}"));
    (json!(tools), missing)
}

// ---------------------------------------------------------------------------
// Statique
// ---------------------------------------------------------------------------

fn asset(content_type: &'static str, body: &'static str) -> Response {
    (
        [
            (header::CONTENT_TYPE, HeaderValue::from_static(content_type)),
            (header::CACHE_CONTROL, HeaderValue::from_static("no-cache")),
            (
                header::HeaderName::from_static("x-content-type-options"),
                HeaderValue::from_static("nosniff"),
            ),
        ],
        body,
    )
        .into_response()
}

async fn index() -> Response {
    let mut res = Html(INDEX_HTML).into_response();
    let h = res.headers_mut();
    h.insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static(
            "default-src 'self'; img-src 'self' data:; style-src 'self'; script-src 'self'; \
             connect-src 'self'; frame-ancestors 'none'; base-uri 'none'; form-action 'self'",
        ),
    );
    h.insert(
        header::HeaderName::from_static("x-frame-options"),
        HeaderValue::from_static("DENY"),
    );
    h.insert(
        header::HeaderName::from_static("referrer-policy"),
        HeaderValue::from_static("no-referrer"),
    );
    res
}

// ---------------------------------------------------------------------------
// API : méta, doctor, plan
// ---------------------------------------------------------------------------

/// Langues du site vitrine (`--langs`), cochables dans les trois frameworks.
fn site_langs() -> Vec<Value> {
    crate::scaffold::site::all()
        .iter()
        .map(|l| json!({"id": l.code, "label": if l.rtl { format!("{} (RTL)", l.name) } else { l.name.clone() }}))
        .collect()
}

/// Composants du design kit (contrat `catalog.toml`) : mêmes noms en Starwind, CSS pur, Blade et gabarits Django.
fn component_catalog() -> Vec<Value> {
    let Some((_, raw)) = crate::scaffold::layer::files("design-kit")
        .into_iter()
        .find(|(p, _)| p == "catalog.toml")
    else {
        return Vec::new();
    };
    let Ok(doc) = toml::from_str::<toml::Value>(raw) else {
        return Vec::new();
    };
    doc.get("component")
        .and_then(toml::Value::as_array)
        .map(|list| {
            list.iter()
                .filter_map(|c| {
                    let name = c.get("name")?.as_str()?;
                    let parts = c
                        .get("parts")
                        .and_then(toml::Value::as_array)
                        .map_or(0, Vec::len);
                    Some(json!({ "name": name, "kind": c.get("kind").and_then(toml::Value::as_str).unwrap_or("css"), "parts": parts }))
                })
                .collect()
        })
        .unwrap_or_default()
}

fn framework_schema() -> Value {
    json!([
        {
            "id": "astro", "label": Framework::Astro.label(), "tool": Framework::Astro.official_tool(),
            "description": "Sites web rapides : vitrine, blog, application. Créé avec l'outil officiel Astro.",
            "options": {
                "package_manager": PackageManager::ALL.iter().map(|p| p.id()).collect::<Vec<_>>(),
                "template": Template::ALL.iter().map(|t| json!({
                    "id": t.id(),
                    "label": match t { Template::Alpharust => "Site complet AlphaRust (pages, référencement, thème clair/sombre, blog)", Template::Minimal => "Projet vide (modèle officiel d'Astro)", Template::Basics => "Exemple officiel d'Astro", Template::Blog => "Blog officiel d'Astro" },
                })).collect::<Vec<_>>(),
                "typescript": TsLevel::ALL.iter().map(|t| t.id()).collect::<Vec<_>>(),
                "integrations": astro::INTEGRATIONS.iter().map(|(n, d)| json!({"id": n, "description": d})).collect::<Vec<_>>(),
                "ui": [
                    {"id": "none", "label": "Design simple fourni avec le projet"},
                    {"id": "starwind", "label": "Tailwind + composants Starwind (boutons, menus, formulaires…)"},
                    {"id": "concordia", "label": "CSS pur, sans Tailwind (mêmes composants, jeux de couleurs au choix)"},
                ],
                "database": [
                    {"id": "none", "label": "Aucune"},
                    {"id": "sqlite", "label": "SQLite (better-sqlite3)"},
                    {"id": "postgres", "label": "PostgreSQL (pg)"},
                    {"id": "mysql", "label": "MySQL (mysql2)"},
                    {"id": "libsql", "label": "libSQL / Turso (@libsql/client)"},
                ],
                "smtp": [
                    {"id": "mailpit", "label": "Mailpit (développement, port 1025)"},
                    {"id": "gmail", "label": "Gmail"},
                    {"id": "brevo", "label": "Brevo"},
                    {"id": "mailgun", "label": "Mailgun"},
                    {"id": "ses", "label": "Amazon SES"},
                    {"id": "resend", "label": "Resend SMTP"},
                    {"id": "ovh", "label": "OVH"},
                    {"id": "custom", "label": "SMTP personnalisé"},
                    {"id": "none", "label": "Aucun (pas d'envoi)"},
                ],
                "auth_plugins": platform::AUTH_PLUGINS.iter().map(|(n, d)| json!({"id": n, "description": d})).collect::<Vec<_>>(),
                "locales": platform::LOCALES.iter().map(|(n, d)| json!({"id": n, "label": d})).collect::<Vec<_>>(),
                "site_langs": site_langs(),
                "starwind_atoms": platform::STARWIND_ATOMS,
                "css_variants": theme::VARIANTS,
                "theme_defaults": {"primary": theme::DEFAULT_PRIMARY, "secondary": theme::DEFAULT_SECONDARY, "accent": theme::DEFAULT_ACCENT},
                "presets": platform::PRESETS.iter().map(|p| {
                    let mut o = astro::AstroOptions::default();
                    p.apply(&mut o);
                    json!({"id": p.id, "label": p.label, "description": p.description, "flags": p.flags, "options": o})
                }).collect::<Vec<_>>(),
            }
        },
        {
            "id": "laravel", "label": Framework::Laravel.label(), "tool": Framework::Laravel.official_tool(),
            "description": "Applications web en PHP (comptes, base de données, administration). Créé avec l'outil officiel Laravel.",
            "options": {
                "starter": Starter::ALL.iter().map(|s| json!({"id": s.id(), "label": s.label()})).collect::<Vec<_>>(),
                "database": Database::ALL.iter().map(|d| json!({"id": d.id(), "label": match d {
                    Database::Sqlite => "SQLite",
                    Database::Mysql => "MySQL",
                    Database::Mariadb => "MariaDB",
                    Database::Pgsql => "PostgreSQL (pgsql)",
                    Database::Sqlsrv => "SQL Server (sqlsrv)",
                }})).collect::<Vec<_>>(),
                "ui": [
                    {"id": "none", "label": "Sans design (vous apportez vos styles)"},
                    {"id": "css", "label": "CSS pur, sans Tailwind"},
                    {"id": "starwind", "label": "Tailwind + composants Starwind"},
                ],
                "site_langs": site_langs(),
            }
        },
        {
            "id": "wagtail", "label": Framework::Wagtail.label(), "tool": Framework::Wagtail.official_tool(),
            "description": "Site dont les pages s'éditent depuis un espace d'administration (Python / Django). Créé avec l'outil officiel Wagtail.",
            "options": {
                "database": crate::scaffold::wagtail::WagtailDb::ALL.iter().map(|d| json!({"id": d.id(), "label": match d {
                    crate::scaffold::wagtail::WagtailDb::Sqlite => "SQLite",
                    crate::scaffold::wagtail::WagtailDb::Postgres => "PostgreSQL",
                    crate::scaffold::wagtail::WagtailDb::Mysql => "MySQL",
                }})).collect::<Vec<_>>(),
                "ui": [
                    {"id": "none", "label": "Sans design (vous apportez vos styles)"},
                    {"id": "css", "label": "CSS pur, sans Tailwind"},
                    {"id": "starwind", "label": "Tailwind + composants Starwind"},
                ],
                "site_langs": site_langs(),
            }
        },
        {
            "id": "rust", "label": Framework::Rust.label(), "tool": Framework::Rust.official_tool(),
            "description": "Programme ou bibliothèque en Rust. Créé avec l'outil officiel cargo.",
            "options": {
                "kind": ["bin", "lib"],
                "edition": ["2018", "2021", "2024"],
                "deps": rust_gen::DEPS.iter().map(|(n, f)| json!({"id": n, "features": f})).collect::<Vec<_>>(),
            }
        }
    ])
}

async fn api_meta() -> Response {
    blocking_json(|| {
        let rules = Rule::load_all().unwrap_or_default();
        let composed = composer::compose(rules.clone());
        let profiles: Vec<Value> = Profile::list()
            .unwrap_or_default()
            .into_iter()
            .map(|name| {
                let n = Profile::load(&name)
                    .map(|p| p.select(rules.clone()).len())
                    .unwrap_or(0);
                json!({ "name": name, "rules": n })
            })
            .collect();
        json!({
            "name": "AlphaRust",
            "version": env!("CARGO_PKG_VERSION"),
            "cwd": std::env::current_dir().map(|p| p.display().to_string()).unwrap_or_default(),
            "sites_dir": crate::paths::sites_dir().display().to_string(),
            "rules": composed.len(),
            "checkers": crate::checkers::catalog().len(),
            "profiles": profiles,
            "frameworks": framework_schema(),
            "components": component_catalog(),
            "modules": crate::modules::describe(),
        })
    })
    .await
}

#[derive(Deserialize)]
struct DoctorQuery {
    framework: Option<String>,
}

async fn api_doctor(Query(q): Query<DoctorQuery>) -> Response {
    let frameworks: Vec<Framework> = match q.framework.as_deref().filter(|s| !s.is_empty()) {
        None => Framework::ALL.to_vec(),
        Some(s) => match Framework::parse(s) {
            Some(f) => vec![f],
            None => return error(StatusCode::BAD_REQUEST, format!("framework inconnu : {s}")),
        },
    };
    blocking_json(move || {
        json!(frameworks
            .into_iter()
            .map(|f| {
                let (tools, missing) = tools_json(&Request::new(f, "doctor"));
                json!({ "framework": f.id(), "label": f.label(), "ready": missing.is_none(), "missing": missing, "tools": tools })
            })
            .collect::<Vec<_>>())
    })
    .await
}

/// La destination est imposée : `sites/<nom>`.
fn sanitize_request(mut req: Request) -> Request {
    req.path = None;
    req
}

async fn api_plan(
    State(st): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<Request>,
) -> Response {
    if !same_origin(&headers, st.port) {
        return error(StatusCode::FORBIDDEN, "origine refusée");
    }
    let req = sanitize_request(req);
    if let Err(e) = req.validate() {
        return error(StatusCode::UNPROCESSABLE_ENTITY, format!("{e:#}"));
    }
    blocking_response(move || match scaffold::plan(&req) {
        Ok(plan) => {
            let (tools, missing) = tools_json(&req);
            let ready = missing.is_none();
            Json(json!({
                "target": plan.target.display().to_string(),
                "steps": plan.infos(),
                "preview": plan.preview(),
                "tools": tools,
                "ready": ready,
                "missing": missing,
                "exists": plan.target.exists(),
            }))
            .into_response()
        }
        Err(e) => error(StatusCode::UNPROCESSABLE_ENTITY, format!("{e:#}")),
    })
    .await
}

// ---------------------------------------------------------------------------
// API : jobs
// ---------------------------------------------------------------------------

async fn api_job_create(
    State(st): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<Request>,
) -> Response {
    if !same_origin(&headers, st.port) {
        return error(StatusCode::FORBIDDEN, "origine refusée");
    }
    let req = sanitize_request(req);
    if let Err(e) = req.validate() {
        return error(StatusCode::UNPROCESSABLE_ENTITY, format!("{e:#}"));
    }
    let job = Job::new(
        "generate".into(),
        req.framework(),
        req.name.clone(),
        req.target().display().to_string(),
    );
    if let Err(j) = st.jobs.try_start(job.clone()) {
        return error(
            StatusCode::CONFLICT,
            format!(
                "une génération est déjà en cours ({} « {} »)",
                j.framework.label(),
                j.name
            ),
        );
    }
    let worker = job.clone();
    std::thread::spawn(move || {
        let result = scaffold::execute(&req, &mut |ev| worker.push(&ev), &worker.cancel);
        let status = match result {
            Ok(_) => JobStatus::Succeeded,
            Err(_) if worker.cancel.load(Ordering::Relaxed) => JobStatus::Cancelled,
            Err(_) => JobStatus::Failed,
        };
        worker.finish(status);
    });
    (StatusCode::ACCEPTED, Json(job.summary())).into_response()
}

async fn api_jobs(State(st): State<AppState>) -> Json<Value> {
    Json(json!(st
        .jobs
        .snapshot()
        .iter()
        .rev()
        .map(|j| j.summary())
        .collect::<Vec<_>>()))
}

async fn api_job(State(st): State<AppState>, UrlPath(id): UrlPath<String>) -> Response {
    match st.jobs.get(&id) {
        Some(j) => Json(j.summary()).into_response(),
        None => error(StatusCode::NOT_FOUND, "job introuvable"),
    }
}

/// Téléchargement ZIP du projet généré (sans `node_modules`, `vendor`, `.venv`, bases ni secrets `.env`).
async fn api_job_zip(State(st): State<AppState>, UrlPath(id): UrlPath<String>) -> Response {
    let Some(job) = st.jobs.get(&id) else {
        return error(StatusCode::NOT_FOUND, "job introuvable");
    };
    if job.status() != JobStatus::Succeeded {
        return error(
            StatusCode::CONFLICT,
            "le projet n'est téléchargeable qu'après une génération réussie",
        );
    }
    let root = PathBuf::from(&job.target);
    if !root.is_dir() {
        return error(StatusCode::NOT_FOUND, "dossier du projet introuvable");
    }
    let name = job.name.clone();
    let download_name = name.clone();
    let packed = blocking(move || export::project_zip_bytes(&root, &name)).await;
    match packed {
        Ok(Ok((bytes, _n))) => {
            let file = format!("{}.zip", download_name.replace(char::is_whitespace, "-"));
            let mut res = axum::body::Body::from(bytes).into_response();
            res.headers_mut().insert(
                header::CONTENT_TYPE,
                HeaderValue::from_static("application/zip"),
            );
            if let Ok(v) = HeaderValue::from_str(&format!("attachment; filename=\"{file}\"")) {
                res.headers_mut().insert(header::CONTENT_DISPOSITION, v);
            }
            res
        }
        Ok(Err(e)) => error(StatusCode::INTERNAL_SERVER_ERROR, format!("{e:#}")),
        Err(r) => *r,
    }
}

async fn api_job_cancel(
    State(st): State<AppState>,
    headers: HeaderMap,
    UrlPath(id): UrlPath<String>,
) -> Response {
    if !same_origin(&headers, st.port) {
        return error(StatusCode::FORBIDDEN, "origine refusée");
    }
    match st.jobs.get(&id) {
        Some(j) => {
            j.cancel.store(true, Ordering::Relaxed);
            Json(j.summary()).into_response()
        }
        None => error(StatusCode::NOT_FOUND, "job introuvable"),
    }
}

#[derive(Deserialize)]
struct EventsQuery {
    /// Reprise : index du premier événement à envoyer.
    from: Option<usize>,
}

/// Flux SSE : rejoue les événements déjà émis puis diffuse les suivants ; se termine avec le job.
async fn api_job_events(
    State(st): State<AppState>,
    UrlPath(id): UrlPath<String>,
    Query(q): Query<EventsQuery>,
    headers: HeaderMap,
) -> Response {
    let Some(job) = st.jobs.get(&id) else {
        return error(StatusCode::NOT_FOUND, "job introuvable");
    };
    let from = q
        .from
        .or_else(|| {
            headers
                .get("last-event-id")
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.parse::<usize>().ok())
                .map(|i| i + 1)
        })
        .unwrap_or(0);
    let rx = job.subscribe();
    let s: std::pin::Pin<Box<dyn Stream<Item = Result<SseEvent, Infallible>> + Send>> = Box::pin(
        stream::unfold(
            (job, rx, from, false),
            |(job, mut rx, mut idx, closed)| async move {
                if closed {
                    return None;
                }
                loop {
                    let next = lock(&job.events).get(idx).cloned();
                    if let Some(text) = next {
                        let ev = SseEvent::default().id(idx.to_string()).data(text);
                        idx += 1;
                        return Some((Ok(ev), (job, rx, idx, false)));
                    }
                    if job.status() != JobStatus::Running {
                        // tous les événements sont partis : message de clôture
                        let end = SseEvent::default().event("end").data(
                            json!({ "status": job.status().as_str(), "elapsed_ms": *lock(&job.elapsed_ms) })
                                .to_string(),
                        );
                        return Some((Ok(end), (job, rx, idx, true)));
                    }
                    if rx.changed().await.is_err() {
                        return None;
                    }
                }
            },
        ),
    );
    Sse::new(s).keep_alive(KeepAlive::default()).into_response()
}

// ---------------------------------------------------------------------------
// API : projets, lint, règles
// ---------------------------------------------------------------------------

async fn api_projects() -> Response {
    blocking_json(|| {
        let dir = crate::paths::sites_dir();
        let mut out: Vec<Value> = Vec::new();
        if let Ok(rd) = std::fs::read_dir(&dir) {
            for e in rd.flatten() {
                let p = e.path();
                if !p.is_dir() {
                    continue;
                }
                let name = e.file_name().to_string_lossy().into_owned();
                match projects::inspect(&p) {
                    Some(info) => {
                        let manifest = std::fs::read_to_string(p.join(scaffold::MANIFEST))
                            .ok()
                            .and_then(|t| serde_json::from_str::<Value>(&t).ok());
                        let mut v = serde_json::to_value(&info).unwrap_or(Value::Null);
                        v["generated"] = json!(true);
                        v["created"] = json!(info.created_at);
                        v["official_tool"] = manifest
                            .as_ref()
                            .and_then(|m| m.get("official_tool"))
                            .cloned()
                            .unwrap_or(Value::Null);
                        out.push(v);
                    }
                    None => out.push(json!({
                        "name": name,
                        "path": p.display().to_string(),
                        "generated": false,
                        "framework": null,
                        "tasks": [],
                        "features": [],
                    })),
                }
            }
        }
        out.sort_by(|a, b| a["name"].as_str().cmp(&b["name"].as_str()));
        json!({ "dir": dir.display().to_string(), "projects": out })
    })
    .await
}

/// Lance une tâche (install, build, check, test, lint, update) sur un projet généré, sous forme de job.
async fn api_project_task(
    State(st): State<AppState>,
    headers: HeaderMap,
    UrlPath((name, task)): UrlPath<(String, String)>,
) -> Response {
    if !same_origin(&headers, st.port) {
        return error(StatusCode::FORBIDDEN, "origine refusée");
    }
    let Some(task) = projects::Task::parse(&task) else {
        return error(StatusCode::NOT_FOUND, format!("tâche inconnue `{task}`"));
    };
    if task.is_long_running() {
        return error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "le serveur de développement se lance en CLI : alpharust run <projet> dev",
        );
    }
    // le nom est un dossier de sites/ : jamais un chemin
    if name.contains('/') || name.contains('\\') || name.starts_with('.') {
        return error(StatusCode::BAD_REQUEST, "nom de projet invalide");
    }
    let project = match projects::resolve(&crate::paths::sites_dir(), &name) {
        Ok(p) => p,
        Err(e) => return error(StatusCode::NOT_FOUND, format!("{e:#}")),
    };
    if let Err(e) = projects::command(&project, task) {
        return error(StatusCode::UNPROCESSABLE_ENTITY, format!("{e:#}"));
    }
    let job = Job::new(
        format!("task:{}", task.id()),
        project.framework,
        project.name.clone(),
        project.path.clone(),
    );
    if let Err(j) = st.jobs.try_start(job.clone()) {
        return error(
            StatusCode::CONFLICT,
            format!("une tâche est déjà en cours ({} « {} »)", j.kind, j.name),
        );
    }
    let worker = job.clone();
    std::thread::spawn(move || {
        let result = projects::run(&project, task, &mut |ev| worker.push(&ev), &worker.cancel);
        let status = match result {
            Ok(_) => JobStatus::Succeeded,
            Err(_) if worker.cancel.load(Ordering::Relaxed) => JobStatus::Cancelled,
            Err(_) => JobStatus::Failed,
        };
        worker.finish(status);
    });
    (StatusCode::ACCEPTED, Json(job.summary())).into_response()
}

#[derive(Deserialize)]
struct ThemeQuery {
    primary: String,
    secondary: String,
    accent: String,
}

/// Contrôle WCAG d'un thème (aperçu en direct du formulaire de génération).
async fn api_theme_check(Json(q): Json<ThemeQuery>) -> Response {
    let t = theme::ThemeColors {
        primary: q.primary,
        secondary: q.secondary,
        accent: q.accent,
    };
    match t.reports() {
        Ok(r) => Json(json!({ "colors": r })).into_response(),
        Err(e) => error(StatusCode::UNPROCESSABLE_ENTITY, format!("{e:#}")),
    }
}

#[derive(Deserialize)]
struct LintQuery {
    path: Option<String>,
    profile: Option<String>,
}

fn run_lint(q: &LintQuery) -> Result<(PathBuf, engine::LintReport, u128), (StatusCode, String)> {
    let path =
        safe_path(q.path.as_deref().unwrap_or(".")).map_err(|e| (StatusCode::BAD_REQUEST, e))?;
    let profile = q.profile.clone().filter(|p| !p.is_empty());
    let t = Instant::now();
    engine::lint(&path, profile.as_deref())
        .map(|r| (path, r, t.elapsed().as_millis()))
        .map_err(|e| (StatusCode::BAD_REQUEST, format!("{e:#}")))
}

async fn api_lint(Query(q): Query<LintQuery>) -> Response {
    blocking_response(move || match run_lint(&q) {
        Ok((path, r, ms)) => Json(json!({
            "path": path.display().to_string(),
            "profile": r.profile,
            "files_scanned": r.files_scanned,
            "rules_used": r.rules_used,
            "elapsed_ms": ms,
            "counts": {
                "error": r.count("error"),
                "warning": r.count("warning"),
                "info": r.count("info"),
            },
            "skipped": r.skipped,
            "suppressed": r.suppressed.len(),
            "violations": r.violations,
        }))
        .into_response(),
        Err((status, msg)) => error(status, msg),
    })
    .await
}

async fn api_sarif(Query(q): Query<LintQuery>) -> Response {
    blocking_response(move || match run_lint(&q) {
        Ok((_, r, _)) => (
            [
                (header::CONTENT_TYPE, "application/sarif+json"),
                (
                    header::CONTENT_DISPOSITION,
                    "attachment; filename=\"alpharust.sarif\"",
                ),
            ],
            crate::sarif::to_sarif(&r.violations),
        )
            .into_response(),
        Err((status, msg)) => error(status, msg),
    })
    .await
}

fn rule_summary(r: &Rule) -> Value {
    json!({
        "id": r.id,
        "name": r.name,
        "category": r.id.split('/').next().unwrap_or(""),
        "source": if r.id.starts_with("user/") { library::SOURCE_USER } else { library::SOURCE_REPO },
        "severity": r.severity,
        "apply": r.apply,
        "kind": r.kind(),
        "message": r.display_message(),
    })
}

async fn api_rules() -> Response {
    blocking_json(|| {
        let rules = composer::compose(Rule::load_all().unwrap_or_default());
        json!(rules.iter().map(rule_summary).collect::<Vec<_>>())
    })
    .await
}

async fn api_rule(Query(q): Query<HashMap<String, String>>) -> Response {
    let id = q.get("id").cloned().unwrap_or_default();
    blocking_response(move || {
        let rules = Rule::load_all().unwrap_or_default();
        match rules.iter().find(|r| r.id == id) {
            Some(r) => {
                let mut v = rule_summary(r);
                v["pattern"] = json!(r.pattern);
                v["checker"] = json!(r.checker);
                v["scope"] = json!(r.scope);
                v["args"] = json!(r.args);
                v["description"] = json!(r.description);
                v["examples"] = json!({ "bad": r.examples.bad, "good": r.examples.good });
                Json(v).into_response()
            }
            None => error(StatusCode::NOT_FOUND, format!("règle introuvable : {id}")),
        }
    })
    .await
}

async fn api_checkers() -> Json<Value> {
    Json(json!(crate::checkers::catalog()
        .iter()
        .map(|(n, d)| json!({ "name": n, "description": d }))
        .collect::<Vec<_>>()))
}

// ---------------------------------------------------------------------------
// API : atelier (starters, règles, profils, outils)
// ---------------------------------------------------------------------------

/// Les `POST` / `DELETE` de l'atelier : origine locale vérifiée, travail sur le disque hors du runtime async.
macro_rules! guard_origin {
    ($st:expr, $headers:expr) => {
        if !same_origin(&$headers, $st.port) {
            return error(StatusCode::FORBIDDEN, "origine refusée");
        }
    };
}

fn bad_request(e: impl std::fmt::Display) -> Response {
    error(StatusCode::UNPROCESSABLE_ENTITY, e)
}

async fn api_library() -> Response {
    blocking_json(|| {
        let user = crate::paths::user_dir();
        let root = crate::paths::root();
        let repo_ok = root.join("rules").is_dir() && root.join("profiles").is_dir();
        json!({
            "user_dir": user.display().to_string(),
            "repo_dir": root.display().to_string(),
            "can_promote": repo_ok,
            "starters": library::list_starters(&user, &root)
                .iter()
                .map(library::Starter::summary)
                .collect::<Vec<_>>(),
            "profiles": library::profiles_info(&user, &crate::paths::profiles_dir()),
        })
    })
    .await
}

#[derive(Deserialize)]
struct StarterBody {
    id: String,
    label: String,
    #[serde(default)]
    description: String,
    request: Value,
}

async fn api_starter_save(
    State(st): State<AppState>,
    headers: HeaderMap,
    Json(b): Json<StarterBody>,
) -> Response {
    guard_origin!(st, headers);
    blocking_response(move || {
        match library::save_starter(
            &crate::paths::user_dir(),
            &b.id,
            &b.label,
            &b.description,
            &b.request,
        ) {
            Ok(s) => (StatusCode::CREATED, Json(s.summary())).into_response(),
            Err(e) => bad_request(format!("{e:#}")),
        }
    })
    .await
}

async fn api_starter_delete(
    State(st): State<AppState>,
    headers: HeaderMap,
    UrlPath(id): UrlPath<String>,
) -> Response {
    guard_origin!(st, headers);
    blocking_response(
        move || match library::delete_starter(&crate::paths::user_dir(), &id) {
            Ok(()) => Json(json!({ "ok": true })).into_response(),
            Err(e) => error(StatusCode::NOT_FOUND, format!("{e:#}")),
        },
    )
    .await
}

#[derive(Deserialize)]
struct PromoteBody {
    kind: String,
    id: String,
}

async fn api_promote(
    State(st): State<AppState>,
    headers: HeaderMap,
    Json(b): Json<PromoteBody>,
) -> Response {
    guard_origin!(st, headers);
    blocking_response(move || {
        match library::promote(
            &crate::paths::user_dir(),
            &crate::paths::root(),
            &b.kind,
            &b.id,
        ) {
            Ok(path) => Json(json!({ "path": path })).into_response(),
            Err(e) => bad_request(format!("{e:#}")),
        }
    })
    .await
}

#[derive(Deserialize)]
struct RuleTestBody {
    rule: RuleDraft,
    #[serde(default)]
    sample: String,
    #[serde(default)]
    file: String,
}

async fn api_rule_test(
    State(st): State<AppState>,
    headers: HeaderMap,
    Json(b): Json<RuleTestBody>,
) -> Response {
    guard_origin!(st, headers);
    blocking_response(
        move || match library::test_rule(&b.rule, &b.sample, &b.file) {
            Ok(hits) => Json(json!({ "matches": hits })).into_response(),
            Err(e) => bad_request(format!("{e:#}")),
        },
    )
    .await
}

async fn api_rule_save(
    State(st): State<AppState>,
    headers: HeaderMap,
    Json(draft): Json<RuleDraft>,
) -> Response {
    guard_origin!(st, headers);
    blocking_response(
        move || match library::save_rule(&crate::paths::user_dir(), &draft) {
            Ok(id) => (StatusCode::CREATED, Json(json!({ "id": id }))).into_response(),
            Err(e) => bad_request(format!("{e:#}")),
        },
    )
    .await
}

async fn api_rule_delete(
    State(st): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    guard_origin!(st, headers);
    let id = q.get("id").cloned().unwrap_or_default();
    blocking_response(
        move || match library::delete_rule(&crate::paths::user_dir(), &id) {
            Ok(()) => Json(json!({ "ok": true })).into_response(),
            Err(e) => error(StatusCode::NOT_FOUND, format!("{e:#}")),
        },
    )
    .await
}

#[derive(Deserialize)]
struct ProfileBody {
    name: String,
    #[serde(default)]
    description: String,
    rules: Vec<String>,
}

async fn api_profile_save(
    State(st): State<AppState>,
    headers: HeaderMap,
    Json(b): Json<ProfileBody>,
) -> Response {
    guard_origin!(st, headers);
    blocking_response(move || {
        match library::save_profile(&crate::paths::user_dir(), &b.name, &b.description, &b.rules) {
            Ok(()) => (StatusCode::CREATED, Json(json!({ "name": b.name }))).into_response(),
            Err(e) => bad_request(format!("{e:#}")),
        }
    })
    .await
}

async fn api_profile_delete(
    State(st): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    guard_origin!(st, headers);
    let name = q.get("name").cloned().unwrap_or_default();
    blocking_response(
        move || match library::delete_profile(&crate::paths::user_dir(), &name) {
            Ok(()) => Json(json!({ "ok": true })).into_response(),
            Err(e) => error(StatusCode::NOT_FOUND, format!("{e:#}")),
        },
    )
    .await
}

/// Installe Node.js (nvm, fnm ou Volta) : un job comme une génération, suivi par le même flux d'événements.
async fn api_tools_install(State(st): State<AppState>, headers: HeaderMap) -> Response {
    guard_origin!(st, headers);
    let job = Job::new(
        "install".into(),
        Framework::Astro,
        "Node.js".into(),
        String::new(),
    );
    if let Err(j) = st.jobs.try_start(job.clone()) {
        return error(
            StatusCode::CONFLICT,
            format!("une tâche est déjà en cours ({} « {} »)", j.kind, j.name),
        );
    }
    let worker = job.clone();
    std::thread::spawn(move || {
        let note = |message: String| worker.push(&scaffold::Event::Note { message });
        let result = toolchain::install(&tools::NODE, &worker.cancel, &mut |l| note(l.to_string()));
        let status = match result {
            Ok(m) => {
                note(m);
                JobStatus::Succeeded
            }
            Err(e) => {
                worker.push(&scaffold::Event::Failed {
                    message: format!("{e:#}"),
                    step: None,
                });
                if worker.cancel.load(Ordering::Relaxed) {
                    JobStatus::Cancelled
                } else {
                    JobStatus::Failed
                }
            }
        };
        worker.finish(status);
    });
    (StatusCode::ACCEPTED, Json(job.summary())).into_response()
}

// ---------------------------------------------------------------------------
// Routeur
// ---------------------------------------------------------------------------

/// Routeur sans jeton d'accès : tests et intégrations en processus. `alpharust gui` passe par
/// [`router_with_token`].
pub fn router(port: u16) -> Router {
    router_with_token(port, None)
}

pub fn router_with_token(port: u16, token: Option<String>) -> Router {
    let state = AppState {
        port,
        jobs: Arc::new(Jobs::default()),
        token: token.map(Arc::from),
    };
    Router::new()
        .route("/", get(index))
        .route(
            "/assets/app.css",
            get(|| async { asset("text/css; charset=utf-8", APP_CSS) }),
        )
        .route(
            "/assets/app.js",
            get(|| async { asset("text/javascript; charset=utf-8", APP_JS) }),
        )
        .route(
            "/favicon.svg",
            get(|| async { asset("image/svg+xml", FAVICON) }),
        )
        .route("/api/meta", get(api_meta))
        .route("/api/doctor", get(api_doctor))
        .route("/api/plan", post(api_plan))
        .route("/api/jobs", get(api_jobs).post(api_job_create))
        .route("/api/jobs/{id}", get(api_job))
        .route("/api/jobs/{id}/cancel", post(api_job_cancel))
        .route("/api/jobs/{id}/events", get(api_job_events))
        .route("/api/jobs/{id}/zip", get(api_job_zip))
        .route("/api/projects", get(api_projects))
        .route("/api/projects/{name}/tasks/{task}", post(api_project_task))
        .route("/api/theme/check", post(api_theme_check))
        .route("/api/lint", get(api_lint))
        .route("/api/sarif", get(api_sarif))
        .route("/api/rule", get(api_rule).delete(api_rule_delete))
        .route("/api/rules/test", post(api_rule_test))
        .route("/api/rules", get(api_rules).post(api_rule_save))
        .route("/api/checkers", get(api_checkers))
        .route("/api/library", get(api_library))
        .route("/api/starters", post(api_starter_save))
        .route("/api/starters/{id}", delete(api_starter_delete))
        .route("/api/promote", post(api_promote))
        .route("/api/profiles", post(api_profile_save))
        .route("/api/profile", delete(api_profile_delete))
        .route("/api/tools/install", post(api_tools_install))
        .route("/healthz", get(|| async { "ok" }))
        .layer(axum::middleware::from_fn_with_state(
            state.clone(),
            require_token,
        ))
        .layer(axum::middleware::from_fn_with_state(
            state.clone(),
            local_host_only,
        ))
        .with_state(state)
}

pub async fn run(port: u16) -> anyhow::Result<()> {
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let token = auth::new_token()?;
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .map_err(|e| anyhow::anyhow!("impossible d'écouter sur {addr} : {e}"))?;
    println!("AlphaRust GUI running at http://{addr}/?token={token}");
    println!(
        "Ouvrez cette adresse complète : le jeton protège l'accès (cookie, puis redirection)."
    );
    axum::serve(listener, router_with_token(port, Some(token))).await?;
    Ok(())
}

#[cfg(test)]
mod unit {
    use super::*;

    #[test]
    fn esc_escapes_all_special_characters() {
        assert_eq!(
            esc("<a href=\"x\">&'"),
            "&lt;a href=&quot;x&quot;&gt;&amp;&#39;"
        );
    }

    #[test]
    fn origin_and_host_checks() {
        let mut h = HeaderMap::new();
        assert!(same_origin(&h, 3000));
        h.insert(header::ORIGIN, "http://localhost:3000".parse().unwrap());
        assert!(same_origin(&h, 3000));
        h.insert(header::HOST, "evil.example:3000".parse().unwrap());
        assert!(!same_origin(&h, 3000), "DNS rebinding");
        h.insert(header::HOST, "127.0.0.1:3000".parse().unwrap());
        // alpharust-ignore: no-hardcoded-urls
        h.insert(header::ORIGIN, "http://evil.example".parse().unwrap());
        assert!(!same_origin(&h, 3000));
    }

    #[test]
    fn safe_path_rejects_outside_roots() {
        assert!(safe_path("").is_ok());
        assert!(safe_path(".").is_ok());
        assert!(safe_path("/etc").is_err());
        assert!(safe_path("../../../../etc").is_err());
        assert!(safe_path("/definitely/not/here").is_err());
    }
}
