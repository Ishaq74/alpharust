//! Versions d'un outil installées à côté de celle du PATH (nvm, nvm-windows, fnm, Volta, asdf, Laragon, Herd, pyenv…).
//!
//! Le premier `node` du PATH n'est pas forcément celui dont on a besoin : un développeur a souvent Node 22.22 dans le PATH
//! (installeur système) et 22.23 dans nvm. Quand la version du PATH est trop ancienne, on cherche une version suffisante
//! parmi celles que les gestionnaires de versions ont déjà installées, et on la place **devant le PATH de tous les
//! sous-processus** de la génération (le PATH du terminal n'est jamais modifié).
//!
//! On choisit la plus **basse** version suffisante : c'est celle que l'outil a le plus de chances d'avoir été testé avec
//! (Node 22.23.4 plutôt que Node 25).

use super::tools::{self, ToolSpec, Version};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// Dossiers (avec leur origine) placés devant le PATH des sous-processus.
static EXTRA: Mutex<Vec<(PathBuf, String)>> = Mutex::new(Vec::new());

fn extra() -> std::sync::MutexGuard<'static, Vec<(PathBuf, String)>> {
    EXTRA
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Fait passer `dir` devant le PATH pour la suite du processus (recherche d'exécutables et sous-processus).
pub fn activate(dir: &Path, source: &str) {
    let mut list = extra();
    if !list.iter().any(|(d, _)| d == dir) {
        list.insert(0, (dir.to_path_buf(), source.to_string()));
    }
}

/// Dossiers activés, le plus prioritaire d'abord.
pub fn extra_dirs() -> Vec<PathBuf> {
    extra().iter().map(|(d, _)| d.clone()).collect()
}

/// Origine (« nvm », « Laragon »…) du dossier de `exe` s'il a été activé par ce module.
pub fn source_of(exe: &Path) -> Option<String> {
    let dir = exe.parent()?;
    extra()
        .iter()
        .find(|(d, _)| d == dir)
        .map(|(_, s)| s.clone())
}

/// Valeur de `PATH` à donner aux sous-processus : dossiers activés, puis le PATH courant. `None` : rien à changer.
pub fn path_env() -> Option<OsString> {
    let dirs = extra_dirs();
    if dirs.is_empty() {
        return None;
    }
    let mut all = dirs;
    if let Some(current) = std::env::var_os("PATH") {
        all.extend(std::env::split_paths(&current));
    }
    std::env::join_paths(all).ok()
}

/// Un dossier qui contient des versions : chaque sous-dossier dont le nom commence par `prefix` est une version ;
/// l'exécutable est cherché dans `<version>/<sub>` pour chaque `sub`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Root {
    pub source: &'static str,
    pub base: PathBuf,
    pub prefix: &'static str,
    pub sub: &'static [&'static str],
}

fn root(
    source: &'static str,
    base: PathBuf,
    prefix: &'static str,
    sub: &'static [&'static str],
) -> Root {
    Root {
        source,
        base,
        prefix,
        sub,
    }
}

/// Accès à l'environnement, remplaçable dans les tests.
pub type Env<'a> = &'a dyn Fn(&str) -> Option<OsString>;

fn var(env: Env, key: &str) -> Option<PathBuf> {
    env(key).filter(|v| !v.is_empty()).map(PathBuf::from)
}

fn home(env: Env) -> Option<PathBuf> {
    var(env, "USERPROFILE").or_else(|| var(env, "HOME"))
}

/// Dossiers de versions connus pour l'outil `id` (`node`, `php`, `python`).
pub fn roots(id: &str, env: Env) -> Vec<Root> {
    let home = home(env);
    let h = |rel: &str| home.as_ref().map(|p| p.join(rel));
    let local = var(env, "LOCALAPPDATA");
    let mut out: Vec<Root> = Vec::new();
    let mut add = |r: Option<Root>| out.extend(r);
    match id {
        "node" => {
            // nvm-windows (et Laravel Herd, qui l'embarque)
            add(var(env, "NVM_HOME").map(|b| root("nvm", b, "v", &[""])));
            add(var(env, "APPDATA").map(|b| root("nvm", b.join("nvm"), "v", &[""])));
            add(h(".config/herd/bin/nvm").map(|b| root("nvm (Herd)", b, "v", &[""])));
            // nvm (Unix)
            let nvm = var(env, "NVM_DIR").or_else(|| h(".nvm"));
            add(nvm.map(|b| root("nvm", b.join("versions").join("node"), "v", &["bin"])));
            // fnm
            let fnm = var(env, "FNM_DIR")
                .or_else(|| local.as_ref().map(|l| l.join("fnm")))
                .or_else(|| h(".local/share/fnm"))
                .or_else(|| h("Library/Application Support/fnm"));
            add(fnm.map(|b| {
                root(
                    "fnm",
                    b.join("node-versions"),
                    "v",
                    &["installation", "installation/bin"],
                )
            }));
            // Volta
            let volta = var(env, "VOLTA_HOME")
                .or_else(|| local.as_ref().map(|l| l.join("Volta")))
                .or_else(|| h(".volta"));
            add(volta.map(|b| {
                root(
                    "Volta",
                    b.join("tools").join("image").join("node"),
                    "",
                    &["", "bin"],
                )
            }));
            // asdf
            add(h(".asdf/installs/nodejs").map(|b| root("asdf", b, "", &["bin"])));
        }
        "php" => {
            // Laragon : `C:\laragon\bin\php\php-8.3.12-…` (le dossier peut porter un autre nom : `laragon2`…)
            if cfg!(windows) {
                for drive in ["C:\\", "D:\\", "E:\\"] {
                    let Ok(rd) = std::fs::read_dir(drive) else {
                        continue;
                    };
                    for e in rd.flatten() {
                        if e.file_name()
                            .to_string_lossy()
                            .to_lowercase()
                            .starts_with("laragon")
                        {
                            add(Some(root(
                                "Laragon",
                                e.path().join("bin").join("php"),
                                "php",
                                &[""],
                            )));
                        }
                    }
                }
                add(Some(root(
                    "XAMPP",
                    PathBuf::from("C:\\xampp"),
                    "php",
                    &[""],
                )));
            }
            add(h(".config/herd/bin").map(|b| root("Herd", b, "php", &["", "bin"])));
            add(h("scoop/apps").map(|b| root("Scoop", b, "php", &["current"])));
            for base in ["/opt/homebrew/opt", "/usr/local/opt"] {
                add(Some(root(
                    "Homebrew",
                    PathBuf::from(base),
                    "php@",
                    &["bin"],
                )));
            }
        }
        "python" => {
            add(var(env, "PYENV_ROOT")
                .or_else(|| h(".pyenv"))
                .map(|b| root("pyenv", b.join("versions"), "", &["bin"])));
            add(h(".pyenv/pyenv-win/versions").map(|b| root("pyenv-win", b, "", &[""])));
            add(local
                .as_ref()
                .map(|l| root("Python", l.join("Programs").join("Python"), "Python", &[""])));
            add(h(".local/share/uv/python").map(|b| root("uv", b, "cpython-", &["bin", ""])));
            add(var(env, "APPDATA")
                .map(|b| root("uv", b.join("uv").join("python"), "cpython-", &["", "bin"])));
            for base in ["/opt/homebrew/opt", "/usr/local/opt"] {
                add(Some(root(
                    "Homebrew",
                    PathBuf::from(base),
                    "python@",
                    &["bin"],
                )));
            }
        }
        _ => {}
    }
    out
}

/// Une version installée et trouvée sur le disque.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    pub exe: PathBuf,
    pub version: Version,
    pub source: &'static str,
}

/// Parcourt `roots` et renvoie la plus basse version `>= min`. Les dossiers dont le nom est déjà une version trop basse
/// (`v22.22.1`) ne sont pas exécutés.
pub fn find(
    roots: &[Root],
    programs: &[&str],
    version_args: &[&str],
    min: Version,
) -> Option<Candidate> {
    let mut best: Option<Candidate> = None;
    for r in roots {
        let Ok(rd) = std::fs::read_dir(&r.base) else {
            continue;
        };
        for entry in rd.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if !name.starts_with(r.prefix) || !entry.path().is_dir() {
                continue;
            }
            if let Some(v) = Version::parse(&name[r.prefix.len()..]) {
                if v < min {
                    continue;
                }
            }
            for sub in r.sub {
                let dir = if sub.is_empty() {
                    entry.path()
                } else {
                    entry.path().join(sub)
                };
                let Some(exe) = programs.iter().find_map(|p| tools::find_in_dir(&dir, p)) else {
                    continue;
                };
                let Some(version) = tools::capture(&exe, version_args)
                    .as_deref()
                    .and_then(Version::parse)
                else {
                    continue;
                };
                if version >= min && best.as_ref().is_none_or(|b| version < b.version) {
                    best = Some(Candidate {
                        exe,
                        version,
                        source: r.source,
                    });
                }
                break;
            }
        }
    }
    best
}

/// Cherche, parmi les versions installées par les gestionnaires, une version qui satisfait `spec.min`.
/// `ALPHARUST_NO_TOOLCHAIN_SCAN=1` coupe cette recherche : seul le PATH compte.
pub fn resolve(spec: &ToolSpec) -> Option<Candidate> {
    if std::env::var_os("ALPHARUST_NO_TOOLCHAIN_SCAN").is_some_and(|v| !v.is_empty() && v != "0") {
        return None;
    }
    let min = spec.min.and_then(Version::parse)?;
    let env = |k: &str| std::env::var_os(k);
    let roots = roots(spec.id, &env);
    if roots.is_empty() {
        return None;
    }
    find(&roots, spec.programs, spec.version_args, min)
}

/// Outils requis et défaillants que [`install`] sait installer (aujourd'hui : Node.js).
pub fn installable(tools: &[tools::ToolStatus]) -> Vec<&'static ToolSpec> {
    tools
        .iter()
        .filter(|t| t.required && !t.ok && t.id == "node")
        .map(|_| &tools::NODE)
        .collect()
}

/// Commande qui installe une version de Node avec le gestionnaire présent sur la machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallPlan {
    pub manager: &'static str,
    pub program: PathBuf,
    pub args: Vec<String>,
}

/// Choisit le gestionnaire (nvm / nvm-windows / Herd, fnm, Volta, ou `nvm.sh` sous Unix) et la commande d'installation.
/// `which` cherche un exécutable ; `nvm_sh` est le chemin de `nvm.sh` s'il existe (nvm Unix est une fonction du shell).
pub fn node_install_plan(
    version: &str,
    which: &dyn Fn(&str) -> Option<PathBuf>,
    nvm_sh: Option<PathBuf>,
) -> Option<InstallPlan> {
    // jamais autre chose que des chiffres et des points dans une commande lancée
    if version.is_empty() || !version.chars().all(|c| c.is_ascii_digit() || c == '.') {
        return None;
    }
    if let Some(p) = which("nvm") {
        return Some(InstallPlan {
            manager: "nvm",
            program: p,
            args: vec!["install".into(), version.into()],
        });
    }
    if let Some(p) = which("fnm") {
        return Some(InstallPlan {
            manager: "fnm",
            program: p,
            args: vec!["install".into(), version.into()],
        });
    }
    if let Some(p) = which("volta") {
        return Some(InstallPlan {
            manager: "Volta",
            program: p,
            args: vec!["install".into(), format!("node@{version}")],
        });
    }
    let sh = which("sh")?;
    let nvm_sh = nvm_sh?;
    Some(InstallPlan {
        manager: "nvm",
        program: sh,
        args: vec![
            "-c".into(),
            ". \"$1\" && nvm install \"$2\"".into(),
            "sh".into(),
            nvm_sh.display().to_string(),
            version.into(),
        ],
    })
}

/// Installe l'outil `spec` (Node.js seulement) avec le gestionnaire de versions présent ; renvoie un message de succès.
/// Sans gestionnaire, ou pour un autre outil, l'erreur dit quoi faire à la main.
pub fn install(
    spec: &ToolSpec,
    cancel: &std::sync::atomic::AtomicBool,
    on_line: &mut dyn FnMut(&str),
) -> anyhow::Result<String> {
    if spec.id != "node" {
        anyhow::bail!(
            "pas d'installation automatique de {} : {}",
            spec.label,
            spec.hint
        );
    }
    let version = spec
        .min
        .ok_or_else(|| anyhow::anyhow!("version à installer inconnue"))?;
    let home = home(&|k| std::env::var_os(k));
    let nvm_sh = std::env::var_os("NVM_DIR")
        .map(PathBuf::from)
        .or_else(|| home.map(|h| h.join(".nvm")))
        .map(|d| d.join("nvm.sh"))
        .filter(|p| p.is_file());
    let plan = node_install_plan(version, &|p| tools::which(p), nvm_sh).ok_or_else(|| {
        anyhow::anyhow!(
            "aucun gestionnaire de versions de Node (nvm, fnm, Volta) trouvé : {}",
            spec.hint
        )
    })?;
    on_line(&format!(
        "$ {} {}",
        plan.program.display(),
        plan.args.join(" ")
    ));
    let outcome = super::exec::run(
        &plan.program.to_string_lossy(),
        &plan.args,
        &std::env::temp_dir(),
        cancel,
        std::time::Duration::from_secs(15 * 60),
        on_line,
    )?;
    if !outcome.success {
        anyhow::bail!(
            "`{} install` a échoué (code {:?})\n{}",
            plan.manager,
            outcome.code,
            outcome.tail.join("\n")
        );
    }
    Ok(format!("Node.js {version} installé avec {}", plan.manager))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    /// Faux gestionnaire : `<base>/<nom>/node(.cmd|.bat)` qui répond `v<version>` à `--version`.
    fn fake_version(base: &Path, dir: &str, version: &str) {
        let d = base.join(dir);
        fs::create_dir_all(&d).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let p = d.join("node");
            fs::write(&p, format!("#!/bin/sh\necho v{version}\n")).unwrap();
            fs::set_permissions(&p, fs::Permissions::from_mode(0o755)).unwrap();
        }
        #[cfg(windows)]
        fs::write(
            d.join("node.cmd"),
            format!("@echo off\r\necho v{version}\r\n"),
        )
        .unwrap();
    }

    fn node_root(base: &Path) -> Root {
        root("nvm", base.to_path_buf(), "v", &[""])
    }

    #[test]
    fn node_install_plan_picks_the_available_manager_and_rejects_odd_versions() {
        let only = |name: &'static str| {
            move |p: &str| (p == name).then(|| PathBuf::from(format!("/bin/{name}")))
        };
        let p = node_install_plan("22.23.4", &only("nvm"), None).unwrap();
        assert_eq!(
            (p.manager, p.args.join(" ")),
            ("nvm", "install 22.23.4".into())
        );
        let p = node_install_plan("22.23.4", &only("fnm"), None).unwrap();
        assert_eq!(p.manager, "fnm");
        let p = node_install_plan("22.23.4", &only("volta"), None).unwrap();
        assert_eq!(p.args, ["install", "node@22.23.4"]);
        // nvm Unix : fonction du shell, chargée depuis nvm.sh
        let sh_only = |p: &str| (p == "sh").then(|| PathBuf::from("/bin/sh"));
        let p =
            node_install_plan("22.23.4", &sh_only, Some(PathBuf::from("/h/.nvm/nvm.sh"))).unwrap();
        assert_eq!(p.program, Path::new("/bin/sh"));
        assert!(p.args[1].contains("nvm install \"$2\""));
        assert_eq!(p.args.last().map(String::as_str), Some("22.23.4"));
        // rien à utiliser, ou version suspecte : pas de commande
        assert!(node_install_plan("22.23.4", &|_| None, None).is_none());
        assert!(node_install_plan("22; rm -rf /", &only("nvm"), None).is_none());
        assert!(node_install_plan("", &only("nvm"), None).is_none());
    }

    #[test]
    fn only_a_failing_required_node_is_installable() {
        let mk = |id: &str, required: bool, ok: bool| tools::ToolStatus {
            id: id.into(),
            label: id.into(),
            required,
            found: true,
            path: None,
            version: None,
            via: None,
            min: None,
            ok,
            hint: String::new(),
        };
        assert_eq!(installable(&[mk("node", true, false)]).len(), 1);
        assert!(installable(&[
            mk("node", true, true),
            mk("php", true, false),
            mk("node", false, false)
        ])
        .is_empty());
    }

    #[test]
    fn other_tools_have_no_auto_install_and_explain_why() {
        let cancel = std::sync::atomic::AtomicBool::new(false);
        let err = install(&tools::PHP, &cancel, &mut |_| {})
            .unwrap_err()
            .to_string();
        assert!(
            err.contains("pas d'installation automatique") && err.contains("PHP"),
            "{err}"
        );
    }

    #[test]
    fn picks_the_lowest_sufficient_version_and_skips_old_ones_without_running_them() {
        let d = tempfile::tempdir().unwrap();
        fake_version(d.path(), "v22.22.1", "22.22.1");
        fake_version(d.path(), "v22.23.4", "22.23.4");
        fake_version(d.path(), "v25.5.0", "25.5.0");
        let found = find(
            &[node_root(d.path())],
            &["node"],
            &["--version"],
            Version(22, 23, 4),
        )
        .expect("une version suffisante");
        assert_eq!(found.version, Version(22, 23, 4));
        assert_eq!(found.source, "nvm");
        assert!(found.exe.starts_with(d.path().join("v22.23.4")));
    }

    #[test]
    fn nothing_sufficient_gives_none() {
        let d = tempfile::tempdir().unwrap();
        fake_version(d.path(), "v22.22.1", "22.22.1");
        assert!(find(
            &[node_root(d.path())],
            &["node"],
            &["--version"],
            Version(22, 23, 4)
        )
        .is_none());
        assert!(find(
            &[node_root(&d.path().join("absent"))],
            &["node"],
            &["--version"],
            Version(1, 0, 0)
        )
        .is_none());
    }

    #[test]
    fn dir_names_that_are_not_versions_are_still_probed() {
        let d = tempfile::tempdir().unwrap();
        fake_version(d.path(), "current", "22.30.0");
        let r = root("Volta", d.path().to_path_buf(), "", &[""]);
        let found = find(&[r], &["node"], &["--version"], Version(22, 23, 4)).unwrap();
        assert_eq!(found.version, Version(22, 30, 0));
    }

    #[test]
    fn known_roots_follow_the_environment() {
        let env = |k: &str| match k {
            "NVM_HOME" => Some(OsString::from("/x/nvm")),
            "FNM_DIR" => Some(OsString::from("/x/fnm")),
            "HOME" => Some(OsString::from("/home/u")),
            _ => None,
        };
        let r = roots("node", &env);
        assert!(r
            .iter()
            .any(|r| r.source == "nvm" && r.base == Path::new("/x/nvm")));
        assert!(r
            .iter()
            .any(|r| r.source == "fnm" && r.base == Path::new("/x/fnm/node-versions")));
        assert!(r
            .iter()
            .any(|r| r.source == "nvm" && r.base.ends_with("versions/node")));
        assert!(roots("ruby", &env).is_empty());
    }

    #[test]
    fn activated_dirs_come_first_in_the_child_path() {
        let d = tempfile::tempdir().unwrap();
        activate(d.path(), "nvm");
        activate(d.path(), "nvm"); // idempotent
        assert_eq!(extra_dirs().iter().filter(|p| *p == d.path()).count(), 1);
        let path = path_env().expect("PATH modifié");
        let first = std::env::split_paths(&path).next().unwrap();
        assert!(extra_dirs().contains(&first));
        assert_eq!(source_of(&d.path().join("node")).as_deref(), Some("nvm"));
    }
}
