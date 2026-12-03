//! Exécution des étapes : commandes externes et actions internes (couche, patchs, manifeste, git, lint).

use super::astro::{PackageManager, TsLevel};
use super::exec::{self, Cmd, Cwd};
use super::laravel::Database;
use super::layer::{self, Ctx};
use super::platform::Db;
use super::{Action, DesignTarget, Internal, LintSummary, Options, Plan, Request, Step, MANIFEST};
use crate::generators::Vars;
use anyhow::{anyhow, bail, Context, Result};
use serde_json::{json, Value};
use std::fs;
use std::path::Path;
use std::sync::atomic::AtomicBool;

mod gettext;
mod git;
mod icons;
mod tailwind;

use gettext::compile_messages;
pub use gettext::{compile_mo, parse_po};
use git::git_init;
pub use git::{ensure_gitignore, LOCAL_ONLY};
use icons::site_icons;
pub use icons::valid_icon_set;
use tailwind::tailwind_standalone;
pub use tailwind::{sha256_file, tailwind_asset, tailwind_sha256, TAILWIND_VERSION};

/// État partagé entre les étapes.
pub struct State {
    pub ctx: Ctx,
    pub lint: Option<LintSummary>,
}

impl State {
    pub fn new(req: &Request, plan: &Plan) -> Result<State> {
        Ok(State {
            ctx: build_ctx(req, plan)?,
            lint: None,
        })
    }
}

/// Variables et drapeaux de la couche de templates.
pub fn build_ctx(req: &Request, plan: &Plan) -> Result<Ctx> {
    let vars = Vars::new(&req.name)?;
    let mut ctx = Ctx::default();
    ctx.var("name", &vars.name)
        .var("slug", &vars.slug)
        .var("pkg", &vars.pkg)
        .var("title", &vars.title)
        .var("upper", &vars.upper)
        .var("year", current_year().to_string())
        .var("folder", req.folder())
        .var("target", plan.target.display().to_string())
        .var("version", env!("CARGO_PKG_VERSION"));
    ctx.flag("install", req.install);
    ctx.flag(req.framework().id(), true);
    match &req.options {
        Options::Astro(o) => {
            let pm = o.package_manager;
            let (lock, ci) = match pm {
                PackageManager::Pnpm => ("pnpm-lock.yaml", "pnpm install --frozen-lockfile"),
                PackageManager::Yarn => ("yarn.lock", "yarn install --frozen-lockfile"),
                PackageManager::Bun => ("bun.lock", "bun install --frozen-lockfile"),
                PackageManager::Npm => ("package-lock.json", "npm ci"),
            };
            ctx.var("lockfile", lock).var("install_ci", ci);
            ctx.flag("pnpm", pm == PackageManager::Pnpm);
            ctx.flag("bun", pm == PackageManager::Bun);
            ctx.flag(
                "corepack",
                matches!(pm, PackageManager::Pnpm | PackageManager::Yarn),
            );
            ctx.var("kit", o.kit_label())
                .var("engine", o.engine_label())
                .var("theme_prefix", o.theme_prefix());
            ctx.var("pm", o.package_manager.id())
                .var("run", o.package_manager.run_prefix())
                .var("install_cmd", o.package_manager.install_cmd())
                .var("template", o.template.id())
                .var("typescript", o.typescript.id())
                .var("site", o.site.clone().unwrap_or_default());
            for (k, on) in o.flags(req.install) {
                ctx.flag(k, on);
            }
            let db_name = vars.slug.replace('-', "_");
            let default_url = match o.database {
                // identifiants de développement local uniquement
                Db::Postgres => {
                    let creds = format!("{DEV_PG_USER}:{DEV_PG_USER}");
                    format!("postgresql://{creds}@localhost:5432/{db_name}")
                }
                Db::Mysql => format!("mysql://root@localhost:3306/{db_name}"),
                Db::Libsql => format!("file:./data/{db_name}.db"),
                _ => format!("./data/{db_name}.db"),
            };
            let local = o.db_url.clone().unwrap_or(default_url);
            let test = match o.database {
                Db::Postgres | Db::Mysql => match local.rsplit_once('/') {
                    Some((head, base)) => {
                        format!("{head}/{}_test", base.split('?').next().unwrap_or(base))
                    }
                    None => local.clone(),
                },
                _ => ":memory:".to_string(),
            };
            ctx.var("db_url", local)
                .var("db_url_test", test)
                .var("db_name", db_name)
                .var("secret", random_secret()?)
                .var("dialect", o.database.dialect())
                .var("drizzle_dialect", o.database.drizzle_dialect())
                .var(
                    "locales_ts",
                    o.locales()
                        .iter()
                        .map(|l| format!("'{l}'"))
                        .collect::<Vec<_>>()
                        .join(", "),
                )
                .var("default_locale", o.default_locale().unwrap_or("fr"));
        }
        Options::Laravel(o) => {
            ctx.var("database", o.starter.id());
            for (k, on) in o.flags() {
                ctx.flag(k, on);
            }
        }
        Options::Wagtail(o) => {
            ctx.flag("ui", o.ui);
            ctx.flag("starwind", o.ui && o.starwind);
            ctx.flag("auth", o.ui && o.auth);
            for (k, on) in super::site::flags(&o.langs) {
                ctx.flag(k, on);
            }
        }
        Options::Rust(o) => {
            ctx.flag("bin", o.kind == super::rust::CrateKind::Bin);
            ctx.flag("lib", o.kind == super::rust::CrateKind::Lib);
        }
    }
    ctx.flag("smtp", req.effective_smtp().is_some());
    // un drapeau `mod_<id>` par module du site : les templates l'utilisent pour inclure ou retirer ses pages
    let active = req.active_modules();
    for m in crate::modules::MODULES {
        ctx.flag(&format!("mod_{}", m.id), active.iter().any(|a| a == m.id));
    }
    Ok(ctx)
}

/// Secret aléatoire (64 caractères hexadécimaux) pour `BETTER_AUTH_SECRET`. Sans source d'aléa du système,
/// la génération échoue : jamais de secret dérivé de l'heure, donc devinable.
fn random_secret() -> Result<String> {
    let mut buf = [0u8; 32];
    getrandom::fill(&mut buf).map_err(|e| {
        anyhow!("aucune source d'aléa du système pour générer le secret d'authentification : {e}")
    })?;
    Ok(buf.iter().map(|b| format!("{b:02x}")).collect())
}

fn current_year() -> i64 {
    civil(unix_now()).0
}

fn unix_now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// (année, mois, jour, heure, minute, seconde) UTC depuis un timestamp Unix.
pub fn civil(ts: i64) -> (i64, u32, u32, u32, u32, u32) {
    let days = ts.div_euclid(86_400);
    let secs = ts.rem_euclid(86_400);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = if m <= 2 { y + 1 } else { y };
    (
        y,
        m,
        d,
        (secs / 3600) as u32,
        ((secs % 3600) / 60) as u32,
        (secs % 60) as u32,
    )
}

pub fn iso_now() -> String {
    let (y, mo, d, h, mi, s) = civil(unix_now());
    format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}Z")
}

/// Nombre maximal de fichiers listés dans le rapport.
const MAX_LISTED_FILES: usize = 20_000;

/// Fichiers du projet (chemins relatifs triés), sans dossiers de dépendances ni de build.
/// Une liste trop longue est tronquée **en le disant** (dernière entrée).
pub fn list_files(target: &Path) -> Vec<String> {
    const SKIP: &[&str] = &[
        "node_modules",
        ".git",
        "vendor",
        ".venv",
        "target",
        "dist",
        ".astro",
        "__pycache__",
        ".cache",
        ".pytest_cache",
    ];
    let mut out = Vec::new();
    let mut truncated = false;
    for e in walkdir::WalkDir::new(target)
        .sort_by_file_name()
        .into_iter()
        .filter_entry(|e| {
            e.depth() == 0
                || !e.file_type().is_dir()
                || !SKIP.contains(&e.file_name().to_string_lossy().as_ref())
        })
        .filter_map(std::result::Result::ok)
    {
        if e.file_type().is_file() {
            if out.len() >= MAX_LISTED_FILES {
                truncated = true;
                break;
            }
            if let Ok(rel) = e.path().strip_prefix(target) {
                out.push(rel.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    out.sort();
    if truncated {
        out.push(format!("… liste tronquée à {MAX_LISTED_FILES} fichiers"));
    }
    out
}

fn short_tail(tail: &[String]) -> String {
    let n = tail.len().saturating_sub(8);
    tail[n..].join("\n")
}

/// Exécute une étape ; renvoie une note éventuelle.
pub fn run_step(
    req: &Request,
    plan: &Plan,
    step: &Step,
    state: &mut State,
    cancel: &AtomicBool,
    on_line: &mut dyn FnMut(&str),
) -> Result<Option<String>> {
    match &step.action {
        Action::Run(cmd) => run_cmd(plan, cmd, cancel, on_line).map(|_| None),
        Action::Do(what) => run_internal(req, plan, what, state, cancel, on_line),
    }
}

fn run_cmd(
    plan: &Plan,
    cmd: &Cmd,
    cancel: &AtomicBool,
    on_line: &mut dyn FnMut(&str),
) -> Result<()> {
    let cwd = match cmd.cwd {
        // `-p demo` : le parent de `demo` est le chemin vide, c'est-à-dire le dossier courant
        Cwd::Parent => plan
            .target
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .map(Path::to_path_buf)
            .unwrap_or_else(|| ".".into()),
        Cwd::Project => plan.target.clone(),
    };
    if !cwd.is_dir() {
        bail!("dossier de travail introuvable : {}", cwd.display());
    }
    on_line(&format!("$ {}", cmd.display()));
    let outcome = exec::run(
        &cmd.program,
        &cmd.args,
        &cwd,
        cancel,
        exec::step_timeout(),
        on_line,
    )
    .map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            anyhow!(
                "outil introuvable : `{}` (installer l'outil ou lancer `alpharust doctor`)",
                cmd.program
            )
        } else {
            anyhow!("impossible de lancer `{}` : {}", cmd.program, e)
        }
    })?;
    if outcome.cancelled {
        bail!("annulé");
    }
    if outcome.timed_out {
        bail!(
            "délai dépassé ({} s) — variable ALPHARUST_STEP_TIMEOUT pour l'augmenter",
            exec::step_timeout().as_secs()
        );
    }
    if !outcome.success {
        bail!(
            "`{}` a échoué (code {}){}",
            cmd.display(),
            outcome
                .code
                .map(|c| c.to_string())
                .unwrap_or_else(|| "signal".into()),
            if outcome.tail.is_empty() {
                String::new()
            } else {
                format!("\n{}", short_tail(&outcome.tail))
            }
        );
    }
    Ok(())
}

fn run_internal(
    req: &Request,
    plan: &Plan,
    what: &Internal,
    state: &mut State,
    cancel: &AtomicBool,
    on_line: &mut dyn FnMut(&str),
) -> Result<Option<String>> {
    let target = &plan.target;
    match what {
        Internal::Prepare => prepare(req, target, on_line).map(Some),
        Internal::Mkdir => {
            fs::create_dir_all(target)
                .with_context(|| format!("création de {}", target.display()))?;
            Ok(None)
        }
        Internal::Layer(names) => {
            let applied = layer::apply(names, &state.ctx, target)?;
            for f in &applied.written {
                on_line(&format!("+ {f}"));
            }
            for f in &applied.replaced {
                on_line(&format!("~ {f} (fichier officiel remplacé)"));
            }
            for f in &applied.kept {
                on_line(&format!("= {f} (fichier officiel conservé)"));
            }
            for f in &applied.deleted {
                on_line(&format!("- {f} (fichier officiel remplacé par une route)"));
            }
            let mut summary = format!(
                "{} créé(s), {} remplacé(s), {} conservé(s)",
                applied.written.len(),
                applied.replaced.len(),
                applied.kept.len()
            );
            if !applied.deleted.is_empty() {
                summary.push_str(&format!(", {} supprimé(s)", applied.deleted.len()));
            }
            Ok(Some(summary))
        }
        Internal::AstroTsconfig(level) => patch_tsconfig(target, *level).map(Some),
        Internal::AstroSite(url) => patch_astro_site(target, url).map(Some),
        Internal::AstroPaths => patch_tsconfig_paths(target).map(Some),
        Internal::AstroConfig {
            ssr,
            locales,
            icons,
        } => patch_astro_config(target, *ssr, locales, *icons).map(Some),
        Internal::CssTheme(t, prefix) => write_css_theme(target, t, prefix).map(Some),
        Internal::DesignTheme(t, dt) => write_design_theme(target, t, *dt).map(Some),
        Internal::StarwindConfig => patch_starwind_config(target).map(Some),
        Internal::DesignKit(dt) => write_design_kit(target, *dt).map(Some),
        Internal::WagtailDesign(starwind, langs) => {
            patch_wagtail_design(target, &req.name, *starwind, langs).map(Some)
        }
        Internal::CompileMessages => compile_messages(target).map(Some),
        Internal::SiteIcons(set) => site_icons(target, set, cancel, on_line).map(Some),
        Internal::TailwindStandalone => {
            tailwind_standalone(target, &req.name, cancel, on_line).map(Some)
        }
        Internal::PackageScripts(scripts) => patch_package_scripts(target, scripts).map(Some),
        Internal::NpmAllowScripts(pkgs) => patch_allow_scripts(target, pkgs).map(Some),
        Internal::LaravelEnv(db) => patch_laravel_env(target, *db, &req.name).map(Some),
        Internal::WagtailEnv(db) => patch_wagtail_env(target, *db, &req.name).map(Some),
        Internal::SmtpEnv => patch_smtp_env(target, req).map(Some),
        Internal::LaravelRoutes => patch_laravel_routes(target).map(Some),
        Internal::WriteManifest => write_manifest(req, target).map(|_| None),
        Internal::GitInit => git_init(target, cancel, on_line).map(Some),
        Internal::Lint => lint(target, state, on_line).map(Some),
        Internal::Freeze => freeze(target, cancel, on_line).map(Some),
        Internal::Requirements(pkgs) => append_requirements(target, pkgs).map(Some),
    }
}

/// Contrôle la destination ; supprime un ancien projet AlphaRust si `force`.
fn prepare(req: &Request, target: &Path, on_line: &mut dyn FnMut(&str)) -> Result<String> {
    if target.parent().is_none() || target.file_name().is_none() {
        bail!("destination invalide : {}", target.display());
    }
    if target.exists() {
        if !target.is_dir() {
            bail!("{} existe et n'est pas un dossier", target.display());
        }
        let empty = fs::read_dir(target)?.next().is_none();
        if empty {
            // les outils officiels (cargo new…) veulent créer le dossier eux-mêmes
            if !matches!(req.options, Options::Wagtail(_)) {
                fs::remove_dir(target)?;
            }
        } else if !req.force {
            bail!(
                "{} existe déjà et n'est pas vide (utiliser --force pour remplacer un projet AlphaRust existant)",
                target.display()
            );
        } else if !target.join(MANIFEST).is_file() {
            bail!(
                "{} n'est pas un projet généré par AlphaRust ({} absent) : suppression refusée",
                target.display(),
                MANIFEST
            );
        } else {
            on_line(&format!(
                "suppression de l'ancien projet {}",
                target.display()
            ));
            fs::remove_dir_all(target)
                .with_context(|| format!("suppression de {}", target.display()))?;
        }
    }
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent).with_context(|| format!("création de {}", parent.display()))?;
    }
    Ok(format!("destination prête : {}", target.display()))
}

fn read_json(path: &Path) -> Result<Value> {
    let text =
        fs::read_to_string(path).with_context(|| format!("lecture de {}", path.display()))?;
    serde_json::from_str(&text)
        .with_context(|| format!("{} n'est pas du JSON valide", path.display()))
}

fn write_json(path: &Path, v: &Value) -> Result<()> {
    let mut text = serde_json::to_string_pretty(v)?;
    text.push('\n');
    fs::write(path, text).with_context(|| format!("écriture de {}", path.display()))
}

pub fn patch_tsconfig(target: &Path, level: TsLevel) -> Result<String> {
    let path = target.join("tsconfig.json");
    let mut v = read_json(&path)?;
    let extends = format!("astro/tsconfigs/{}", level.id());
    v["extends"] = json!(extends);
    write_json(&path, &v)?;
    Ok(format!("extends = {extends}"))
}

pub fn patch_package_scripts(target: &Path, scripts: &[(&str, &str)]) -> Result<String> {
    let path = target.join("package.json");
    let mut v = read_json(&path)?;
    let obj = v
        .as_object_mut()
        .ok_or_else(|| anyhow!("package.json invalide"))?;
    let entry = obj.entry("scripts").or_insert_with(|| json!({}));
    let map = entry
        .as_object_mut()
        .ok_or_else(|| anyhow!("`scripts` invalide dans package.json"))?;
    for (k, val) in scripts {
        map.insert((*k).to_string(), json!(val));
    }
    write_json(&path, &v)?;
    Ok(scripts
        .iter()
        .map(|(k, _)| *k)
        .collect::<Vec<_>>()
        .join(", "))
}

/// `allowScripts` de package.json (doc npm, « npm install-scripts ») : entrées par nom, toutes versions.
/// npm 12 bloque les scripts d'installation non approuvés (better-sqlite3 se compile, esbuild installe son binaire).
pub fn patch_allow_scripts(target: &Path, pkgs: &[&str]) -> Result<String> {
    let path = target.join("package.json");
    let mut v = read_json(&path)?;
    let obj = v
        .as_object_mut()
        .ok_or_else(|| anyhow!("package.json invalide"))?;
    let entry = obj.entry("allowScripts").or_insert_with(|| json!({}));
    let map = entry
        .as_object_mut()
        .ok_or_else(|| anyhow!("`allowScripts` invalide dans package.json"))?;
    for p in pkgs {
        // une décision explicite (`false`) de l'utilisateur n'est jamais écrasée
        map.entry((*p).to_string()).or_insert(json!(true));
    }
    write_json(&path, &v)?;
    Ok(format!("allowScripts : {}", pkgs.join(", ")))
}

/// Alias de chemins, comme dans le dépôt atomic.
pub const TS_PATHS: &[(&str, &str)] = &[
    ("@/*", "src/*"),
    ("@styles/*", "src/styles/*"),
    ("@layouts/*", "src/layouts/*"),
    ("@components/*", "src/components/*"),
    ("@atoms/*", "src/components/atoms/*"),
    ("@starwind/*", "src/lib/starwind/*"),
    ("@i18n/*", "src/i18n/*"),
    ("@lib/*", "src/lib/*"),
    ("@database/*", "src/database/*"),
];

pub fn patch_tsconfig_paths(target: &Path) -> Result<String> {
    let path = target.join("tsconfig.json");
    let mut v = read_json(&path)?;
    let opts = v
        .as_object_mut()
        .ok_or_else(|| anyhow!("tsconfig.json invalide"))?
        .entry("compilerOptions")
        .or_insert_with(|| json!({}));
    let o = opts
        .as_object_mut()
        .ok_or_else(|| anyhow!("`compilerOptions` invalide"))?;
    o.entry("baseUrl").or_insert(json!("."));
    let paths = o.entry("paths").or_insert_with(|| json!({}));
    let p = paths
        .as_object_mut()
        .ok_or_else(|| anyhow!("`paths` invalide"))?;
    for (alias, dir) in TS_PATHS {
        p.insert((*alias).to_string(), json!([dir]));
    }
    write_json(&path, &v)?;
    Ok(format!("{} alias", TS_PATHS.len()))
}

fn astro_config_path(target: &Path) -> Result<std::path::PathBuf> {
    ["astro.config.mjs", "astro.config.ts", "astro.config.js"]
        .iter()
        .map(|f| target.join(f))
        .find(|p| p.is_file())
        .ok_or_else(|| anyhow!("astro.config.* introuvable"))
}

/// Insère `text` juste après `defineConfig({`.
fn insert_in_define_config(src: &str, text: &str) -> Result<String> {
    let i = src
        .find("defineConfig({")
        .ok_or_else(|| anyhow!("`defineConfig({{` introuvable dans astro.config"))?;
    let at = i + "defineConfig({".len();
    let mut s = src.to_string();
    s.insert_str(at, text);
    Ok(s)
}

/// Rendu serveur (`output: 'server'`), i18n natif d'Astro, `checkOrigin` et icônes.
/// L'adaptateur Node est ajouté par `astro add node` ; ici on ne touche qu'aux options.
pub fn patch_astro_config(
    target: &Path,
    ssr: bool,
    locales: &[String],
    icons: bool,
) -> Result<String> {
    let path = astro_config_path(target)?;
    let mut text = fs::read_to_string(&path)?;
    let mut done: Vec<&str> = vec![];
    if ssr && !text.contains("output:") {
        text = insert_in_define_config(&text, "\n  output: 'server',")?;
        done.push("output server");
    }
    if !locales.is_empty() && !text.contains("i18n:") {
        let list = locales
            .iter()
            .map(|l| format!("'{l}'"))
            .collect::<Vec<_>>()
            .join(", ");
        text = insert_in_define_config(
            &text,
            &format!(
                "\n  i18n: {{\n    locales: [{list}],\n    defaultLocale: '{}',\n    routing: {{ prefixDefaultLocale: false }},\n  }},",
                locales[0]
            ),
        )?;
        done.push("i18n");
    }
    if icons && !text.contains("site:") {
        // Site vitrine : URL canonique, hreflang, robots.txt et sitemap.xml exigent une adresse absolue
        // (doc Astro « site »). `--site` la fixe ; sinon SITE_URL au build, comme APP_URL (Laravel).
        text = insert_in_define_config(
            &text,
            "\n  site: process.env.SITE_URL ?? 'http://localhost:4321',",
        )?;
        done.push("site (SITE_URL)");
    }
    if !text.contains("security:") {
        // `checkOrigin` est actif par défaut depuis Astro 5 : on l'explicite (CSRF des formulaires et API)
        text = insert_in_define_config(&text, "\n  security: { checkOrigin: true },")?;
        done.push("checkOrigin");
    }
    if icons && !text.contains("astro-icon") {
        if let Some(i) = text.find("integrations: [") {
            let at = i + "integrations: [".len();
            text.insert_str(at, "icon(), ");
        } else {
            text = insert_in_define_config(&text, "\n  integrations: [icon()],")?;
        }
        // import après le dernier `import` existant
        let last_import_end = text
            .lines()
            .scan(0usize, |pos, l| {
                let start = *pos;
                *pos += l.len() + 1;
                Some((start, l))
            })
            .filter(|(_, l)| l.trim_start().starts_with("import "))
            .map(|(start, l)| start + l.len() + 1)
            .last()
            .unwrap_or(0);
        text.insert_str(
            last_import_end.min(text.len()),
            "import icon from 'astro-icon';\n",
        );
        done.push("astro-icon");
    }
    fs::write(&path, text)?;
    Ok(if done.is_empty() {
        "déjà configuré".into()
    } else {
        done.join(", ")
    })
}

pub fn write_css_theme(
    target: &Path,
    t: &super::theme::ThemeColors,
    prefix: &str,
) -> Result<String> {
    let css = t.css(prefix)?;
    let dir = target.join("src/styles/themes");
    fs::create_dir_all(&dir)?;
    fs::write(dir.join("theme.css"), css)?;
    t.summary()
}

/// Palette de marque dans le design kit copié (même CSS qu'Astro : `--brand-*` et `--on-brand-*`).
pub fn write_design_theme(
    target: &Path,
    t: &super::theme::ThemeColors,
    dt: DesignTarget,
) -> Result<String> {
    let rel = design_dest(dt, "css/themes/theme.css")
        .ok_or_else(|| anyhow!("pas de thème pour cette cible"))?;
    let path = target.join(rel);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&path, t.css("brand")?)?;
    t.summary()
}

/// Chemin de destination d'un fichier du design kit (`None` : pas copié pour cette cible).
pub fn design_dest(dt: DesignTarget, rel: &str) -> Option<String> {
    let tokens = [
        "colors.css",
        "typography.css",
        "spacing.css",
        "components.css",
        "site.css",
    ];
    match dt {
        DesignTarget::AstroTokens { tailwind, starwind } => {
            let f = rel.strip_prefix("css/tokens/")?;
            // Starwind garde ses propres jetons (couleurs, rayons, composants) : seule la typographie est commune.
            let wanted = if starwind {
                f == "typography.css"
            } else {
                tokens.contains(&f) || (tailwind && f == "tailwind.css")
            };
            wanted.then(|| format!("src/styles/tokens/{f}"))
        }
        DesignTarget::AstroComponents => {
            if rel == "js/ds.js" {
                return Some("src/scripts/ds.js".into());
            }
            let f = rel.strip_prefix("css/components/")?;
            (f != "custom.css").then(|| format!("src/styles/components/{f}"))
        }
        DesignTarget::Laravel => match rel {
            "js/ds.js" => Some("resources/js/design/ds.js".into()),
            _ => rel
                .strip_prefix("css/")
                .map(|r| format!("resources/css/design/{r}")),
        },
        DesignTarget::Wagtail => match rel {
            "js/ds.js" => Some("ds/static/ds/js/ds.js".into()),
            _ => rel
                .strip_prefix("css/")
                .map(|r| format!("ds/static/ds/css/{r}")),
        },
    }
}

/// Copie le design kit partagé vers `target` ; ne réécrit jamais vos surcharges (`custom.css`, `theme.css`).
pub fn write_design_kit(target: &Path, dt: DesignTarget) -> Result<String> {
    let mut written = 0;
    for (rel, body) in layer::files("design-kit") {
        let Some(dest) = design_dest(dt, &rel) else {
            continue;
        };
        let path = target.join(&dest);
        let yours = dest.ends_with("components/custom.css") || dest.ends_with("themes/theme.css");
        if yours && path.exists() {
            continue;
        }
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&path, body)?;
        written += 1;
    }
    if written == 0 {
        bail!("design kit : aucun fichier copié pour {dt:?}");
    }
    Ok(format!("{written} fichiers du design kit"))
}

/// Insère `add` après la première ligne contenant `anchor` ; erreur explicite si l'ancre manque.
fn insert_after(text: &str, anchor: &str, add: &str, what: &str) -> Result<String> {
    if text.contains(add.trim()) {
        return Ok(text.to_string());
    }
    let Some(i) = text.find(anchor) else {
        bail!(
            "{what} : ancre `{}` introuvable (fichier modifié ?)",
            anchor.trim()
        );
    };
    let end = text[i..].find('\n').map_or(text.len(), |n| i + n + 1);
    Ok(format!("{}{}{}", &text[..end], add, &text[end..]))
}

/// Wagtail : application `ds`, route `/components/`, feuille de style et script du catalogue.
/// Réglages de langue ajoutés à `settings/base.py` (fr par défaut, langues de `--langs` ; pages et menus traduits).
fn i18n_settings(langs: &[String]) -> String {
    format!(
        "\n# Langues du site (--langs) : internationalisation de Wagtail (pages et snippets traduits), routes /<langue>/… via i18n_patterns.\nWAGTAIL_I18N_ENABLED = True\nLANGUAGES = WAGTAIL_CONTENT_LANGUAGES = [{}]\n",
        super::site::django_languages(langs)
    )
}

pub fn patch_wagtail_design(
    target: &Path,
    name: &str,
    starwind: bool,
    langs: &[String],
) -> Result<String> {
    let pkg = Vars::new(name)?.pkg;
    let edit = |rel: String, anchor: &str, add: &str| -> Result<()> {
        let path = target.join(&rel);
        let text = fs::read_to_string(&path).with_context(|| format!("lecture de {rel}"))?;
        fs::write(&path, insert_after(&text, anchor, add, &rel)?)?;
        Ok(())
    };
    edit(
        format!("{pkg}/settings/base.py"),
        "INSTALLED_APPS = [",
        "    \"ds\",\n",
    )?;
    edit(
        format!("{pkg}/urls.py"),
        "path(\"search/\"",
        "    path(\"components/\", include(\"ds.urls\")),\n",
    )?;
    edit(
        format!("{pkg}/templates/base.html"),
        "{# Global stylesheets #}",
        if starwind {
            // kit Starwind : sortie de la CLI Tailwind (tailwind/input.css), à la place du kit CSS
            "        <link rel=\"stylesheet\" type=\"text/css\" href=\"{% static 'css/tailwind.css' %}\">\n"
        } else {
            // kit CSS regroupé (manage.py ds_bundle : une requête au lieu de 55), puis vos surcharges
            "        <link rel=\"stylesheet\" type=\"text/css\" href=\"{% static 'ds/css/ds.bundle.css' %}\">\n        <link rel=\"stylesheet\" type=\"text/css\" href=\"{% static 'ds/css/components/custom.css' %}\">\n"
        },
    )?;
    edit(
        format!("{pkg}/templates/base.html"),
        "{# Global javascript #}",
        "        <script type=\"text/javascript\" src=\"{% static 'ds/js/ds.js' %}\" defer></script>\n",
    )?;
    // icône du site : évite la requête /favicon.ico (404) sur chaque page
    edit(
        format!("{pkg}/templates/base.html"),
        "{# Global stylesheets #}",
        "        <link rel=\"icon\" type=\"image/svg+xml\" href=\"{% static 'ds/favicon.svg' %}\">\n",
    )?;
    // Site complet (couche site-wagtail) : applications, réglages du site, langue.
    edit(
        format!("{pkg}/settings/base.py"),
        "INSTALLED_APPS = [",
        "    \"layout\",\n    \"site_settings\",\n    \"streams\",\n    \"flex\",\n    \"service\",\n    \"blog\",\n    \"contact\",\n    \"wagtail.contrib.settings\",\n",
    )?;
    edit(
        format!("{pkg}/settings/base.py"),
        "\"django.contrib.messages.context_processors.messages\",",
        "                \"wagtail.contrib.settings.context_processors.settings\",\n                \"layout.context_processors.site\",\n",
    )?;
    // Référencement : plan du site officiel de Wagtail (doc « reference/contrib/sitemaps » : alternatives
    // hreflang incluses avec WAGTAIL_I18N_ENABLED) et robots.txt servi par le site (layout/seo.py).
    edit(
        format!("{pkg}/settings/base.py"),
        "INSTALLED_APPS = [",
        "    \"wagtail.contrib.sitemaps\",\n    \"django.contrib.sitemaps\",\n",
    )?;
    edit(
        format!("{pkg}/urls.py"),
        "from search import views as search_views",
        "from wagtail.contrib.sitemaps.views import sitemap\n\nfrom layout.seo import robots_txt\n",
    )?;
    edit(
        format!("{pkg}/urls.py"),
        "path(\"search/\"",
        "    path(\"sitemap.xml\", sitemap),\n    path(\"robots.txt\", robots_txt),\n",
    )?;
    // Langues : internationalisation de Wagtail (doc Wagtail, « advanced_topics/i18n »).
    edit(
        format!("{pkg}/settings/base.py"),
        "INSTALLED_APPS = [",
        "    \"wagtail.locales\",\n",
    )?;
    edit(
        format!("{pkg}/settings/base.py"),
        "\"django.contrib.sessions.middleware.SessionMiddleware\",",
        "    \"django.middleware.locale.LocaleMiddleware\",\n",
    )?;
    let settings = target.join(format!("{pkg}/settings/base.py"));
    let mut text = fs::read_to_string(&settings)?
        .replace("LANGUAGE_CODE = \"en-us\"", "LANGUAGE_CODE = \"fr\"");
    if !text.contains("WAGTAIL_I18N_ENABLED") {
        text.push_str(&i18n_settings(langs));
    }
    fs::write(&settings, text)?;
    let urls = target.join(format!("{pkg}/urls.py"));
    let text = fs::read_to_string(&urls)?;
    if !text.contains("i18n_patterns") {
        let Some(i) = text.find("urlpatterns = urlpatterns + [") else {
            bail!("{pkg}/urls.py : bloc `urlpatterns = urlpatterns + [` introuvable (fichier modifié ?)");
        };
        let Some(j) = text[i..].rfind("\n]").map(|j| i + j) else {
            bail!("{pkg}/urls.py : fin du bloc wagtail_urls introuvable");
        };
        let patched = format!(
            "from django.conf.urls.i18n import i18n_patterns\n{}urlpatterns = urlpatterns + i18n_patterns({}\n    prefix_default_language=False,\n){}",
            &text[..i],
            &text[i + "urlpatterns = urlpatterns + [".len()..j],
            &text[j + 2..]
        );
        fs::write(&urls, patched)?;
    }
    Ok("ds et site branchés : INSTALLED_APPS (ds, layout, site_settings, streams, flex, service, blog, contact, wagtail.contrib.settings, wagtail.contrib.sitemaps), processeurs de contexte, /sitemap.xml, /robots.txt, LANGUAGE_CODE = fr, langues fr/en (wagtail.locales, LocaleMiddleware, i18n_patterns), /components/, ds/css/ds.bundle.css + custom.css, ds/js/ds.js, favicon".into())
}

/// Aligne `starwind.config.json` sur atomic : composants dans `atoms/`, utilitaires dans `lib/starwind/`.
pub fn patch_starwind_config(target: &Path) -> Result<String> {
    let path = target.join("starwind.config.json");
    let mut v = read_json(&path)?;
    let o = v
        .as_object_mut()
        .ok_or_else(|| anyhow!("starwind.config.json invalide"))?;
    o.insert("componentDir".into(), json!("src/components/atoms"));
    o.insert("utilsDir".into(), json!("src/lib/starwind"));
    write_json(&path, &v)?;
    // `starwind init` crée un dossier de composants vide : le vrai est `atoms/`.
    let unused = target.join("src/components/starwind");
    if unused.is_dir() && fs::read_dir(&unused)?.next().is_none() {
        fs::remove_dir(&unused)?;
    }
    Ok("componentDir = src/components/atoms · utilsDir = src/lib/starwind".into())
}

pub fn patch_astro_site(target: &Path, url: &str) -> Result<String> {
    if url
        .chars()
        .any(|c| c == '\'' || c == '"' || c == '\\' || c.is_whitespace())
    {
        bail!("URL du site invalide : {url}");
    }
    let path = ["astro.config.mjs", "astro.config.ts", "astro.config.js"]
        .iter()
        .map(|f| target.join(f))
        .find(|p| p.is_file())
        .ok_or_else(|| anyhow!("astro.config.* introuvable"))?;
    let text = fs::read_to_string(&path)?;
    let re_existing =
        regex::Regex::new(r#"site:\s*(process\.env\.SITE_URL \?\? )?['"][^'"]*['"]"#).unwrap();
    let new = if re_existing.is_match(&text) {
        re_existing
            .replace(&text, format!("site: '{url}'"))
            .into_owned()
    } else if let Some(i) = text.find("defineConfig({") {
        let at = i + "defineConfig({".len();
        let mut s = text.clone();
        s.insert_str(at, &format!("\n  site: '{url}',"));
        s
    } else {
        bail!("`defineConfig({{` introuvable dans {}", path.display());
    };
    fs::write(&path, new)?;
    Ok(format!("site = {url}"))
}

/// Remplace ou ajoute chaque `CLÉ=valeur` du bloc SMTP (Laravel a déjà des `MAIL_*`).
fn upsert_env_block(existing: &str, block: &str) -> String {
    let mut lines: Vec<String> = if existing.is_empty() {
        Vec::new()
    } else {
        existing.split('\n').map(str::to_string).collect()
    };
    // retire un éventuel saut de ligne final vide pour le recomposer ensuite
    if lines.last().is_some_and(String::is_empty) {
        lines.pop();
    }
    for raw in block.lines() {
        if raw.starts_with('#') || raw.is_empty() || !raw.contains('=') {
            if raw.starts_with('#') && !lines.iter().any(|l| l == raw) {
                lines.push(raw.to_string());
            }
            continue;
        }
        let key = raw.split('=').next().unwrap();
        if let Some(idx) = lines.iter().position(|l| l.starts_with(&format!("{key}="))) {
            lines[idx] = raw.to_string();
        } else {
            lines.push(raw.to_string());
        }
    }
    let mut out = lines.join("\n");
    if !out.ends_with('\n') {
        out.push('\n');
    }
    out
}

pub fn patch_smtp_env(target: &Path, req: &Request) -> Result<String> {
    let Some(cfg) = req.effective_smtp() else {
        return Ok("smtp désactivé".into());
    };
    let resolved = cfg.resolve()?;
    let kind = match req.framework() {
        crate::scaffold::Framework::Astro => super::smtp::EnvKind::Astro,
        crate::scaffold::Framework::Laravel => super::smtp::EnvKind::Laravel,
        crate::scaffold::Framework::Wagtail => super::smtp::EnvKind::Django,
        crate::scaffold::Framework::Rust => return Ok("pas de courrier pour Rust".into()),
    };
    let block = resolved.env_block(kind, &req.name);
    let mut touched = 0;
    for file in [".env", ".env.example"] {
        let path = target.join(file);
        if !path.is_file() {
            // Wagtail n'écrit pas de `.env` tout seul : on crée les deux fichiers.
            fs::write(&path, format!("{block}\n"))?;
            touched += 1;
            continue;
        }
        let text = upsert_env_block(&fs::read_to_string(&path)?, &block);
        fs::write(&path, text)?;
        touched += 1;
    }
    if matches!(kind, super::smtp::EnvKind::Django) {
        patch_django_email_settings(target, req)?;
    }
    let mut extra = String::new();
    if matches!(kind, super::smtp::EnvKind::Laravel) {
        extra = patch_laravel_must_verify_email(target)?;
    }
    Ok(format!(
        "{touched} fichier(s) .env : SMTP {} {}:{}{extra}",
        resolved.preset.id(),
        resolved.host,
        resolved.port
    ))
}

/// Le squelette officiel `laravel/laravel` laisse `MustVerifyEmail` commenté.
/// Sans l'interface, Fortify inscrit l'utilisateur mais l'écouteur
/// `SendEmailVerificationNotification` n'envoie pas `VerifyEmail`
/// (https://laravel.com/docs/verification#model-preparation).
fn patch_laravel_must_verify_email(target: &Path) -> Result<String> {
    let path = target.join("app/Models/User.php");
    if !path.is_file() {
        return Ok(String::new());
    }
    let mut text = fs::read_to_string(&path)?;
    if text.contains("implements MustVerifyEmail") {
        return Ok(String::new());
    }
    if text.contains("// use Illuminate\\Contracts\\Auth\\MustVerifyEmail;") {
        text = text.replace(
            "// use Illuminate\\Contracts\\Auth\\MustVerifyEmail;",
            "use Illuminate\\Contracts\\Auth\\MustVerifyEmail;",
        );
    } else if !text.contains("use Illuminate\\Contracts\\Auth\\MustVerifyEmail;") {
        if let Some(idx) = text.find("\nuse ") {
            text.insert_str(
                idx + 1,
                "use Illuminate\\Contracts\\Auth\\MustVerifyEmail;\n",
            );
        }
    }
    const HEAD: &str = "class User extends Authenticatable";
    if let Some(at) = text.find(HEAD) {
        let after = at + HEAD.len();
        let rest = text[after..].trim_start();
        if rest.starts_with("implements") {
            if !rest.contains("MustVerifyEmail") {
                if let Some(impl_at) = text[after..].find("implements ") {
                    let ins = after + impl_at + "implements ".len();
                    text.insert_str(ins, "MustVerifyEmail, ");
                }
            }
        } else {
            text.insert_str(after, " implements MustVerifyEmail");
        }
    }
    fs::write(&path, text)?;
    Ok(" ; modèle User : MustVerifyEmail".into())
}

/// Branche `MAILERS` (Django 6.1) et charge le `.env` dans `settings/base.py` (https://docs.djangoproject.com/en/stable/topics/email/).
fn patch_django_email_settings(target: &Path, req: &Request) -> Result<()> {
    let pkg = Vars::new(&req.name)?.pkg;
    let path = target.join(format!("{pkg}/settings/base.py"));
    if !path.is_file() {
        return Ok(());
    }
    let mut text = fs::read_to_string(&path)?;
    if !text.contains("AlphaRust-MAILERS") {
        if !text.contains("import os") {
            text = format!("import os\n{text}");
        }
        if !text.contains("import sys") {
            text = text.replacen("import os\n", "import os\nimport sys\n", 1);
            if !text.contains("import sys") {
                text = format!("import sys\n{text}");
            }
        }
        if !text.contains("def _load_dotenv(") {
            text.push_str(DJANGO_EMAIL_SETTINGS);
        }
        text.push_str(DJANGO_EMAIL_VARS);
        fs::write(&path, text)?;
    }
    patch_django_dev_mailers(&target.join(format!("{pkg}/settings/dev.py")))?;
    Ok(())
}

/// `wagtail start` impose un backend console dans `settings/dev.py`, ce qui écrase le MAILERS de base.py.
fn patch_django_dev_mailers(path: &Path) -> Result<()> {
    if !path.is_file() {
        return Ok(());
    }
    let mut text = fs::read_to_string(path)?;
    if text.contains("AlphaRust-MAILERS-DEV") {
        return Ok(());
    }
    text.push_str(DJANGO_EMAIL_DEV);
    fs::write(path, text)?;
    Ok(())
}

const DJANGO_EMAIL_SETTINGS: &str = r##"
# Lecture du fichier `.env` (base de données, courrier).
def _load_dotenv(path):
    try:
        raw_env = path.read_text(encoding="utf-8")
    except OSError:
        return
    for raw in raw_env.splitlines():
        line = raw.strip()
        if not line or line.startswith("#") or "=" not in line:
            continue
        key, _, value = line.partition("=")
        key, value = key.strip(), value.strip().strip("'").strip('"')
        if key and key not in os.environ:
            os.environ[key] = value

_load_dotenv(BASE_DIR / ".env")

"##;

const DJANGO_EMAIL_VARS: &str = r##"
# AlphaRust-MAILERS — https://docs.djangoproject.com/en/stable/topics/email/#configuring-email
MAILERS = {
    "default": {
        "BACKEND": os.environ.get("EMAIL_BACKEND", "django.core.mail.backends.smtp.EmailBackend"),
        "OPTIONS": {
            "host": os.environ.get("EMAIL_HOST", "localhost"),
            "port": int(os.environ.get("EMAIL_PORT", "25")),
            "username": os.environ.get("EMAIL_HOST_USER", ""),
            "password": os.environ.get("EMAIL_HOST_PASSWORD", ""),
            "use_tls": os.environ.get("EMAIL_USE_TLS", "False") == "True",
            "use_ssl": os.environ.get("EMAIL_USE_SSL", "False") == "True",
        },
    },
}
DEFAULT_FROM_EMAIL = os.environ.get("DEFAULT_FROM_EMAIL", "webmaster@localhost")
SERVER_EMAIL = os.environ.get("SERVER_EMAIL", DEFAULT_FROM_EMAIL)
if "test" in sys.argv:
    MAILERS = {"default": {"BACKEND": "django.core.mail.backends.locmem.EmailBackend"}}
"##;

const DJANGO_EMAIL_DEV: &str = r##"
# AlphaRust-MAILERS-DEV — https://docs.djangoproject.com/en/stable/topics/email/#configuring-email
# wagtail start écrase MAILERS par un backend console en dev. Si un hôte SMTP
# est défini (.env, Mailpit), on rétablit le courrier SMTP de base.py.
if os.environ.get("EMAIL_HOST"):
    MAILERS = {
        "default": {
            "BACKEND": os.environ.get("EMAIL_BACKEND", "django.core.mail.backends.smtp.EmailBackend"),
            "OPTIONS": {
                "host": os.environ.get("EMAIL_HOST", "localhost"),
                "port": int(os.environ.get("EMAIL_PORT", "25")),
                "username": os.environ.get("EMAIL_HOST_USER", ""),
                "password": os.environ.get("EMAIL_HOST_PASSWORD", ""),
                "use_tls": os.environ.get("EMAIL_USE_TLS", "False") == "True",
                "use_ssl": os.environ.get("EMAIL_USE_SSL", "False") == "True",
            },
        },
    }
"##;

pub fn patch_wagtail_env(
    target: &Path,
    db: super::wagtail::WagtailDb,
    name: &str,
) -> Result<String> {
    let pkg = Vars::new(name)?.pkg;
    let settings = [
        ("DJANGO_DB_ENGINE", db.engine().to_string()),
        (
            "DJANGO_DB_NAME",
            if db == super::wagtail::WagtailDb::Sqlite {
                "db.sqlite3".into()
            } else {
                pkg.clone()
            },
        ),
        (
            "DJANGO_DB_USER",
            if db == super::wagtail::WagtailDb::Postgres {
                "postgres".into()
            } else if db == super::wagtail::WagtailDb::Mysql {
                "root".into()
            } else {
                String::new()
            },
        ),
        ("DJANGO_DB_PASSWORD", String::new()),
        (
            "DJANGO_DB_HOST",
            if db == super::wagtail::WagtailDb::Sqlite {
                String::new()
            } else {
                "127.0.0.1".into()
            },
        ),
        (
            "DJANGO_DB_PORT",
            match db {
                super::wagtail::WagtailDb::Postgres => "5432".into(),
                super::wagtail::WagtailDb::Mysql => "3306".into(),
                super::wagtail::WagtailDb::Sqlite => String::new(),
            },
        ),
    ];
    let block: String = settings.iter().map(|(k, v)| format!("{k}={v}\n")).collect();
    for file in [".env", ".env.example"] {
        let path = target.join(file);
        let existing = if path.is_file() {
            fs::read_to_string(&path)?
        } else {
            String::new()
        };
        fs::write(&path, upsert_env_block(&existing, &block))?;
    }
    patch_django_database_settings(target, &pkg)?;
    Ok(format!(
        "base {} configurée (ENGINE={})",
        db.id(),
        db.engine()
    ))
}

/// Remplace le `DATABASES` SQLite de `wagtail start` par une lecture des variables `DJANGO_DB_*`.
fn patch_django_database_settings(target: &Path, pkg: &str) -> Result<()> {
    let path = target.join(format!("{pkg}/settings/base.py"));
    if !path.is_file() {
        return Ok(());
    }
    let mut text = fs::read_to_string(&path)?;
    if text.contains("DJANGO_DB_ENGINE") {
        return Ok(());
    }
    if !text.contains("import os") {
        text = format!("import os\n{text}");
    }
    if !text.contains("def _load_dotenv(") {
        text.push_str(DJANGO_EMAIL_SETTINGS);
    }
    // Remplacer le bloc DATABASES officiel par une configuration pilotée par l'environnement.
    const MARK: &str = "DATABASES = {";
    if let Some(start) = text.find(MARK) {
        let rest = &text[start..];
        let mut depth = 0i32;
        let mut end = None;
        for (i, c) in rest.char_indices() {
            match c {
                '{' => depth += 1,
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        // include trailing newline if present
                        let mut e = start + i + 1;
                        if rest.as_bytes().get(i + 1) == Some(&b'\n') {
                            e += 1;
                        }
                        end = Some(e);
                        break;
                    }
                }
                _ => {}
            }
        }
        if let Some(end) = end {
            text.replace_range(start..end, DJANGO_DATABASES);
        }
    } else {
        text.push('\n');
        text.push_str(DJANGO_DATABASES);
    }
    fs::write(&path, text)?;
    Ok(())
}

const DJANGO_DATABASES: &str = r##"DATABASES = {
    "default": {
        "ENGINE": os.environ.get("DJANGO_DB_ENGINE", "django.db.backends.sqlite3"),
        "NAME": (
            str(BASE_DIR / os.environ.get("DJANGO_DB_NAME", "db.sqlite3"))
            if os.environ.get("DJANGO_DB_ENGINE", "django.db.backends.sqlite3").endswith("sqlite3")
            else os.environ.get("DJANGO_DB_NAME", "")
        ),
        "USER": os.environ.get("DJANGO_DB_USER", ""),
        "PASSWORD": os.environ.get("DJANGO_DB_PASSWORD", ""),
        "HOST": os.environ.get("DJANGO_DB_HOST", ""),
        "PORT": os.environ.get("DJANGO_DB_PORT", ""),
    }
}
"##;

pub fn patch_laravel_env(target: &Path, db: Database, name: &str) -> Result<String> {
    let pkg = Vars::new(name)?.pkg;
    let (port, user) = match db {
        Database::Mysql | Database::Mariadb => ("3306", "root"),
        Database::Pgsql => ("5432", "postgres"),
        Database::Sqlsrv => ("1433", "sa"),
        Database::Sqlite => return Ok("sqlite : aucune modification".into()),
    };
    let settings = [
        ("DB_CONNECTION", db.id().to_string()),
        ("DB_HOST", "127.0.0.1".into()),
        ("DB_PORT", port.into()),
        ("DB_DATABASE", pkg),
        ("DB_USERNAME", user.into()),
        ("DB_PASSWORD", String::new()),
    ];
    let mut touched = 0;
    for file in [".env", ".env.example"] {
        let path = target.join(file);
        if !path.is_file() {
            continue;
        }
        let mut lines: Vec<String> = fs::read_to_string(&path)?
            .lines()
            .map(String::from)
            .collect();
        for (key, value) in &settings {
            let new = format!("{key}={value}");
            let mut done = false;
            for l in lines.iter_mut() {
                let t = l.trim_start_matches('#').trim();
                if t.starts_with(&format!("{key}=")) {
                    *l = new.clone();
                    done = true;
                    break;
                }
            }
            if !done {
                lines.push(new);
            }
        }
        fs::write(&path, lines.join("\n") + "\n")?;
        touched += 1;
    }
    Ok(format!(
        "{touched} fichier(s) .env mis à jour pour {}",
        db.id()
    ))
}

pub fn patch_laravel_routes(target: &Path) -> Result<String> {
    let mut done = Vec::new();
    // Site (--ui) : en-têtes de sécurité et CSP sur le groupe web, comme le recommande la doc Laravel
    // (« Middleware » : `$middleware->web(append: [...])` dans bootstrap/app.php).
    if target
        .join("app/Http/Middleware/SecurityHeaders.php")
        .is_file()
    {
        let app = target.join("bootstrap/app.php");
        let text = fs::read_to_string(&app).context("lecture de bootstrap/app.php")?;
        fs::write(
            &app,
            insert_after(
                &text,
                "->withMiddleware(function (Middleware $middleware)",
                "        $middleware->web(append: [\\App\\Http\\Middleware\\SecurityHeaders::class]);\n",
                "bootstrap/app.php",
            )?,
        )?;
        done.push("SecurityHeaders ajouté au groupe web (bootstrap/app.php)");
    }
    let routes = patch_laravel_pages(target)?;
    done.push(routes);
    Ok(done.join(" ; "))
}

fn patch_laravel_pages(target: &Path) -> Result<&'static str> {
    let path = target.join("routes/web.php");
    let text =
        fs::read_to_string(&path).with_context(|| format!("lecture de {}", path.display()))?;
    let line = "require __DIR__.'/pages.php';";
    if text.contains(line) {
        return Ok("routes/pages.php déjà branché");
    }
    let mut s = text;
    if !s.ends_with('\n') {
        s.push('\n');
    }
    s.push_str(&format!("\n{line}\n"));
    fs::write(&path, s)?;
    Ok("routes/pages.php inclus dans routes/web.php")
}

fn append_requirements(target: &Path, pkgs: &[String]) -> Result<String> {
    let path = target.join("requirements.txt");
    let mut text = fs::read_to_string(&path).unwrap_or_default();
    let mut added = 0;
    for p in pkgs {
        let name = p
            .split(['[', '=', '<', '>', '~', '!'])
            .next()
            .unwrap_or(p)
            .to_lowercase();
        let exists = text.lines().any(|l| {
            l.split(['[', '=', '<', '>', '~', '!'])
                .next()
                .map(|n| n.trim().to_lowercase() == name)
                .unwrap_or(false)
        });
        if !exists {
            if !text.is_empty() && !text.ends_with('\n') {
                text.push('\n');
            }
            text.push_str(p);
            text.push('\n');
            added += 1;
        }
    }
    fs::write(&path, text)?;
    Ok(format!("{added} paquet(s) ajouté(s)"))
}

fn freeze(target: &Path, cancel: &AtomicBool, on_line: &mut dyn FnMut(&str)) -> Result<String> {
    let py = if cfg!(windows) {
        "./.venv/Scripts/python"
    } else {
        "./.venv/bin/python"
    };
    let mut lines: Vec<String> = Vec::new();
    let out = exec::run(
        py,
        &["-m".into(), "pip".into(), "freeze".into()],
        target,
        cancel,
        std::time::Duration::from_secs(120),
        &mut |l| lines.push(l.to_string()),
    )?;
    if !out.success {
        bail!("pip freeze a échoué");
    }
    lines.retain(|l| l.contains("=="));
    lines.sort_by_key(|l| l.to_lowercase());
    fs::write(
        target.join("requirements-lock.txt"),
        lines.join("\n") + "\n",
    )?;
    on_line(&format!("{} paquets figés", lines.len()));
    Ok(format!("{} paquets figés", lines.len()))
}

/// Masque les identifiants d'une URL de base de données (`://utilisateur:motdepasse@` → `://***@`).
/// Utilisateur (et mot de passe) PostgreSQL par défaut d'une installation locale.
const DEV_PG_USER: &str = "postgres";

pub fn mask_url_credentials(url: &str) -> String {
    match (url.find("://"), url.find('@')) {
        (Some(scheme), Some(at)) if at > scheme + 3 && !url[scheme + 3..at].contains('/') => {
            format!("{}://***@{}", &url[..scheme], &url[at + 1..])
        }
        _ => url.to_string(),
    }
}

fn redact_secrets(v: &mut Value) {
    match v {
        Value::Object(map) => {
            for (k, val) in map.iter_mut() {
                if k == "db_url" {
                    if let Value::String(s) = val {
                        *s = mask_url_credentials(s);
                    }
                } else {
                    redact_secrets(val);
                }
            }
        }
        Value::Array(a) => a.iter_mut().for_each(redact_secrets),
        _ => {}
    }
}

pub fn write_manifest(req: &Request, target: &Path) -> Result<()> {
    let mut request = serde_json::to_value(req)?;
    redact_secrets(&mut request);
    let manifest = json!({
        "generator": "alpharust",
        "version": env!("CARGO_PKG_VERSION"),
        "created_at": iso_now(),
        "name": req.name,
        "framework": req.framework().id(),
        "official_tool": req.framework().official_tool(),
        "request": request,
    });
    write_json(&target.join(MANIFEST), &manifest)
}

fn lint(target: &Path, state: &mut State, on_line: &mut dyn FnMut(&str)) -> Result<String> {
    let report = crate::engine::lint(target, None)?;
    let (mut e, mut w, mut i) = (0, 0, 0);
    let mut sample = Vec::new();
    for v in &report.violations {
        match v.severity.as_str() {
            "error" => e += 1,
            "warning" => w += 1,
            _ => i += 1,
        }
        if sample.len() < 12 {
            sample.push(format!("{}:{} [{}] {}", v.file, v.line, v.rule, v.message));
        }
    }
    for s in &sample {
        on_line(s);
    }
    let summary = LintSummary {
        files: report.files_scanned,
        rules: report.rules_used,
        errors: e,
        warnings: w,
        infos: i,
        profile: report.profile.clone(),
        sample,
    };
    let note = format!(
        "{} fichier(s), {} règle(s) : {} erreur(s), {} avertissement(s), {} info(s)",
        summary.files, summary.rules, e, w, i
    );
    on_line(&note);
    state.lint = Some(summary);
    if e > 0 || w > 0 {
        bail!("{note}");
    }
    Ok(note)
}

#[cfg(test)]
mod tests {
    #[test]
    fn smtp_env_upserts_official_keys_without_duplicating() {
        use crate::scaffold::{smtp, Framework, Request};
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join(".env"),
            "APP_NAME=Demo\nMAIL_HOST=old.example\nMAIL_PORT=25\n",
        )
        .unwrap();
        let mut req = Request::new(Framework::Laravel, "Demo");
        req.smtp = Some(smtp::SmtpConfig {
            preset: smtp::SmtpPreset::Mailpit,
            ..smtp::SmtpConfig::default()
        });
        let msg = super::patch_smtp_env(dir.path(), &req).unwrap();
        assert!(msg.contains("mailpit"), "{msg}");
        let text = std::fs::read_to_string(dir.path().join(".env")).unwrap();
        assert!(text.contains("MAIL_HOST=127.0.0.1"), "{text}");
        assert!(text.contains("MAIL_PORT=1025"), "{text}");
        assert_eq!(text.matches("MAIL_HOST=").count(), 1, "{text}");
        assert!(text.contains("APP_NAME=Demo"), "{text}");
        // second passage idempotent
        super::patch_smtp_env(dir.path(), &req).unwrap();
        let text2 = std::fs::read_to_string(dir.path().join(".env")).unwrap();
        assert_eq!(text2.matches("MAIL_HOST=").count(), 1, "{text2}");
    }

    #[test]
    fn every_tailwind_asset_has_a_pinned_checksum() {
        for asset in [
            "tailwindcss-linux-x64",
            "tailwindcss-linux-arm64",
            "tailwindcss-macos-x64",
            "tailwindcss-macos-arm64",
            "tailwindcss-windows-x64.exe",
        ] {
            let h = super::tailwind_sha256(asset).unwrap();
            assert_eq!(h.len(), 64);
        }
        assert_eq!(
            super::tailwind_asset()
                .map(super::tailwind_sha256)
                .ok()
                .flatten()
                .map(str::len),
            Some(64)
        );
        let dir = tempfile::tempdir().unwrap();
        let f = dir.path().join("x");
        std::fs::write(&f, b"abc").unwrap();
        assert_eq!(
            super::sha256_file(&f).unwrap(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn local_sqlite_databases_are_never_committed() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join(".gitignore"), "node_modules/\n.env").unwrap();
        super::ensure_gitignore(dir.path(), super::LOCAL_ONLY).unwrap();
        super::ensure_gitignore(dir.path(), super::LOCAL_ONLY).unwrap(); // idempotent
        let gi = std::fs::read_to_string(dir.path().join(".gitignore")).unwrap();
        assert!(gi.starts_with("node_modules/\n.env\ndata/*.db\n"), "{gi}");
        assert_eq!(gi.matches("data/*.db\n").count(), 1);
        assert!(gi.contains("data/*.db-wal"));
    }

    #[test]
    fn po_catalogs_compile_to_gettext_mo() {
        let po = "# c\nmsgid \"\"\nmsgstr \"\"\n\"Language: en\\n\"\n\nmsgid \"Accueil\"\nmsgstr \"Home\"\n\nmsgid \"a \\\"b\\\"\"\nmsgstr \"\"\n\"multi\"\n\"line\"\n";
        let e = parse_po(po);
        assert_eq!(e[1], ("Accueil".to_string(), "Home".to_string()));
        assert_eq!(e[2], ("a \"b\"".to_string(), "multiline".to_string()));
        let mo = compile_mo(&e);
        assert_eq!(&mo[..4], &0x9504_12de_u32.to_le_bytes());
        assert_eq!(u32::from_le_bytes(mo[8..12].try_into().unwrap()), 3);
        assert!(mo.windows(4).any(|w| w == b"Home"));
    }

    use super::*;

    #[test]
    fn civil_dates() {
        assert_eq!(civil(0), (1970, 1, 1, 0, 0, 0));
        assert_eq!(civil(1_000_000_000), (2001, 9, 9, 1, 46, 40));
        assert_eq!(civil(1_788_000_000).0, 2026);
        assert!(iso_now().ends_with('Z') && iso_now().len() == 20);
    }

    #[test]
    fn tsconfig_and_scripts_patches_keep_other_keys_in_order() {
        let d = tempfile::tempdir().unwrap();
        fs::write(
            d.path().join("tsconfig.json"),
            r#"{"extends":"astro/tsconfigs/base","include":[".astro/types.d.ts","**/*"]}"#,
        )
        .unwrap();
        patch_tsconfig(d.path(), TsLevel::Strictest).unwrap();
        let t = fs::read_to_string(d.path().join("tsconfig.json")).unwrap();
        assert!(t.contains("astro/tsconfigs/strictest") && t.contains("include"));

        fs::write(
            d.path().join("package.json"),
            r#"{"name":"x","scripts":{"dev":"astro dev"},"dependencies":{"astro":"^7"}}"#,
        )
        .unwrap();
        patch_package_scripts(d.path(), &[("check", "astro check")]).unwrap();
        let p = fs::read_to_string(d.path().join("package.json")).unwrap();
        assert!(p.find("\"name\"").unwrap() < p.find("\"scripts\"").unwrap());
        assert!(p.find("\"scripts\"").unwrap() < p.find("\"dependencies\"").unwrap());
        assert!(p.contains("\"check\": \"astro check\"") && p.contains("\"dev\""));

        // allowScripts : ajout par nom, sans écraser un refus explicite
        fs::write(
            d.path().join("package.json"),
            r#"{"name":"x","allowScripts":{"esbuild":false}}"#,
        )
        .unwrap();
        patch_allow_scripts(d.path(), &["esbuild", "better-sqlite3"]).unwrap();
        let v: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(d.path().join("package.json")).unwrap())
                .unwrap();
        assert_eq!(v["allowScripts"]["esbuild"], false);
        assert_eq!(v["allowScripts"]["better-sqlite3"], true);
    }

    #[test]
    fn astro_site_is_inserted_or_replaced() {
        let d = tempfile::tempdir().unwrap();
        let cfg = d.path().join("astro.config.mjs");
        fs::write(
            &cfg,
            "import { defineConfig } from 'astro/config';\nexport default defineConfig({});\n",
        )
        .unwrap();
        // alpharust-ignore: no-hardcoded-urls
        patch_astro_site(d.path(), "https://exemple.com").unwrap();
        assert!(fs::read_to_string(&cfg)
            .unwrap()
            // alpharust-ignore: no-hardcoded-urls
            .contains("site: 'https://exemple.com',"));
        // alpharust-ignore: no-hardcoded-urls
        patch_astro_site(d.path(), "https://autre.org").unwrap();
        let t = fs::read_to_string(&cfg).unwrap();
        // alpharust-ignore: no-hardcoded-urls
        assert!(t.contains("site: 'https://autre.org'") && !t.contains("exemple.com"));
        assert!(patch_astro_site(d.path(), "https://a'b").is_err());
    }

    #[test]
    fn laravel_env_and_routes_patches() {
        let d = tempfile::tempdir().unwrap();
        fs::create_dir_all(d.path().join("routes")).unwrap();
        fs::write(
            d.path().join(".env.example"),
            "APP_NAME=Laravel\nDB_CONNECTION=sqlite\n# DB_HOST=127.0.0.1\n# DB_PORT=3306\n# DB_DATABASE=laravel\n# DB_USERNAME=root\n# DB_PASSWORD=\n",
        )
        .unwrap();
        patch_laravel_env(d.path(), Database::Pgsql, "Mon-Site").unwrap();
        let e = fs::read_to_string(d.path().join(".env.example")).unwrap();
        assert!(
            e.contains("DB_CONNECTION=pgsql")
                && e.contains("DB_PORT=5432")
                && e.contains("DB_DATABASE=mon_site")
        );
        assert!(e.contains("DB_USERNAME=postgres") && !e.contains("# DB_HOST"));
        assert_eq!(e.matches("DB_CONNECTION").count(), 1);

        fs::write(d.path().join("routes/web.php"), "<?php\n\nuse X;\n").unwrap();
        patch_laravel_routes(d.path()).unwrap();
        patch_laravel_routes(d.path()).unwrap();
        let w = fs::read_to_string(d.path().join("routes/web.php")).unwrap();
        assert_eq!(w.matches("pages.php").count(), 1);
    }

    #[test]
    fn django_email_settings_use_mailers() {
        let d = tempfile::tempdir().unwrap();
        let dir = d.path().join("vitrine/settings");
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("base.py"),
            "import os\nMAILERS = {\"default\": {\"BACKEND\": \"django.core.mail.backends.console.EmailBackend\"}}\n",
        )
        .unwrap();
        let req = crate::scaffold::Request::new(crate::scaffold::Framework::Wagtail, "vitrine");
        fs::write(
            dir.join("dev.py"),
            "from .base import *\n\nMAILERS = {\n    \"default\": {\n        \"BACKEND\": \"django.core.mail.backends.console.EmailBackend\",\n    },\n}\n",
        )
        .unwrap();
        patch_django_email_settings(d.path(), &req).unwrap();
        let t = fs::read_to_string(dir.join("base.py")).unwrap();
        assert!(t.contains("AlphaRust-MAILERS"), "{t}");
        assert!(t.contains("\"host\": os.environ.get(\"EMAIL_HOST\""));
        assert!(!t.contains("EMAIL_HOST = os.environ.get"));
        let dev = fs::read_to_string(dir.join("dev.py")).unwrap();
        assert!(dev.contains("AlphaRust-MAILERS-DEV"), "{dev}");
        assert!(dev.contains("os.environ.get(\"EMAIL_HOST\")"), "{dev}");
        let base_len = t.len();
        let dev_len = dev.len();
        patch_django_email_settings(d.path(), &req).unwrap();
        assert_eq!(
            fs::read_to_string(dir.join("base.py")).unwrap().len(),
            base_len
        );
        assert_eq!(
            fs::read_to_string(dir.join("dev.py")).unwrap().len(),
            dev_len
        );
    }

    #[test]
    fn laravel_user_gets_must_verify_email() {
        let d = tempfile::tempdir().unwrap();
        let dir = d.path().join("app/Models");
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("User.php"),
            "<?php\n\nnamespace App\\Models;\n\n// use Illuminate\\Contracts\\Auth\\MustVerifyEmail;\nuse Illuminate\\Foundation\\Auth\\User as Authenticatable;\n\nclass User extends Authenticatable\n{\n}\n",
        )
        .unwrap();
        let msg = patch_laravel_must_verify_email(d.path()).unwrap();
        assert!(msg.contains("MustVerifyEmail"), "{msg}");
        let t = fs::read_to_string(dir.join("User.php")).unwrap();
        assert!(t.contains("use Illuminate\\Contracts\\Auth\\MustVerifyEmail;"));
        assert!(!t.contains("// use Illuminate\\Contracts\\Auth\\MustVerifyEmail;"));
        assert!(t.contains("class User extends Authenticatable implements MustVerifyEmail"));
        assert!(patch_laravel_must_verify_email(d.path())
            .unwrap()
            .is_empty());
    }

    #[test]
    fn requirements_are_appended_once() {
        let d = tempfile::tempdir().unwrap();
        fs::write(d.path().join("requirements.txt"), "Django>=6\nwagtail>=8").unwrap();
        append_requirements(d.path(), &["psycopg[binary]".into(), "django".into()]).unwrap();
        let t = fs::read_to_string(d.path().join("requirements.txt")).unwrap();
        assert_eq!(t, "Django>=6\nwagtail>=8\npsycopg[binary]\n");
    }

    #[test]
    fn prepare_protects_foreign_directories() {
        let d = tempfile::tempdir().unwrap();
        let target = d.path().join("proj");
        fs::create_dir_all(&target).unwrap();
        fs::write(target.join("precieux.txt"), "x").unwrap();
        let mut req = Request::new(super::super::Framework::Rust, "proj");
        req.path = Some(target.clone());
        // sans --force : refus
        assert!(prepare(&req, &target, &mut |_| {}).is_err());
        // avec --force mais sans manifeste : refus (dossier étranger)
        req.force = true;
        let e = prepare(&req, &target, &mut |_| {}).unwrap_err().to_string();
        assert!(
            e.contains("n'est pas un projet généré par AlphaRust"),
            "{e}"
        );
        assert!(target.join("precieux.txt").exists());
        // avec manifeste : remplacement autorisé
        fs::write(target.join(MANIFEST), "{}").unwrap();
        prepare(&req, &target, &mut |_| {}).unwrap();
        assert!(!target.exists());
        // dossier vide : accepté
        fs::create_dir_all(&target).unwrap();
        req.force = false;
        prepare(&req, &target, &mut |_| {}).unwrap();
    }
    #[test]
    fn database_urls_are_masked_in_the_manifest() {
        let creds = format!("{}:{}", "admin", "secret");
        let url = format!("postgresql://{creds}@db.example:5432/app");
        assert_eq!(
            mask_url_credentials(&url),
            "postgresql://***@db.example:5432/app"
        );
        assert_eq!(mask_url_credentials("./data/app.db"), "./data/app.db");
        let mut v = json!({"options": {"db_url": url, "other": "x"}});
        redact_secrets(&mut v);
        assert_eq!(
            v["options"]["db_url"],
            "postgresql://***@db.example:5432/app"
        );
        assert_eq!(v["options"]["other"], "x");
    }

    #[test]
    fn tsconfig_paths_and_astro_config_are_patched() {
        let d = tempfile::tempdir().unwrap();
        fs::write(
            d.path().join("tsconfig.json"),
            r#"{"extends":"astro/tsconfigs/strict"}"#,
        )
        .unwrap();
        patch_tsconfig_paths(d.path()).unwrap();
        let t: Value =
            serde_json::from_str(&fs::read_to_string(d.path().join("tsconfig.json")).unwrap())
                .unwrap();
        assert_eq!(t["compilerOptions"]["paths"]["@lib/*"][0], "src/lib/*");
        assert_eq!(
            t["compilerOptions"]["paths"]["@database/*"][0],
            "src/database/*"
        );
        assert_eq!(t["extends"], "astro/tsconfigs/strict");
    }

    #[test]
    fn css_theme_file_is_written_and_validated() {
        let d = tempfile::tempdir().unwrap();
        let summary = write_css_theme(
            d.path(),
            &super::super::theme::ThemeColors::default(),
            "color",
        )
        .unwrap();
        assert!(summary.contains("primary"));
        let css = fs::read_to_string(d.path().join("src/styles/themes/theme.css")).unwrap();
        assert!(css.contains("--color-primary") && css.contains(":root[data-theme='dark']"));
        let bad = super::super::theme::ThemeColors {
            primary: "pas-une-couleur".into(),
            ..Default::default()
        };
        assert!(write_css_theme(d.path(), &bad, "brand").is_err());
    }

    /// Rend les couches d'un projet Astro (sans lancer aucun outil) dans un dossier temporaire.
    fn render_design(
        configure: impl FnOnce(&mut super::super::astro::AstroOptions),
    ) -> tempfile::TempDir {
        use super::super::{plan, Action, Framework, Options, Request};
        let mut o = super::super::astro::AstroOptions::default();
        configure(&mut o);
        let theme = o.theme.clone();
        let prefix = o.theme_prefix();
        let mut req = Request::new(Framework::Astro, "demo");
        req.options = Options::Astro(o);
        let p = plan(&req).expect("plan valide");
        let ctx = build_ctx(&req, &p).expect("contexte de templates");
        let dir = tempfile::tempdir().unwrap();
        for s in &p.steps {
            match &s.action {
                Action::Do(Internal::Layer(l)) => {
                    layer::apply(l, &ctx, dir.path()).map(|_| ()).unwrap();
                }
                Action::Do(Internal::DesignKit(t)) => {
                    write_design_kit(dir.path(), *t).unwrap();
                }
                _ => {}
            }
        }
        if let Some(t) = theme {
            write_css_theme(dir.path(), &t, prefix).unwrap();
        }
        dir
    }

    fn all_files(dir: &Path) -> Vec<std::path::PathBuf> {
        let mut out = Vec::new();
        for e in fs::read_dir(dir).unwrap().flatten() {
            if e.path().is_dir() {
                out.extend(all_files(&e.path()));
            } else {
                out.push(e.path());
            }
        }
        out
    }

    /// Chaque `@import "./x.css"` d'une feuille doit pointer vers un fichier réellement présent.
    fn assert_imports_resolve(styles: &Path, sheet: &str, generated_by_tools: &[&str]) {
        let text = fs::read_to_string(styles.join(sheet)).unwrap();
        for line in text
            .lines()
            .filter(|l| l.trim_start().starts_with("@import"))
        {
            let Some(rel) = line.split(['"', '\'']).nth(1) else {
                continue;
            };
            if !rel.starts_with("./") || generated_by_tools.contains(&rel) {
                continue;
            }
            assert!(
                styles.join(rel).is_file(),
                "{sheet} importe {rel} qui n'existe pas"
            );
        }
    }

    #[test]
    fn design_system_layout_is_identical_for_every_ui_option() {
        use super::super::platform::UiKit;
        let brand = Some(super::super::theme::ThemeColors::default());
        type Configure = Box<dyn Fn(&mut super::super::astro::AstroOptions)>;
        let cases: Vec<(&str, Configure)> = vec![
            ("css simple", Box::new(|_| {})),
            (
                "tailwind",
                Box::new(|o| o.integrations = vec!["tailwind".into()]),
            ),
            ("starwind", Box::new(|o| o.ui = UiKit::Starwind)),
            ("concordia", Box::new(|o| o.ui = UiKit::Concordia)),
        ];
        for (name, cfg) in cases {
            let theme = brand.clone();
            let dir = render_design(|o| {
                cfg(o);
                o.theme = theme;
            });
            let styles = dir.path().join("src/styles");
            for f in [
                "global.css",
                "base.css",
                "tokens/colors.css",
                "tokens/typography.css",
                "tokens/spacing.css",
                "tokens/components.css",
                "tokens/site.css",
                "themes/theme.css",
                "components/layout.css",
                "components/button.css",
                "components/custom.css",
            ] {
                assert!(styles.join(f).is_file(), "{name} : src/styles/{f} attendu");
            }
            assert_imports_resolve(&styles, "global.css", &["./starwind.css"]);
            let entry = fs::read_to_string(styles.join("global.css")).unwrap();
            assert!(entry.contains("themes/theme.css") && entry.contains("components/custom.css"));
            let theme_css = fs::read_to_string(styles.join("themes/theme.css")).unwrap();
            let var = if name == "concordia" {
                "--color-primary"
            } else {
                "--brand-primary"
            };
            assert!(theme_css.contains(var), "{name} : {var} dans theme.css");
            for f in all_files(&styles) {
                let t = fs::read_to_string(&f).unwrap();
                assert!(
                    !t.contains("@@"),
                    "directive non résolue dans {}",
                    f.display()
                );
            }
            let readme = fs::read_to_string(dir.path().join("README.md")).unwrap();
            assert!(readme.contains("Personnaliser le design"), "{name}");
            assert!(dir.path().join("docs/design.md").is_file(), "{name}");
            assert!(
                dir.path().join("scripts/theme-check.mjs").is_file(),
                "{name}"
            );
        }
    }

    #[test]
    fn starwind_components_have_a_file_each_and_target_real_slots() {
        use super::super::platform::UiKit;
        let dir = render_design(|o| o.ui = UiKit::Starwind);
        let atoms = dir.path().join("src/components/atoms");
        for a in super::super::platform::STARWIND_ATOMS {
            assert!(atoms.join(a).is_dir(), "composant atomic manquant : {a}");
        }
        assert!(dir.path().join("src/lib/starwind/positioning.ts").is_file());
        assert!(dir
            .path()
            .join("src/components/wow/ScrollReveal.astro")
            .is_file());
        let mut sources = String::new();
        for f in all_files(&atoms) {
            if f.extension().is_some_and(|e| e == "astro") {
                sources.push_str(&fs::read_to_string(f).unwrap());
            }
        }
        let comps = dir.path().join("src/styles/components");
        let mut hooks = 0;
        for f in all_files(&comps) {
            let css = fs::read_to_string(&f).unwrap();
            for slot in css.split("[data-slot='").skip(1) {
                let slot = slot.split('\'').next().unwrap();
                hooks += 1;
                assert!(
                    sources.contains(&format!("data-slot=\"{slot}\"")),
                    "{} cible [data-slot='{slot}'] absent des composants",
                    f.display()
                );
            }
        }
        assert!(hooks >= 11, "{hooks} hooks de composants");
        // l'entrée charge chaque fichier de composant Starwind
        let entry = fs::read_to_string(dir.path().join("src/styles/global.css")).unwrap();
        for c in ["input", "select", "dialog", "tabs", "table", "tooltip"] {
            assert!(entry.contains(&format!("./components/{c}.css")), "{c}");
        }
    }

    #[test]
    fn concordia_keeps_its_files_verbatim_and_other_kits_have_none_of_them() {
        use super::super::platform::UiKit;
        let cc = render_design(|o| o.ui = UiKit::Concordia);
        let tpl = Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/layers/ui-concordia");
        for f in [
            "src/styles/base.css",
            "src/styles/tokens/colors.css",
            "src/styles/tokens/components.css",
            "src/styles/components/initial.css",
        ] {
            assert_eq!(
                fs::read(cc.path().join(f)).unwrap(),
                fs::read(tpl.join(f)).unwrap(),
                "{f} doit rester identique au dépôt Concordia"
            );
        }
        let plain = render_design(|_| {});
        assert!(!plain.path().join("src/components/ui").exists());
        assert!(!plain.path().join("src/components/atoms").exists());
        assert!(!plain
            .path()
            .join("src/styles/components/retro.css")
            .exists());
    }
}
