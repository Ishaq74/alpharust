//! Bibliothèque de l'utilisateur : **starters** (projets types), **règles** (regex ou checkers paramétrés) et **profils**.
//!
//! Trois couches, la plus à droite l'emporte :
//! 1. *fournis* : starters codés ici (préréglages Astro, projets vides, sites vitrine) ;
//! 2. *dépôt* : `starters/`, `rules/`, `profiles/` du dépôt AlphaRust (versionnés avec Git) ;
//! 3. *personnel* : `<dossier personnel>/{starters,rules,profiles}` (voir [`crate::paths::user_dir`]).
//!
//! `promote` fait passer un élément personnel dans le dépôt. Toutes les fonctions prennent le dossier à utiliser en
//! paramètre : elles sont testables sans toucher au vrai dossier personnel.

use crate::engine::{runner, validate};
use crate::parser::Rule;
use crate::profiles::Profile;
use crate::scaffold::astro::{AstroOptions, Template};
use crate::scaffold::laravel::LaravelOptions;
use crate::scaffold::platform::PRESETS;
use crate::scaffold::wagtail::WagtailOptions;
use crate::scaffold::{Framework, Options, Request};
use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

pub const SOURCE_BUILTIN: &str = "fourni";
pub const SOURCE_REPO: &str = "dépôt";
pub const SOURCE_USER: &str = "personnel";

/// Identifiant : minuscules, chiffres, `-` et `_` (48 caractères au plus), pour un nom de fichier sûr.
pub fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 48
        && id.starts_with(|c: char| c.is_ascii_lowercase() || c.is_ascii_digit())
        && id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
}

fn check_id(kind: &str, id: &str) -> Result<()> {
    if !valid_id(id) {
        bail!(
            "identifiant de {kind} invalide `{id}` : minuscules, chiffres, `-` et `_` (48 au plus)"
        );
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Starters
// ---------------------------------------------------------------------------

/// Un projet type : toutes les options d'une génération, sauf le nom et la destination.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Starter {
    pub id: String,
    pub label: String,
    #[serde(default)]
    pub description: String,
    /// `fourni`, `dépôt` ou `personnel` (renseigné au chargement).
    #[serde(default)]
    pub source: String,
    /// Demande de génération sans `name`, `path` ni `force` (même format que `POST /api/jobs`).
    pub request: Value,
}

impl Starter {
    pub fn framework(&self) -> Option<Framework> {
        self.request
            .get("framework")
            .and_then(Value::as_str)
            .and_then(Framework::parse)
    }

    /// La demande de génération prête à l'emploi pour un projet `name`.
    pub fn to_request(&self, name: &str) -> Result<Request> {
        let mut v = self.request.clone();
        let obj = v
            .as_object_mut()
            .context("le starter n'est pas un objet JSON")?;
        obj.insert("name".into(), json!(name));
        serde_json::from_value(v).with_context(|| format!("starter `{}` invalide", self.id))
    }

    /// JSON pour l'API : le framework est mis en évidence.
    pub fn summary(&self) -> Value {
        json!({
            "id": self.id,
            "label": self.label,
            "description": self.description,
            "source": self.source,
            "framework": self.framework().map(Framework::id),
            "request": self.request,
        })
    }
}

/// La demande sans les champs propres à un projet précis.
fn starter_request(req: &Request) -> Result<Value> {
    let mut v = serde_json::to_value(req)?;
    if let Some(o) = v.as_object_mut() {
        for k in ["name", "path", "force"] {
            o.remove(k);
        }
    }
    Ok(v)
}

fn builtin_starter(id: &str, label: &str, description: &str, options: Options) -> Starter {
    let req = Request::new(options.framework(), "starter");
    let req = Request { options, ..req };
    Starter {
        id: id.into(),
        label: label.into(),
        description: description.into(),
        source: SOURCE_BUILTIN.into(),
        request: starter_request(&req).unwrap_or(Value::Null),
    }
}

/// Starters fournis avec AlphaRust : les préréglages Astro, des projets vides et des sites vitrine.
pub fn builtin_starters() -> Vec<Starter> {
    let mut out = Vec::new();
    for p in PRESETS {
        let mut o = AstroOptions {
            template: Template::Alpharust,
            ..AstroOptions::default()
        };
        p.apply(&mut o);
        out.push(builtin_starter(
            p.id,
            p.label,
            p.description,
            Options::Astro(o),
        ));
    }
    out.push(builtin_starter(
        "astro-vide",
        "Astro : projet vide",
        "Le modèle officiel « minimal » d'Astro, avec la configuration qualité AlphaRust.",
        Options::Astro(AstroOptions {
            template: Template::Minimal,
            ..AstroOptions::default()
        }),
    ));
    out.push(builtin_starter(
        "laravel-vide",
        "Laravel : projet vide",
        "Le squelette officiel `laravel/laravel`, SQLite, migrations et tests exécutés.",
        Options::Laravel(LaravelOptions::default()),
    ));
    out.push(builtin_starter(
        "laravel-vitrine",
        "Laravel : site vitrine CSS pur",
        "Site vitrine (pages, blog, services, contact) en CSS pur, sans Tailwind, fr et en.",
        Options::Laravel(LaravelOptions {
            ui: true,
            kit: true,
            ..LaravelOptions::default()
        }),
    ));
    out.push(builtin_starter(
        "laravel-vitrine-comptes",
        "Laravel : vitrine Starwind avec comptes",
        "Site vitrine Tailwind + Starwind, comptes (Fortify), fr et en.",
        Options::Laravel(LaravelOptions {
            ui: true,
            kit: true,
            starwind: true,
            auth: true,
            ..LaravelOptions::default()
        }),
    ));
    out.push(builtin_starter(
        "wagtail-vide",
        "Wagtail : projet vide",
        "Un CMS Wagtail créé par `wagtail start`, SQLite, migrations exécutées.",
        Options::Wagtail(WagtailOptions::default()),
    ));
    out.push(builtin_starter(
        "wagtail-vitrine",
        "Wagtail : site vitrine CSS pur",
        "Site vitrine éditable dans l'admin Wagtail, CSS pur, fr et en.",
        Options::Wagtail(WagtailOptions {
            ui: true,
            kit: true,
            ..WagtailOptions::default()
        }),
    ));
    out.push(builtin_starter(
        "rust-bin",
        "Rust : application",
        "Un crate binaire créé par `cargo new`, avec tests, rustfmt et clippy.",
        Options::Rust(Default::default()),
    ));
    out
}

fn read_starters(dir: &Path, source: &str) -> Vec<Starter> {
    let Ok(rd) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = rd
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "json"))
        .collect();
    files.sort();
    files
        .into_iter()
        .filter_map(|p| {
            let text = fs::read_to_string(&p).ok()?;
            let mut s: Starter = serde_json::from_str(&text).ok()?;
            if s.id.is_empty() {
                s.id = p.file_stem()?.to_string_lossy().into_owned();
            }
            s.source = source.into();
            Some(s)
        })
        .collect()
}

/// Tous les starters : fournis, puis ceux du dépôt, puis les personnels (un même identifiant est remplacé).
pub fn list_starters(user: &Path, repo: &Path) -> Vec<Starter> {
    let mut all = builtin_starters();
    for s in read_starters(&repo.join("starters"), SOURCE_REPO)
        .into_iter()
        .chain(read_starters(&user.join("starters"), SOURCE_USER))
    {
        match all.iter().position(|x| x.id == s.id) {
            Some(i) => all[i] = s,
            None => all.push(s),
        }
    }
    all
}

pub fn find_starter(user: &Path, repo: &Path, id: &str) -> Option<Starter> {
    list_starters(user, repo).into_iter().find(|s| s.id == id)
}

/// Enregistre un starter personnel à partir d'une demande de génération (celle du formulaire).
pub fn save_starter(
    user: &Path,
    id: &str,
    label: &str,
    description: &str,
    request: &Value,
) -> Result<Starter> {
    check_id("starter", id)?;
    let label = label.trim();
    if label.is_empty() || label.len() > 80 {
        bail!("le nom du starter est requis (80 caractères au plus)");
    }
    let mut request = request.clone();
    let obj = request
        .as_object_mut()
        .context("la demande doit être un objet JSON")?;
    for k in ["name", "path", "force"] {
        obj.remove(k);
    }
    let starter = Starter {
        id: id.into(),
        label: label.into(),
        description: description.trim().into(),
        source: SOURCE_USER.into(),
        request,
    };
    // la demande doit être valide : on la teste avec un nom d'essai
    starter
        .to_request("starter-test")?
        .validate()
        .context("ces options ne forment pas un projet valide")?;
    let dir = user.join("starters");
    fs::create_dir_all(&dir)?;
    fs::write(
        dir.join(format!("{id}.json")),
        serde_json::to_string_pretty(&starter)? + "\n",
    )?;
    Ok(starter)
}

pub fn delete_starter(user: &Path, id: &str) -> Result<()> {
    check_id("starter", id)?;
    let path = user.join("starters").join(format!("{id}.json"));
    if !path.is_file() {
        bail!("starter personnel `{id}` introuvable (les starters fournis ne se suppriment pas : dupliquez-les)");
    }
    fs::remove_file(path)?;
    Ok(())
}

// ---------------------------------------------------------------------------
// Règles et checkers paramétrés
// ---------------------------------------------------------------------------

/// Une règle écrite dans l'interface : une regex **ou** un checker existant avec ses arguments.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RuleDraft {
    pub name: String,
    pub apply: String,
    pub severity: String,
    pub pattern: Option<String>,
    pub checker: Option<String>,
    pub args: Map<String, Value>,
    pub message: Option<String>,
    /// `any` (défaut) ou `code` (commentaires ignorés).
    pub scope: String,
    pub description: String,
    pub bad: Vec<String>,
    pub good: Vec<String>,
    /// Nom de fichier fictif des exemples (son extension choisit la syntaxe de commentaires de `scope: code`).
    pub file: Option<String>,
}

fn q(s: &str) -> String {
    serde_json::to_string(s).unwrap_or_else(|_| "\"\"".into())
}

impl RuleDraft {
    fn non_empty(o: &Option<String>) -> Option<&str> {
        o.as_deref().map(str::trim).filter(|s| !s.is_empty())
    }

    /// Fichier Markdown de la règle (frontmatter YAML écrit en JSON : toujours un YAML valide).
    pub fn markdown(&self, name: &str) -> Result<String> {
        check_id("règle", name)?;
        if self.apply.trim().is_empty() {
            bail!("`apply` est requis (par exemple `*.js` ou `javascript`)");
        }
        let pattern = Self::non_empty(&self.pattern);
        let checker = Self::non_empty(&self.checker);
        if pattern.is_some() == checker.is_some() {
            bail!("indiquer soit un motif (regex), soit un checker, pas les deux ni aucun");
        }
        let severity = if self.severity.is_empty() {
            "warning"
        } else {
            &self.severity
        };
        let mut md = format!(
            "---\nname: {}\napply: {}\nseverity: {}\n",
            q(name),
            q(self.apply.trim()),
            q(severity)
        );
        if let Some(p) = pattern {
            md.push_str(&format!("pattern: {}\n", q(p)));
        }
        if let Some(c) = checker {
            md.push_str(&format!("checker: {}\n", q(c)));
            if !self.args.is_empty() {
                md.push_str(&format!(
                    "args: {}\n",
                    serde_json::to_string(&self.args).context("arguments")?
                ));
            }
        }
        let message = Self::non_empty(&self.message);
        if let Some(m) = message {
            md.push_str(&format!("message: {}\n", q(m)));
        }
        if self.scope == "code" {
            md.push_str("scope: code\n");
        } else if !self.scope.is_empty() && self.scope != "any" {
            bail!("`scope` doit valoir `any` ou `code`");
        }
        if !self.bad.is_empty() || !self.good.is_empty() {
            md.push_str("examples:\n");
            if let Some(f) = Self::non_empty(&self.file) {
                md.push_str(&format!("  file: {}\n", q(f)));
            }
            let arr = |v: &[String]| serde_json::to_string(v).unwrap_or_else(|_| "[]".into());
            md.push_str(&format!(
                "  bad: {}\n  good: {}\n",
                arr(&self.bad),
                arr(&self.good)
            ));
        }
        md.push_str("---\n\n");
        md.push_str(&format!("# {}\n", message.unwrap_or(name)));
        if !self.description.trim().is_empty() {
            md.push_str(&format!("\n{}\n", self.description.trim()));
        }
        Ok(md)
    }

    /// La règle, validée comme un fichier de `rules/` (regex compilable, checker connu, exemples bien formés).
    pub fn to_rule(&self, name: &str) -> Result<Rule> {
        let md = self.markdown(name)?;
        let mut rule = Rule::from_markdown(Path::new(&format!("{name}.md")), &md)?;
        rule.id = format!("user/{name}");
        Ok(rule)
    }
}

/// Enregistre une règle personnelle. Refuse une règle dont les exemples `bad` / `good` ne se comportent pas comme annoncé.
pub fn save_rule(user: &Path, draft: &RuleDraft) -> Result<String> {
    let name = draft.name.trim();
    let rule = draft.to_rule(name)?;
    let problems = validate::rule_example_problems(&rule);
    if !problems.is_empty() {
        bail!("exemples incohérents :\n{}", problems.join("\n"));
    }
    let dir = user.join("rules");
    fs::create_dir_all(&dir)?;
    fs::write(dir.join(format!("{name}.md")), draft.markdown(name)?)?;
    Ok(rule.id)
}

pub fn delete_rule(user: &Path, id: &str) -> Result<()> {
    let name = id
        .strip_prefix("user/")
        .context("seules les règles personnelles (`user/…`) se suppriment")?;
    check_id("règle", name)?;
    let path = user.join("rules").join(format!("{name}.md"));
    if !path.is_file() {
        bail!("règle personnelle `{id}` introuvable");
    }
    fs::remove_file(path)?;
    Ok(())
}

static TEST_COUNTER: AtomicUsize = AtomicUsize::new(0);

/// Essaie la règle sur un extrait : lignes détectées (`[{line, message}]`). Rien n'est enregistré.
pub fn test_rule(draft: &RuleDraft, sample: &str, file: &str) -> Result<Vec<Value>> {
    if sample.len() > 200_000 {
        bail!("extrait trop long (200 000 caractères au plus)");
    }
    let name = if draft.name.trim().is_empty() {
        "essai"
    } else {
        draft.name.trim()
    };
    let rule = draft.to_rule(name)?;
    let file = Path::new(file)
        .file_name()
        .map(|f| f.to_string_lossy().into_owned())
        .filter(|f| !f.is_empty() && !f.starts_with('.'))
        .unwrap_or_else(|| "example.txt".into());
    let dir = std::env::temp_dir().join(format!(
        "alpharust-ruletest-{}-{}",
        std::process::id(),
        TEST_COUNTER.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(&dir)?;
    let outcome = (|| -> Result<Vec<Value>> {
        fs::write(dir.join(&file), sample)?;
        let report = runner::run_with(
            &[rule],
            &dir,
            &runner::Options {
                respect_gitignore: false,
                ..runner::Options::default()
            },
        )?;
        Ok(report
            .violations
            .iter()
            .map(|v| json!({"line": v.line, "message": v.message}))
            .collect())
    })();
    let _ = fs::remove_dir_all(&dir);
    outcome
}

// ---------------------------------------------------------------------------
// Profils
// ---------------------------------------------------------------------------

#[derive(Serialize)]
struct ProfileOut<'a> {
    name: &'a str,
    description: &'a str,
    rules: &'a [String],
}

/// Enregistre un profil personnel : une liste de motifs (id, glob ou nom de règle). Tout motif doit viser une règle.
pub fn save_profile(user: &Path, name: &str, description: &str, patterns: &[String]) -> Result<()> {
    check_id("profil", name)?;
    let patterns: Vec<String> = patterns
        .iter()
        .map(|p| p.trim().to_string())
        .filter(|p| !p.is_empty())
        .collect();
    if patterns.is_empty() {
        bail!("un profil sélectionne au moins une règle");
    }
    if patterns
        .iter()
        .any(|p| p.len() > 120 || p.chars().any(char::is_control))
    {
        bail!("motif de règle invalide");
    }
    let rules = Rule::load_all()?;
    let probe = Profile {
        name: name.into(),
        description: String::new(),
        rule_names: patterns.clone(),
    };
    let unknown = probe.unmatched_patterns(&rules);
    if !unknown.is_empty() {
        bail!(
            "ces motifs ne correspondent à aucune règle : {}",
            unknown.join(", ")
        );
    }
    let dir = user.join("profiles");
    fs::create_dir_all(&dir)?;
    let text = toml::to_string(&ProfileOut {
        name,
        description: description.trim(),
        rules: &patterns,
    })?;
    fs::write(dir.join(format!("{name}.toml")), text)?;
    Ok(())
}

pub fn delete_profile(user: &Path, name: &str) -> Result<()> {
    check_id("profil", name)?;
    let path = user.join("profiles").join(format!("{name}.toml"));
    if !path.is_file() {
        bail!("profil personnel `{name}` introuvable");
    }
    fs::remove_file(path)?;
    Ok(())
}

/// Les profils avec leur origine et le nombre de règles sélectionnées.
pub fn profiles_info(user: &Path, repo_profiles: &Path) -> Vec<Value> {
    let all = Rule::load_all().unwrap_or_default();
    Profile::list()
        .unwrap_or_default()
        .into_iter()
        .map(|name| {
            let user_file = user.join("profiles").join(format!("{name}.toml"));
            let in_repo = repo_profiles.join(format!("{name}.toml")).is_file();
            let p = Profile::load(&name).ok();
            json!({
                "name": name,
                "description": p.as_ref().map(|p| p.description.clone()).unwrap_or_default(),
                "patterns": p.as_ref().map(|p| p.rule_names.clone()).unwrap_or_default(),
                "rules": p.as_ref().map_or(0, |p| p.select(all.clone()).len()),
                "source": if in_repo { SOURCE_REPO } else if user_file.is_file() { SOURCE_USER } else { SOURCE_BUILTIN },
            })
        })
        .collect()
}

// ---------------------------------------------------------------------------
// Promotion dans le dépôt
// ---------------------------------------------------------------------------

/// Déplace un élément personnel (`starter`, `rule`, `profile`) dans le dépôt AlphaRust (`root`), pour le versionner.
pub fn promote(user: &Path, root: &Path, kind: &str, id: &str) -> Result<String> {
    if !(root.join("rules").is_dir() && root.join("profiles").is_dir()) {
        bail!(
            "pas de dépôt AlphaRust ici ({}) : la promotion demande une copie du dépôt",
            root.display()
        );
    }
    check_id(kind, id)?;
    let (src, dst) = match kind {
        "starter" => (
            user.join("starters").join(format!("{id}.json")),
            root.join("starters").join(format!("{id}.json")),
        ),
        "rule" => (
            user.join("rules").join(format!("{id}.md")),
            root.join("rules").join("custom").join(format!("{id}.md")),
        ),
        "profile" => (
            user.join("profiles").join(format!("{id}.toml")),
            root.join("profiles").join(format!("{id}.toml")),
        ),
        other => bail!("type inconnu `{other}` (starter, rule ou profile)"),
    };
    if !src.is_file() {
        bail!("`{id}` n'existe pas dans votre dossier personnel");
    }
    if dst.exists() {
        bail!("{} existe déjà dans le dépôt", dst.display());
    }
    if let Some(parent) = dst.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::copy(&src, &dst)?;
    fs::remove_file(&src)?;
    Ok(dst.display().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draft() -> RuleDraft {
        RuleDraft {
            name: "no-console-log".into(),
            apply: "javascript".into(),
            severity: "warning".into(),
            pattern: Some(r"console\.log\(".into()),
            scope: "code".into(),
            message: Some("Pas de console.log".into()),
            description: "Utiliser le logger.".into(),
            bad: vec!["console.log(x)".into()],
            good: vec!["logger.info(x)".into(), "// console.log(x)".into()],
            file: Some("a.js".into()),
            ..RuleDraft::default()
        }
    }

    #[test]
    fn ids_are_safe_file_names() {
        for ok in ["a", "mon-starter_2", "0abc"] {
            assert!(valid_id(ok), "{ok}");
        }
        for bad in ["", "A", "-x", "a b", "../x", "a/b", "é", &"a".repeat(49)] {
            assert!(!valid_id(bad), "{bad}");
        }
    }

    #[test]
    fn every_builtin_starter_is_a_valid_request() {
        let all = builtin_starters();
        assert!(all.len() >= 12);
        let mut ids: Vec<&str> = all.iter().map(|s| s.id.as_str()).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), all.len(), "identifiants uniques");
        for s in &all {
            assert!(valid_id(&s.id), "{}", s.id);
            let r = s
                .to_request("demo")
                .unwrap_or_else(|e| panic!("{}: {e:#}", s.id));
            r.validate().unwrap_or_else(|e| panic!("{}: {e:#}", s.id));
            assert_eq!(Some(r.framework()), s.framework());
        }
    }

    #[test]
    fn user_starters_round_trip_override_and_delete() {
        let user = tempfile::tempdir().unwrap();
        let repo = tempfile::tempdir().unwrap();
        let mut req = Request::new(Framework::Rust, "x");
        req.options = Options::Rust(Default::default());
        let value = serde_json::to_value(&req).unwrap();

        let s = save_starter(user.path(), "mon-crate", "Mon crate", "pour moi", &value).unwrap();
        assert_eq!(s.source, SOURCE_USER);
        assert!(
            s.request.get("name").is_none(),
            "le nom du projet n'est pas stocké"
        );
        let found = find_starter(user.path(), repo.path(), "mon-crate").unwrap();
        assert_eq!(found.label, "Mon crate");
        assert_eq!(found.to_request("autre").unwrap().name, "autre");

        // un starter personnel remplace un starter fourni de même identifiant
        save_starter(user.path(), "rust-bin", "Mon rust", "", &value).unwrap();
        let over = find_starter(user.path(), repo.path(), "rust-bin").unwrap();
        assert_eq!(
            (over.label.as_str(), over.source.as_str()),
            ("Mon rust", SOURCE_USER)
        );

        // la couche dépôt est lue aussi
        fs::create_dir_all(repo.path().join("starters")).unwrap();
        fs::write(
            repo.path().join("starters/equipe.json"),
            serde_json::to_string(&Starter {
                id: "equipe".into(),
                label: "Équipe".into(),
                description: String::new(),
                source: String::new(),
                request: value.clone(),
            })
            .unwrap(),
        )
        .unwrap();
        assert_eq!(
            find_starter(user.path(), repo.path(), "equipe")
                .unwrap()
                .source,
            SOURCE_REPO
        );

        delete_starter(user.path(), "mon-crate").unwrap();
        assert!(find_starter(user.path(), repo.path(), "mon-crate").is_none());
        assert!(
            delete_starter(user.path(), "astro-vide").is_err(),
            "un starter fourni ne se supprime pas"
        );
    }

    #[test]
    fn invalid_starters_are_refused() {
        let user = tempfile::tempdir().unwrap();
        let ok = serde_json::to_value(Request::new(Framework::Rust, "x")).unwrap();
        assert!(save_starter(user.path(), "Bad Id", "x", "", &ok).is_err());
        assert!(save_starter(user.path(), "ok", "  ", "", &ok).is_err());
        assert!(save_starter(user.path(), "ok", "x", "", &json!([1])).is_err());
        // options incohérentes : Wagtail exige l'installation
        let mut bad = Request::new(Framework::Wagtail, "x");
        bad.install = false;
        let bad = serde_json::to_value(&bad).unwrap();
        assert!(save_starter(user.path(), "ok", "x", "", &bad).is_err());
    }

    #[test]
    fn a_rule_is_written_validated_loaded_and_deleted() {
        let user = tempfile::tempdir().unwrap();
        let id = save_rule(user.path(), &draft()).unwrap();
        assert_eq!(id, "user/no-console-log");
        let text = fs::read_to_string(user.path().join("rules/no-console-log.md")).unwrap();
        let rule = Rule::from_markdown(Path::new("x.md"), &text).unwrap();
        assert_eq!(rule.scope, crate::parser::Scope::Code);
        assert_eq!(rule.examples.bad, ["console.log(x)"]);
        assert_eq!(rule.display_message(), "Pas de console.log");
        delete_rule(user.path(), &id).unwrap();
        assert!(!user.path().join("rules/no-console-log.md").exists());
        assert!(delete_rule(user.path(), "core/no-eval").is_err());
    }

    #[test]
    fn a_rule_whose_examples_lie_is_refused() {
        let user = tempfile::tempdir().unwrap();
        let mut d = draft();
        d.good = vec!["console.log(x)".into()];
        let err = save_rule(user.path(), &d).unwrap_err().to_string();
        assert!(err.contains("exemples incohérents"), "{err}");
        assert!(!user.path().join("rules").exists());
    }

    #[test]
    fn a_rule_needs_exactly_one_of_pattern_or_checker() {
        let mut d = draft();
        d.checker = Some("html-img-alt".into());
        assert!(d.to_rule("x").is_err());
        d.pattern = None;
        d.bad.clear();
        d.good.clear();
        d.apply = "*.html".into();
        d.scope.clear();
        assert!(d.to_rule("x").is_ok());
        d.checker = Some("inconnu".into());
        assert!(d.to_rule("x").is_err(), "checker inconnu");
        d.checker = None;
        assert!(d.to_rule("x").is_err(), "ni motif ni checker");
    }

    #[test]
    fn special_characters_survive_the_yaml_round_trip() {
        let mut d = draft();
        d.pattern = Some(r#"foo\s*"bar"\n#x: y"#.into());
        d.message = Some("Message : avec \"guillemets\" et # dièse".into());
        d.bad = vec![];
        d.good = vec![];
        let rule = d.to_rule("special").unwrap();
        assert_eq!(rule.pattern.as_deref(), Some(r#"foo\s*"bar"\n#x: y"#));
        assert_eq!(
            rule.message.as_deref(),
            Some("Message : avec \"guillemets\" et # dièse")
        );
    }

    #[test]
    fn test_rule_reports_lines_and_honors_scope() {
        let hits = test_rule(&draft(), "a\nconsole.log(1)\n// console.log(2)\n", "x.js").unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0]["line"], 2);
        // un nom de fichier dangereux est réduit à son nom
        assert!(test_rule(&draft(), "console.log(1)", "../../etc/x.js").is_ok());
        assert!(test_rule(&draft(), &"x".repeat(200_001), "x.js").is_err());
        let mut bad = draft();
        bad.pattern = Some("(".into());
        assert!(test_rule(&bad, "x", "x.js").is_err(), "regex invalide");
    }

    #[test]
    fn profiles_are_validated_against_real_rules() {
        let user = tempfile::tempdir().unwrap();
        save_profile(
            user.path(),
            "mon-profil",
            "Sécurité",
            &["core/*".to_string()],
        )
        .unwrap();
        let text = fs::read_to_string(user.path().join("profiles/mon-profil.toml")).unwrap();
        assert!(text.contains("core/*"));
        assert!(save_profile(user.path(), "vide", "", &[]).is_err());
        assert!(save_profile(user.path(), "faux", "", &["nexiste/pas".into()]).is_err());
        assert!(save_profile(user.path(), "Bad Name", "", &["core/*".into()]).is_err());
        delete_profile(user.path(), "mon-profil").unwrap();
        assert!(delete_profile(user.path(), "mon-profil").is_err());
    }

    #[test]
    fn promotion_moves_the_item_into_the_repo() {
        let user = tempfile::tempdir().unwrap();
        let root = tempfile::tempdir().unwrap();
        save_rule(user.path(), &draft()).unwrap();
        assert!(
            promote(user.path(), root.path(), "rule", "no-console-log").is_err(),
            "pas un dépôt"
        );
        fs::create_dir_all(root.path().join("rules")).unwrap();
        fs::create_dir_all(root.path().join("profiles")).unwrap();
        let dst = promote(user.path(), root.path(), "rule", "no-console-log").unwrap();
        assert!(Path::new(&dst).is_file());
        assert!(root.path().join("rules/custom/no-console-log.md").is_file());
        assert!(!user.path().join("rules/no-console-log.md").exists());
        assert!(promote(user.path(), root.path(), "rule", "no-console-log").is_err());
        assert!(promote(user.path(), root.path(), "machin", "x").is_err());
    }
}
