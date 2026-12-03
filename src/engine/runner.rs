use super::{code_view, text};
use crate::checkers::{self, Args, Checker, FileCtx, ProjectCtx};
use crate::glob::glob_match;
use crate::parser::{Rule, Scope};
use rayon::prelude::*;
use regex::Regex;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// Dossiers jamais analysés, à n'importe quelle profondeur (dépendances, caches, sorties d'outils).
const SKIP_ANYWHERE: [&str; 9] = [
    "target",
    ".git",
    "node_modules",
    ".alpharust-cache",
    ".venv",
    "__pycache__",
    ".astro",
    ".next",
    ".pytest_cache",
];
/// Dossiers ignorés seulement à la racine analysée : ailleurs, `storage/` ou `dist/` sont souvent du vrai code
/// (le `.gitignore` écarte déjà les sorties de build des sous-dossiers).
const SKIP_AT_ROOT: [&str; 5] = ["vendor", "dist", ".cache", "storage", "staticfiles"];
/// Fichiers plus gros que ça sont ignorés (bundles…) ; ils sont signalés dans le rapport.
const MAX_FILE_SIZE: u64 = 2 * 1024 * 1024;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Violation {
    pub file: String,
    pub line: usize,
    /// Nom de la règle.
    pub rule: String,
    /// Identifiant de la règle (chemin sous `rules/`).
    pub rule_id: String,
    pub message: String,
    pub severity: String,
    /// Empreinte stable (règle + texte de la ligne, espaces normalisés) : insensible aux décalages de lignes.
    pub fingerprint: String,
}

/// Fichier non analysé, et pourquoi (un angle mort à connaître, pas une erreur).
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct SkippedFile {
    pub file: String,
    pub reason: String,
}

#[derive(Debug, Clone)]
pub struct Options {
    /// Globs (relatifs à la racine analysée) à exclure.
    pub exclude: Vec<String>,
    /// Ignorer les fichiers écartés par les `.gitignore` du dossier analysé (défaut : oui).
    pub respect_gitignore: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            exclude: Vec::new(),
            respect_gitignore: true,
        }
    }
}

#[derive(Debug, Default)]
pub struct RunReport {
    pub violations: Vec<Violation>,
    /// Violations masquées par un commentaire `alpharust-ignore`.
    pub suppressed: Vec<Violation>,
    pub files_scanned: usize,
    /// Fichiers trop gros ou illisibles : jamais analysés.
    pub skipped: Vec<SkippedFile>,
}

// ---------------------------------------------------------------------------
// Sélecteur `apply`
// ---------------------------------------------------------------------------

/// Alias de langages → extensions.
const LANGUAGES: &[(&str, &[&str])] = &[
    ("powershell", &["ps1", "psm1", "psd1"]),
    ("php", &["php", "phtml"]),
    ("python", &["py"]),
    ("rust", &["rs"]),
    ("javascript", &["js", "mjs", "cjs", "jsx", "ts", "tsx"]),
    ("typescript", &["ts", "tsx"]),
    ("markdown", &["md", "markdown", "mdx"]),
    ("html", &["html", "htm"]),
    ("css", &["css", "scss", "sass", "less"]),
    ("sql", &["sql"]),
    ("json", &["json"]),
    ("yaml", &["yml", "yaml"]),
    ("shell", &["sh", "bash", "zsh"]),
];

fn language_extensions(name: &str) -> Option<&'static [&'static str]> {
    LANGUAGES.iter().find(|(n, _)| *n == name).map(|(_, e)| *e)
}

#[derive(Debug, Clone)]
enum Selector {
    All,
    Extension(String),
    /// Glob, et sa version préfixée `**/` (précalculée).
    Glob(String, String),
    /// Glob ancré à la racine analysée (préfixe `/` dans `apply`).
    Root(String),
    Language(&'static [&'static str]),
    Readme,
    DocsDir,
    /// Nom de fichier exact (ex. `package.json`).
    Basename(String),
    /// Mot-clé de contexte (ex. `stripe`, `mysql`) : le chemin ou le contenu le mentionne.
    Context(String),
}

fn parse_apply(apply: &str) -> Vec<Selector> {
    apply
        .split(',')
        .map(|p| p.trim().to_lowercase())
        .filter(|p| !p.is_empty())
        .map(|p| {
            if p == "*" {
                Selector::All
            } else if let Some(root) = p.strip_prefix('/') {
                Selector::Root(root.to_string())
            } else if let Some(ext) = p
                .strip_prefix("*.")
                .filter(|e| !e.contains(['*', '/', '?']))
            {
                Selector::Extension(ext.to_string())
            } else if p.contains(['*', '?', '/']) {
                let deep = format!("**/{p}");
                Selector::Glob(p, deep)
            } else if let Some(exts) = language_extensions(&p) {
                Selector::Language(exts)
            } else if p == "readme" {
                Selector::Readme
            } else if p == "docs" {
                Selector::DocsDir
            } else if p.contains('.') {
                Selector::Basename(p)
            } else {
                Selector::Context(p)
            }
        })
        .collect()
}

/// Distance d'édition (Levenshtein) entre deux mots courts.
fn edit_distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut cur = vec![i + 1];
        for (j, cb) in b.iter().enumerate() {
            let cost = usize::from(ca != *cb);
            cur.push((prev[j] + cost).min(prev[j + 1] + 1).min(cur[j] + 1));
        }
        prev = cur;
    }
    prev[b.len()]
}

/// Problèmes probables dans un sélecteur `apply` : un mot nu qui n'est pas un langage est un mot-clé de contexte
/// (`stripe`, `mysql`…), donc une faute de frappe sur un langage (`pyhton`) ne ferait jamais déclencher la règle.
pub fn apply_problems(apply: &str) -> Vec<String> {
    let known = LANGUAGES
        .iter()
        .map(|(n, _)| *n)
        .chain(["readme", "docs"])
        .filter(|k| k.len() >= 4);
    let known: Vec<&str> = known.collect();
    let mut out = Vec::new();
    for sel in parse_apply(apply) {
        let Selector::Context(word) = sel else {
            continue;
        };
        let close = known.iter().find(|k| {
            let d = edit_distance(&word, k);
            d == 1 || (d == 2 && k.len() >= 6)
        });
        if let Some(k) = close {
            out.push(format!(
                "`apply` : `{word}` est lu comme un mot-clé de contexte (la règle ne s'appliquerait qu'aux fichiers qui contiennent ce mot) ; faute de frappe pour `{k}` ?"
            ));
        }
    }
    out
}

/// Informations calculées une fois par fichier.
struct FileInfo<'a> {
    lower_rel: String,
    basename: String,
    ext: String,
    content: &'a str,
    lower_content: std::cell::OnceCell<String>,
    code: std::cell::OnceCell<Option<Vec<String>>>,
}

impl<'a> FileInfo<'a> {
    fn new(rel: &str, content: &'a str) -> Self {
        let lower_rel = rel.to_lowercase();
        let basename = lower_rel.rsplit('/').next().unwrap_or("").to_string();
        let ext = basename
            .rsplit_once('.')
            .map(|(_, e)| e.to_string())
            .unwrap_or_default();
        Self {
            lower_rel,
            basename,
            ext,
            content,
            lower_content: std::cell::OnceCell::new(),
            code: std::cell::OnceCell::new(),
        }
    }

    fn lower_content(&self) -> &str {
        self.lower_content
            .get_or_init(|| self.content.to_lowercase())
    }

    /// Lignes sans commentaires (`scope: code`), si la syntaxe du fichier est connue.
    fn code_lines(&self) -> Option<&[String]> {
        self.code
            .get_or_init(|| code_view::code_lines(&self.ext, self.content))
            .as_deref()
    }

    fn selected(&self, sel: &Selector) -> bool {
        match sel {
            Selector::All => true,
            Selector::Extension(e) => &self.ext == e,
            Selector::Glob(g, deep) => {
                glob_match(g, &self.lower_rel)
                    || (!g.contains('/') && glob_match(g, &self.basename))
                    || glob_match(deep, &self.lower_rel)
            }
            Selector::Root(g) => glob_match(g, &self.lower_rel),
            Selector::Language(exts) => exts.contains(&self.ext.as_str()),
            Selector::Readme => self.basename.starts_with("readme"),
            Selector::DocsDir => self.lower_rel.split('/').any(|c| c == "docs"),
            Selector::Basename(b) => &self.basename == b,
            Selector::Context(word) => {
                self.lower_rel.contains(word.as_str())
                    || self.lower_content().contains(word.as_str())
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Règles compilées (regex compilée une seule fois)
// ---------------------------------------------------------------------------

pub struct CompiledRule<'a> {
    pub rule: &'a Rule,
    selectors: Vec<Selector>,
    regex: Option<Regex>,
    checker: Option<Checker>,
    message: String,
}

/// Empreinte d'une violation : règle + texte de la ligne (espaces normalisés).
fn fingerprint(rule_id: &str, text: &str) -> String {
    let normalized = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut hasher = Sha256::new();
    hasher.update(rule_id.as_bytes());
    hasher.update([0u8]);
    hasher.update(normalized.as_bytes());
    hasher
        .finalize()
        .iter()
        .take(16)
        .map(|b| format!("{b:02x}"))
        .collect()
}

impl<'a> CompiledRule<'a> {
    /// Compile une règle ; `None` si elle n'est pas exécutable (informative ou invalide).
    pub fn new(rule: &'a Rule) -> Option<Self> {
        let regex = match &rule.pattern {
            Some(p) => match Regex::new(p) {
                Ok(r) => Some(r),
                Err(e) => {
                    eprintln!(
                        "warning: regex invalide dans la règle '{}': {}",
                        rule.name, e
                    );
                    return None;
                }
            },
            None => None,
        };
        let checker = rule.checker.as_deref().and_then(checkers::lookup);
        if regex.is_none() && checker.is_none() {
            return None;
        }
        Some(Self {
            rule,
            selectors: parse_apply(&rule.apply),
            regex,
            checker,
            message: rule.display_message(),
        })
    }

    fn applies_to(&self, info: &FileInfo) -> bool {
        self.selectors.iter().any(|s| info.selected(s))
    }

    fn violation(&self, file: &str, line: usize, message: &str, text: &str) -> Violation {
        Violation {
            file: file.to_string(),
            line,
            rule: self.rule.name.clone(),
            rule_id: self.rule.id.clone(),
            message: message.to_string(),
            severity: self.rule.severity.clone(),
            fingerprint: fingerprint(&self.rule.id, text),
        }
    }
}

/// `alpharust-ignore: règle1, règle2` sur la ligne ou la précédente. Sans liste, le commentaire ne masque que les
/// règles qui ne sont pas des erreurs : une règle `error` (secrets, injections…) exige d'être nommée.
fn suppressed(lines: &[&str], line: usize, rule: &Rule) -> bool {
    let check = |text: &str| -> bool {
        let Some(idx) = text.find("alpharust-ignore") else {
            return false;
        };
        let rest = &text[idx + "alpharust-ignore".len()..];
        let Some(list) = rest.strip_prefix(':') else {
            return rule.severity != "error";
        };
        let names: Vec<&str> = list
            .split([',', ' '])
            .map(|s| s.trim().trim_end_matches("*/").trim_end_matches("-->"))
            .filter(|s| !s.is_empty())
            .collect();
        if names.is_empty() {
            return rule.severity != "error";
        }
        names.iter().any(|n| *n == rule.name || *n == rule.id)
    };
    let here = lines.get(line.wrapping_sub(1)).is_some_and(|l| check(l));
    let prev = line >= 2 && lines.get(line - 2).is_some_and(|l| check(l));
    here || prev
}

/// Exécute les règles sur `target` (fichier ou dossier) avec les options par défaut.
pub fn run(rules: &[Rule], target: &Path) -> anyhow::Result<Vec<Violation>> {
    Ok(run_with(rules, target, &Options::default())?.violations)
}

#[derive(Default)]
struct FileOutcome {
    violations: Vec<Violation>,
    suppressed: Vec<Violation>,
    scanned: bool,
    skipped: Option<SkippedFile>,
}

/// Analyse un fichier : lecture, décodage, application de toutes les règles de fichier.
fn scan_file(path: &Path, rel: &str, file_rules: &[&CompiledRule]) -> FileOutcome {
    let mut out = FileOutcome::default();
    let display = display_path(path);
    let skip = |reason: String| FileOutcome {
        skipped: Some(SkippedFile {
            file: display_path(path),
            reason,
        }),
        ..FileOutcome::default()
    };
    match std::fs::metadata(path) {
        Ok(m) if m.len() > MAX_FILE_SIZE => {
            return skip(format!(
                "plus de {} Mo ({} Mo)",
                MAX_FILE_SIZE / (1024 * 1024),
                m.len() / (1024 * 1024)
            ));
        }
        Ok(_) => {}
        Err(e) => return skip(format!("illisible : {e}")),
    }
    let bytes = match std::fs::read(path) {
        Ok(b) => b,
        Err(e) => return skip(format!("illisible : {e}")),
    };
    let Some(content) = text::decode(&bytes) else {
        return out; // binaire : rien à analyser
    };
    out.scanned = true;
    let info = FileInfo::new(rel, &content);
    let lines: Vec<&str> = content.lines().collect();
    let mut seen: HashSet<(usize, String)> = HashSet::new();

    let mut emit = |cr: &CompiledRule, line: usize, message: &str, out: &mut FileOutcome| {
        if !seen.insert((line, cr.rule.name.clone())) {
            return;
        }
        let text = lines.get(line.wrapping_sub(1)).copied().unwrap_or("");
        let v = cr.violation(&display, line, message, text);
        if suppressed(&lines, line, cr.rule) {
            out.suppressed.push(v);
        } else {
            out.violations.push(v);
        }
    };

    for &cr in file_rules {
        if !cr.applies_to(&info) {
            continue;
        }
        if let Some(re) = &cr.regex {
            let code = if cr.rule.scope == Scope::Code {
                info.code_lines()
            } else {
                None
            };
            match code {
                Some(view) => {
                    for (i, line) in view.iter().enumerate() {
                        if re.is_match(line) {
                            emit(cr, i + 1, &cr.message, &mut out);
                        }
                    }
                }
                None => {
                    for (i, line) in lines.iter().enumerate() {
                        if re.is_match(line) {
                            emit(cr, i + 1, &cr.message, &mut out);
                        }
                    }
                }
            }
        } else if let Some(Checker::File(check)) = cr.checker {
            let ctx = FileCtx {
                path,
                content: &content,
                args: Args(&cr.rule.args),
            };
            for f in check(&ctx) {
                let message = format!("{} — {}", cr.message, f.message);
                emit(cr, f.line.max(1), &message, &mut out);
            }
        }
    }
    out
}

pub fn run_with(rules: &[Rule], target: &Path, opts: &Options) -> anyhow::Result<RunReport> {
    if !target.exists() {
        anyhow::bail!("chemin introuvable : {}", target.display());
    }
    let compiled: Vec<CompiledRule> = rules.iter().filter_map(CompiledRule::new).collect();
    let (file_rules, project_rules): (Vec<_>, Vec<_>) = compiled
        .iter()
        .partition(|c| !matches!(c.checker, Some(Checker::Project(_))));

    let mut report = RunReport::default();
    let is_dir = target.is_dir();

    let mut walker = ignore::WalkBuilder::new(target);
    walker
        .standard_filters(false)
        .hidden(false)
        .follow_links(false)
        .require_git(false)
        .git_ignore(opts.respect_gitignore)
        .sort_by_file_name(std::cmp::Ord::cmp)
        .filter_entry(|e| {
            if e.depth() == 0 || !e.file_type().is_some_and(|t| t.is_dir()) {
                return true;
            }
            let Some(name) = e.file_name().to_str() else {
                return true;
            };
            !(SKIP_ANYWHERE.contains(&name) || (e.depth() == 1 && SKIP_AT_ROOT.contains(&name)))
        });

    let mut files: Vec<(PathBuf, String)> = Vec::new();
    for entry in walker.build() {
        let entry = match entry {
            Ok(e) => e,
            Err(e) => {
                report.skipped.push(SkippedFile {
                    file: target.display().to_string(),
                    reason: format!("parcours interrompu : {e}"),
                });
                continue;
            }
        };
        if !entry.file_type().is_some_and(|t| t.is_file()) {
            continue;
        }
        let path = entry.path();
        let rel = if is_dir {
            path.strip_prefix(target).unwrap_or(path)
        } else {
            Path::new(path.file_name().unwrap_or_default())
        };
        let rel = rel
            .components()
            .map(|c| c.as_os_str().to_string_lossy().into_owned())
            .collect::<Vec<_>>()
            .join("/");
        files.push((path.to_path_buf(), rel));
    }
    // Les fichiers exclus restent visibles des checkers « projet » (présence de tests, README…).
    let rel_files: Vec<String> = files.iter().map(|(_, rel)| rel.clone()).collect();

    let outcomes: Vec<FileOutcome> = files
        .par_iter()
        .filter(|(_, rel)| {
            !opts
                .exclude
                .iter()
                .any(|g| glob_match(g.trim_start_matches("./"), rel))
        })
        .map(|(path, rel)| scan_file(path, rel, &file_rules))
        .collect();
    for o in outcomes {
        report.files_scanned += usize::from(o.scanned);
        report.violations.extend(o.violations);
        report.suppressed.extend(o.suppressed);
        report.skipped.extend(o.skipped);
    }

    if is_dir && !project_rules.is_empty() {
        let display = display_path(target);
        for cr in &project_rules {
            if let Some(Checker::Project(check)) = cr.checker {
                let ctx = ProjectCtx {
                    root: target,
                    files: &rel_files,
                    args: Args(&cr.rule.args),
                };
                for f in check(&ctx) {
                    let message = format!("{} — {}", cr.message, f.message);
                    report.violations.push(cr.violation(
                        &display,
                        f.line.max(1),
                        &message,
                        &message,
                    ));
                }
            }
        }
    }

    let order =
        |a: &Violation, b: &Violation| (&a.file, a.line, &a.rule).cmp(&(&b.file, b.line, &b.rule));
    report.violations.sort_by(order);
    report.suppressed.sort_by(order);
    Ok(report)
}

/// Chemin affiché dans les rapports : séparateur `/` sur tous les systèmes (SARIF, JSON et texte identiques
/// sous Windows ; sous Unix, `\\` est un caractère de nom de fichier valide et reste tel quel).
fn display_path(path: &Path) -> String {
    let s = path.display().to_string();
    if cfg!(windows) {
        s.replace('\\', "/")
    } else {
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn rule(front: &str) -> Rule {
        let md = format!("---\n{front}\n---\n\n# Message de test\n");
        let mut r = Rule::from_markdown(Path::new("t.md"), &md).unwrap();
        r.id = format!("core/{}", r.name);
        r
    }

    fn lint_str(rules: &[Rule], file: &str, content: &str) -> Vec<Violation> {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, content).unwrap();
        run(rules, dir.path()).unwrap()
    }

    #[test]
    fn apply_selectors() {
        let r = rule("name: t\napply: \"powershell\"\nseverity: error\npattern: \"bad\"");
        assert_eq!(lint_str(std::slice::from_ref(&r), "a.ps1", "bad").len(), 1);
        assert!(lint_str(&[r], "a.py", "bad").is_empty());

        let r = rule("name: t\napply: \"stripe\"\nseverity: error\npattern: \"bad\"");
        assert_eq!(
            lint_str(std::slice::from_ref(&r), "pay.js", "import stripe\nbad").len(),
            1
        );
        assert!(
            lint_str(&[r], "pay.js", "bad").is_empty(),
            "contexte absent"
        );

        let r = rule("name: t\napply: \"package.json,*.toml\"\nseverity: error\npattern: \"x\"");
        assert_eq!(
            lint_str(std::slice::from_ref(&r), "sub/package.json", "x").len(),
            1
        );
        assert_eq!(lint_str(std::slice::from_ref(&r), "a.toml", "x").len(), 1);
        assert!(lint_str(&[r], "a.json", "x").is_empty());

        let r = rule("name: t\napply: \"readme\"\nseverity: error\npattern: \"x\"");
        assert_eq!(
            lint_str(std::slice::from_ref(&r), "README.md", "x").len(),
            1
        );
        assert!(lint_str(&[r], "notes.md", "x").is_empty());

        let r = rule("name: t\napply: \"/readme*\"\nseverity: error\npattern: \"x\"");
        assert_eq!(
            lint_str(std::slice::from_ref(&r), "README.md", "x").len(),
            1
        );
        assert!(
            lint_str(&[r], "sub/README.md", "x").is_empty(),
            "ancré à la racine"
        );
    }

    #[test]
    fn apply_typos_are_reported() {
        assert_eq!(apply_problems("pyhton").len(), 1);
        assert_eq!(apply_problems("javscript, php").len(), 1);
        for ok in [
            "python",
            "stripe",
            "mysql",
            "psql",
            "*.rs",
            "package.json",
            "docs",
        ] {
            assert!(apply_problems(ok).is_empty(), "{ok}");
        }
    }

    #[test]
    fn regex_message_comes_from_title_and_line_is_right() {
        let r = rule("name: t\napply: \"*\"\nseverity: warning\npattern: \"foo\"");
        let v = lint_str(&[r], "a.txt", "ok\nfoo bar\n");
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].line, 2);
        assert_eq!(v[0].message, "Message de test");
        assert_eq!(v[0].rule_id, "core/t");
    }

    #[test]
    fn fingerprint_ignores_line_shifts_and_spacing() {
        let r = rule("name: t\napply: \"*\"\nseverity: warning\npattern: \"foo\"");
        let a = lint_str(std::slice::from_ref(&r), "a.txt", "foo   bar\n");
        let b = lint_str(&[r], "b.txt", "x\ny\n  foo bar\n");
        assert_eq!(a[0].fingerprint, b[0].fingerprint);
        assert_eq!(a[0].fingerprint.len(), 32);
    }

    #[test]
    fn inline_suppression_needs_a_name_for_error_rules() {
        let err = rule("name: t\napply: \"*\"\nseverity: error\npattern: \"foo\"");
        let warn = rule("name: t\napply: \"*\"\nseverity: warning\npattern: \"foo\"");
        // sans nom : une règle `error` n'est pas masquée, une règle `warning` l'est
        assert_eq!(
            lint_str(
                std::slice::from_ref(&err),
                "a.txt",
                "foo // alpharust-ignore"
            )
            .len(),
            1
        );
        assert!(lint_str(&[warn], "a.txt", "foo // alpharust-ignore").is_empty());
        // avec le nom de la règle : masquée, sur la ligne ou la précédente
        let rules = [err];
        assert!(lint_str(&rules, "a.txt", "foo // alpharust-ignore: t").is_empty());
        assert!(lint_str(&rules, "a.txt", "# alpharust-ignore: t\nfoo").is_empty());
        assert_eq!(
            lint_str(&rules, "a.txt", "foo // alpharust-ignore: autre-regle").len(),
            1
        );
        assert_eq!(lint_str(&rules, "a.txt", "foo\n\nfoo").len(), 2);
    }

    #[test]
    fn suppressed_violations_are_reported() {
        let r = rule("name: t\napply: \"*\"\nseverity: error\npattern: \"foo\"");
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("a.txt"), "foo // alpharust-ignore: t\n").unwrap();
        let rep = run_with(&[r], dir.path(), &Options::default()).unwrap();
        assert!(rep.violations.is_empty());
        assert_eq!(rep.suppressed.len(), 1);
    }

    #[test]
    fn exclude_and_skip_dirs() {
        let r = rule("name: t\napply: \"*\"\nseverity: error\npattern: \"foo\"");
        let dir = tempfile::tempdir().unwrap();
        for p in [
            "a.txt",
            "lib/b.txt",
            "node_modules/c.txt",
            "target/d.txt",
            "vendor/e.txt",
            "dist/f.txt",
            ".astro/g.txt",
            "storage/h.txt",
        ] {
            let path = dir.path().join(p);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, "foo").unwrap();
        }
        let all = run_with(std::slice::from_ref(&r), dir.path(), &Options::default()).unwrap();
        assert_eq!(
            all.violations.len(),
            2,
            "node_modules, target, vendor, dist, storage et .astro sont ignorés"
        );
        let opts = Options {
            exclude: vec!["lib/**".into()],
            ..Options::default()
        };
        let some = run_with(&[r], dir.path(), &opts).unwrap();
        assert_eq!(some.violations.len(), 1);
    }

    #[test]
    fn ambiguous_dirs_are_skipped_only_at_the_root() {
        let r = rule("name: t\napply: \"*\"\nseverity: error\npattern: \"foo\"");
        let dir = tempfile::tempdir().unwrap();
        for p in ["storage/a.txt", "src/storage/b.txt", "src/dist/c.txt"] {
            let path = dir.path().join(p);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, "foo").unwrap();
        }
        let v = run(&[r], dir.path()).unwrap();
        let files: Vec<&str> = v
            .iter()
            .map(|v| v.file.rsplit('/').next().unwrap())
            .collect();
        assert_eq!(files, ["c.txt", "b.txt"], "{files:?}");
    }

    #[test]
    fn gitignore_is_respected_unless_disabled() {
        let r = rule("name: t\napply: \"*\"\nseverity: error\npattern: \"foo\"");
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join(".gitignore"), "ignored.txt\n").unwrap();
        fs::write(dir.path().join("ignored.txt"), "foo").unwrap();
        fs::write(dir.path().join("kept.txt"), "foo").unwrap();
        let default = run_with(std::slice::from_ref(&r), dir.path(), &Options::default()).unwrap();
        assert_eq!(default.violations.len(), 1);
        let all = Options {
            respect_gitignore: false,
            ..Options::default()
        };
        assert_eq!(
            run_with(&[r], dir.path(), &all).unwrap().violations.len(),
            2
        );
    }

    #[test]
    fn checker_rules_run_and_project_rules_run_once() {
        let img = rule("name: alt\napply: \"*.html\"\nseverity: warning\nchecker: html-img-alt");
        let v = lint_str(&[img], "p.html", "<img src=a>");
        assert_eq!(v.len(), 1);
        assert!(v[0].message.contains("Message de test —"));

        let readme = rule(
            "name: readme\napply: \"*\"\nseverity: warning\nchecker: require-glob\nargs:\n  any: [\"README*\"]\n  when_any: [\"Cargo.toml\"]",
        );
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("Cargo.toml"), "[package]").unwrap();
        assert_eq!(
            run(std::slice::from_ref(&readme), dir.path())
                .unwrap()
                .len(),
            1
        );
        fs::write(dir.path().join("README.md"), "# x").unwrap();
        assert!(run(&[readme], dir.path()).unwrap().is_empty());
    }

    #[test]
    fn missing_path_is_an_error() {
        assert!(run(&[], Path::new("/definitely/not/here")).is_err());
    }

    #[test]
    fn binary_files_are_skipped_silently() {
        let r = rule("name: t\napply: \"*\"\nseverity: error\npattern: \"foo\"");
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("a.bin"), [0x00, 0xff, b'f', b'o', b'o']).unwrap();
        let rep = run_with(&[r], dir.path(), &Options::default()).unwrap();
        assert!(rep.violations.is_empty() && rep.skipped.is_empty());
        assert_eq!(rep.files_scanned, 0);
    }

    #[test]
    fn utf16_and_latin1_files_are_scanned() {
        let r = rule("name: t\napply: \"*\"\nseverity: error\npattern: \"secret\"");
        let dir = tempfile::tempdir().unwrap();
        let utf16: Vec<u8> = [0xFF, 0xFE]
            .into_iter()
            .chain(
                "password = secret\r\n"
                    .encode_utf16()
                    .flat_map(u16::to_le_bytes),
            )
            .collect();
        fs::write(dir.path().join("a.ps1"), utf16).unwrap();
        fs::write(dir.path().join("b.txt"), b"caf\xE9 secret").unwrap();
        let rep = run_with(&[r], dir.path(), &Options::default()).unwrap();
        assert_eq!(rep.violations.len(), 2, "{:?}", rep.violations);
        assert_eq!(rep.files_scanned, 2);
    }

    #[test]
    fn oversized_files_are_reported_not_hidden() {
        let r = rule("name: t\napply: \"*\"\nseverity: error\npattern: \"foo\"");
        let dir = tempfile::tempdir().unwrap();
        fs::write(
            dir.path().join("big.js"),
            vec![b'a'; MAX_FILE_SIZE as usize + 1],
        )
        .unwrap();
        let rep = run_with(&[r], dir.path(), &Options::default()).unwrap();
        assert_eq!(rep.skipped.len(), 1);
        assert!(rep.skipped[0].file.ends_with("big.js"));
        assert!(rep.skipped[0].reason.contains("plus de 2 Mo"));
    }

    #[test]
    fn code_scope_ignores_comments_but_not_strings() {
        let r = rule(
            "name: t\napply: \"*\"\nseverity: error\nscope: code\npattern: \"example\\\\.com\"",
        );
        let v = lint_str(
            std::slice::from_ref(&r),
            "a.js",
            "// example.com\nconst u = \"example.com\";\n/* example.com */\n",
        );
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].line, 2);
        // extension sans syntaxe connue : tout le texte est regardé
        assert_eq!(lint_str(&[r], "a.txt", "// example.com").len(), 1);
    }

    #[test]
    fn single_file_target() {
        let r = rule("name: t\napply: \"*.rs\"\nseverity: error\npattern: \"foo\"");
        let dir = tempfile::tempdir().unwrap();
        let f = dir.path().join("x.rs");
        fs::write(&f, "foo").unwrap();
        assert_eq!(run(&[r], &f).unwrap().len(), 1);
    }
}
