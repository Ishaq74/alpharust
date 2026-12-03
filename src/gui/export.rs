//! Archive ZIP d'un projet généré : le contenu est filtré (dépendances, bases, secrets `.env`).

use anyhow::{bail, Context, Result};
use std::fs::File;
use std::io::{self, Write};
use std::path::{Component, Path};
use walkdir::WalkDir;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

/// Composants de chemin exclus (dépendances, environnements, sorties de build, dépôt Git).
const SKIP_DIRS: &[&str] = &[
    "node_modules",
    "vendor",
    ".venv",
    "venv",
    "__pycache__",
    ".tox",
    "target",
    ".git",
    ".tailwind",
    ".astro",
    "dist",
    "staticfiles",
    ".cache",
];

/// Variantes d'environnement sans secret, conservées dans l'archive.
const ENV_TEMPLATES: &[&str] = &[".env.example", ".env.sample", ".env.dist", ".env.template"];

/// Extensions de clés privées et de coffres.
const SECRET_EXTENSIONS: &[&str] = &[".pem", ".key", ".p12", ".pfx", ".jks", ".keystore"];

/// Fichiers exportables au plus : au-delà, mieux vaut `git clone` que d'assembler une archive en mémoire.
const MAX_TOTAL_BYTES: u64 = 512 * 1024 * 1024;

/// Le chemin relatif (depuis la racine du projet) doit-il être omis de l'archive ?
pub fn excluded(rel: &Path) -> bool {
    for c in rel.components() {
        if let Component::Normal(name) = c {
            let name = name.to_string_lossy();
            if SKIP_DIRS.contains(&name.as_ref()) {
                return true;
            }
        }
    }
    let Some(file) = rel.file_name().and_then(|n| n.to_str()) else {
        return false;
    };
    let lower = file.to_ascii_lowercase();
    // tout `.env*` (production, staging, local…) sauf les modèles
    if lower.starts_with(".env") && !ENV_TEMPLATES.contains(&lower.as_str()) {
        return true;
    }
    if SECRET_EXTENSIONS.iter().any(|e| lower.ends_with(e))
        || lower.starts_with("id_rsa")
        || lower.starts_with("id_ed25519")
        || matches!(lower.as_str(), "auth.json" | ".htpasswd" | ".ds_store")
    {
        return true;
    }
    // bases locales (journaux WAL/SHM compris) et messages de contact stockés sans base
    [
        ".db",
        ".sqlite",
        ".sqlite3",
        ".db-wal",
        ".db-shm",
        ".db-journal",
        ".sqlite-wal",
        ".sqlite-shm",
        ".jsonl",
    ]
    .iter()
    .any(|e| lower.ends_with(e))
}

/// Écrit une archive ZIP de `root` (préfixe `archive_name/`) dans `out`.
pub fn write_project_zip(
    root: &Path,
    archive_name: &str,
    mut out: impl Write + io::Seek,
) -> Result<usize> {
    if !root.is_dir() {
        bail!("projet introuvable : {}", root.display());
    }
    let prefix = sanitize_archive_name(archive_name);
    let mut zip = ZipWriter::new(&mut out);
    let files = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Deflated)
        .unix_permissions(0o644);
    let dirs = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Stored)
        .unix_permissions(0o755);
    let mut count = 0usize;
    let mut total = 0u64;
    for entry in WalkDir::new(root).into_iter().filter_entry(|e| {
        let rel = e.path().strip_prefix(root).unwrap_or(e.path());
        e.path() == root || !excluded(rel)
    }) {
        let entry = entry.with_context(|| format!("lecture de {}", root.display()))?;
        let rel = entry
            .path()
            .strip_prefix(root)
            .context("chemin hors du projet")?;
        if rel.as_os_str().is_empty() {
            continue;
        }
        if excluded(rel) {
            continue;
        }
        // jamais de lien symbolique : il pourrait désigner un fichier hors du projet
        if entry.path_is_symlink() {
            continue;
        }
        let name = zip_name(&prefix, rel);
        if entry.file_type().is_dir() {
            zip.add_directory(&name, dirs)
                .with_context(|| format!("dossier {name}"))?;
            continue;
        }
        total += entry.metadata().map(|m| m.len()).unwrap_or(0);
        if total > MAX_TOTAL_BYTES {
            bail!(
                "projet trop volumineux pour l'export ZIP (plus de {} Mo après filtrage) : utiliser git ou copier le dossier",
                MAX_TOTAL_BYTES / (1024 * 1024)
            );
        }
        zip.start_file(&name, files)
            .with_context(|| format!("fichier {name}"))?;
        let mut f = File::open(entry.path()).with_context(|| entry.path().display().to_string())?;
        io::copy(&mut f, &mut zip)?;
        count += 1;
    }
    zip.finish()?;
    Ok(count)
}

/// Archive en mémoire (tests et réponses HTTP de taille raisonnable sans `node_modules`).
pub fn project_zip_bytes(root: &Path, archive_name: &str) -> Result<(Vec<u8>, usize)> {
    let mut buf = std::io::Cursor::new(Vec::new());
    let n = write_project_zip(root, archive_name, &mut buf)?;
    Ok((buf.into_inner(), n))
}

fn sanitize_archive_name(name: &str) -> String {
    let s: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '-'
            }
        })
        .collect();
    let s = s.trim_matches('-').to_string();
    if s.is_empty() {
        "projet".into()
    } else {
        s
    }
}

fn zip_name(prefix: &str, rel: &Path) -> String {
    let mut out = prefix.to_string();
    for c in rel.components() {
        if let Component::Normal(p) = c {
            out.push('/');
            out.push_str(&p.to_string_lossy());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::io::Read;
    use tempfile::tempdir;
    use zip::ZipArchive;

    #[test]
    fn zip_skips_dependencies_databases_and_env_secrets() {
        let dir = tempdir().unwrap();
        let root = dir.path();
        fs::create_dir_all(root.join("src")).unwrap();
        fs::create_dir_all(root.join("node_modules/pkg")).unwrap();
        fs::create_dir_all(root.join("vendor/foo")).unwrap();
        fs::create_dir_all(root.join(".venv/bin")).unwrap();
        fs::write(root.join("src/index.ts"), "export {}\n").unwrap();
        fs::write(root.join(".env.example"), "SMTP_HOST=\n").unwrap();
        fs::write(root.join(".env"), "SMTP_PASS=secret\n").unwrap();
        fs::write(root.join("data.db"), "sqlite").unwrap();
        fs::write(root.join("node_modules/pkg/index.js"), "x").unwrap();
        fs::write(root.join("vendor/foo/x.php"), "x").unwrap();
        fs::write(root.join(".venv/bin/python"), "x").unwrap();

        let (bytes, n) = project_zip_bytes(root, "Demo Site").unwrap();
        assert_eq!(n, 2, "src + .env.example uniquement, {n}");
        let mut zip = ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
        let mut names: Vec<String> = (0..zip.len())
            .map(|i| zip.by_index(i).unwrap().name().unwrap().into_owned())
            .collect();
        names.sort();
        assert!(
            names.iter().any(|n| n.ends_with("src/index.ts")),
            "{names:?}"
        );
        assert!(
            names.iter().any(|n| n.ends_with(".env.example")),
            "{names:?}"
        );
        assert!(
            names.iter().all(|n| !n.contains("node_modules")
                && !n.contains("vendor")
                && !n.contains(".venv")
                && !n.ends_with(".env")
                && !n.ends_with(".db")),
            "{names:?}"
        );
        let mut envex = zip
            .by_name(names.iter().find(|n| n.ends_with(".env.example")).unwrap())
            .unwrap();
        let mut s = String::new();
        envex.read_to_string(&mut s).unwrap();
        assert!(s.contains("SMTP_HOST"));
    }

    #[test]
    fn excluded_paths() {
        assert!(excluded(Path::new("node_modules/x")));
        assert!(excluded(Path::new(".env")));
        assert!(excluded(Path::new("app.db")));
        assert!(!excluded(Path::new(".env.example")));
        assert!(!excluded(Path::new("src/lib.rs")));
    }

    #[test]
    fn every_env_variant_and_private_key_is_excluded() {
        for p in [
            ".env.production",
            ".env.staging",
            ".env.development.local",
            ".ENV",
            "certs/server.pem",
            "deploy/id_rsa",
            "keys/app.key",
            "auth.json",
            "data/app.db-wal",
            "data/app.db-shm",
            "data/contact-messages.jsonl",
            ".git/config",
            ".tailwind/tailwindcss",
        ] {
            assert!(excluded(Path::new(p)), "{p}");
        }
        for p in [".env.sample", ".env.dist", "docs/keys.md", "src/monkey.ts"] {
            assert!(!excluded(Path::new(p)), "{p}");
        }
    }

    #[test]
    fn symlinks_are_never_followed() {
        #[cfg(unix)]
        {
            let dir = tempdir().unwrap();
            let outside = tempdir().unwrap();
            fs::write(outside.path().join("secret.txt"), "top secret").unwrap();
            fs::write(dir.path().join("ok.txt"), "ok").unwrap();
            std::os::unix::fs::symlink(
                outside.path().join("secret.txt"),
                dir.path().join("link.txt"),
            )
            .unwrap();
            let (_, n) = project_zip_bytes(dir.path(), "p").unwrap();
            assert_eq!(n, 1);
        }
    }
}
