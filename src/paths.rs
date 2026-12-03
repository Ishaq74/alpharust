//! Résolution du répertoire racine AlphaRust (celui qui contient `rules/`).
//!
//! Ordre de recherche :
//! 1. variable d'environnement `ALPHARUST_HOME` ;
//! 2. le répertoire courant, puis ses parents ;
//! 3. les parents de l'exécutable (ex. `target/release/alpharust` → racine du dépôt) ;
//! 4. à défaut, le répertoire courant.
//!
//! Un binaire installé seul (release GitHub, `cargo install`) n'a pas de `rules/` à côté de lui : les règles et
//! profils embarqués à la compilation sont alors extraits une fois dans un dossier temporaire versionné.

use std::path::{Path, PathBuf};

/// Un dossier est la racine AlphaRust s'il contient `rules/` **et** `profiles/` : un simple dossier `rules/`
/// (courant dans d'autres projets) ne suffit pas à y installer `sites/` ni à y charger des règles.
fn has_rules(dir: &Path) -> bool {
    dir.join("rules").is_dir() && dir.join("profiles").is_dir()
}

/// Racine du dépôt AlphaRust (là où vivent `rules/`, `profiles/` et `sites/`).
pub fn root() -> PathBuf {
    if let Some(home) = std::env::var_os("ALPHARUST_HOME") {
        return PathBuf::from(home);
    }
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    for dir in cwd.ancestors() {
        if has_rules(dir) {
            return dir.to_path_buf();
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        for dir in exe.ancestors().skip(1).take(5) {
            if has_rules(dir) {
                return dir.to_path_buf();
            }
        }
    }
    cwd
}

static EMBEDDED_RULES: include_dir::Dir<'_> =
    include_dir::include_dir!("$CARGO_MANIFEST_DIR/rules");
static EMBEDDED_PROFILES: include_dir::Dir<'_> =
    include_dir::include_dir!("$CARGO_MANIFEST_DIR/profiles");

/// Dossier de cache de l'utilisateur (`%LOCALAPPDATA%`, `$XDG_CACHE_HOME`, `~/.cache`, `~/Library/Caches`).
fn user_cache_dir() -> Option<PathBuf> {
    let var = |k: &str| {
        std::env::var_os(k)
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
    };
    if cfg!(windows) {
        return var("LOCALAPPDATA");
    }
    if let Some(xdg) = var("XDG_CACHE_HOME") {
        return Some(xdg);
    }
    let home = var("HOME")?;
    Some(if cfg!(target_os = "macos") {
        home.join("Library").join("Caches")
    } else {
        home.join(".cache")
    })
}

/// Copie embarquée de `rules/` et `profiles/`, extraite au premier besoin dans le cache de l'utilisateur
/// (`<cache>/alpharust/rules-<version>`), jamais dans un dossier temporaire partagé et prévisible.
/// Sans dossier de cache utilisateur, repli sur le dossier temporaire, au nom de l'utilisateur.
fn embedded_home() -> PathBuf {
    let version = env!("CARGO_PKG_VERSION");
    let (base, name) = match user_cache_dir() {
        Some(dir) => (dir.join("alpharust"), format!("rules-{version}")),
        None => {
            let user = std::env::var("USER")
                .or_else(|_| std::env::var("USERNAME"))
                .unwrap_or_default();
            let user: String = user.chars().filter(char::is_ascii_alphanumeric).collect();
            (std::env::temp_dir(), format!("alpharust-{user}-{version}"))
        }
    };
    let home = base.join(&name);
    let marker = home.join(".complete");
    if !marker.is_file() {
        let staging = base.join(format!(".staging-{name}-{}", std::process::id()));
        let ok = std::fs::create_dir_all(staging.join("rules")).is_ok()
            && std::fs::create_dir_all(staging.join("profiles")).is_ok()
            && EMBEDDED_RULES.extract(staging.join("rules")).is_ok()
            && EMBEDDED_PROFILES.extract(staging.join("profiles")).is_ok()
            && std::fs::write(staging.join(".complete"), "").is_ok();
        if ok && std::fs::rename(&staging, &home).is_err() {
            // dossier existant mais incomplet (extraction interrompue) : on le remplace
            if !marker.is_file() {
                let _ = std::fs::remove_dir_all(&home);
                if std::fs::rename(&staging, &home).is_ok() {
                    return home;
                }
            }
            // un autre processus a gagné la course : sa copie est identique
            let _ = std::fs::remove_dir_all(&staging);
        }
    }
    home
}

fn data_root() -> PathBuf {
    let root = root();
    if has_rules(&root) {
        root
    } else {
        embedded_home()
    }
}

pub fn rules_dir() -> PathBuf {
    data_root().join("rules")
}

pub fn profiles_dir() -> PathBuf {
    data_root().join("profiles")
}

pub fn sites_dir() -> PathBuf {
    root().join("sites")
}

/// Dossier personnel de l'utilisateur : ses starters, règles et profils, en plus de ceux du dépôt.
/// `ALPHARUST_USER_DIR`, sinon `%APPDATA%\alpharust`, `$XDG_CONFIG_HOME/alpharust` ou `~/.config/alpharust`.
pub fn user_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("ALPHARUST_USER_DIR").filter(|d| !d.is_empty()) {
        return PathBuf::from(dir);
    }
    let abs = |k: &str| {
        std::env::var_os(k)
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
    };
    let base = if cfg!(windows) {
        abs("APPDATA")
    } else {
        abs("XDG_CONFIG_HOME").or_else(|| abs("HOME").map(|h| h.join(".config")))
    };
    base.unwrap_or_else(std::env::temp_dir).join("alpharust")
}

pub fn cache_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("ALPHARUST_CACHE_DIR") {
        return PathBuf::from(dir);
    }
    root().join(".alpharust-cache")
}

#[cfg(test)]
mod tests {
    #[test]
    fn embedded_rules_and_profiles_extract_completely() {
        let home = super::embedded_home();
        assert!(home.join(".complete").is_file());
        let count = |d: &str| {
            walk(&home.join(d))
                .into_iter()
                .filter(|p| p.extension().is_some_and(|e| e == "md" || e == "toml"))
                .count()
        };
        assert!(
            count("rules") >= 90,
            "règles extraites : {}",
            count("rules")
        );
        assert!(count("profiles") >= 5);
    }

    #[test]
    fn a_lone_rules_directory_is_not_an_alpharust_root() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("rules")).unwrap();
        assert!(!super::has_rules(dir.path()));
        std::fs::create_dir(dir.path().join("profiles")).unwrap();
        assert!(super::has_rules(dir.path()));
    }

    #[test]
    fn embedded_copy_lives_in_a_per_user_cache_not_a_shared_temp_name() {
        let home = super::embedded_home();
        let shared = std::env::temp_dir().join(concat!("alpharust-", env!("CARGO_PKG_VERSION")));
        assert_ne!(home, shared);
        if super::user_cache_dir().is_some() {
            assert!(home.starts_with(super::user_cache_dir().unwrap()));
        }
    }

    fn walk(dir: &std::path::Path) -> Vec<std::path::PathBuf> {
        let mut out = vec![];
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                out.extend(walk(&p));
            } else {
                out.push(p);
            }
        }
        out
    }
}
