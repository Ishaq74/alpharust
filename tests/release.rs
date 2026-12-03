//! Cohérence de version : `Cargo.toml`, `CHANGELOG.md`, commande d'installation des README et tag de release.

use std::fs;
use std::path::Path;

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn read(name: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(name))
        .unwrap_or_else(|e| panic!("{name} : {e}"))
}

#[test]
fn changelog_top_section_matches_cargo_version() {
    let changelog = read("CHANGELOG.md");
    let top = changelog
        .lines()
        .find_map(|l| l.strip_prefix("## ["))
        .and_then(|l| l.split(']').next())
        .expect("une section `## [x.y.z]` dans CHANGELOG.md");
    assert_eq!(
        top, VERSION,
        "la version de Cargo.toml doit être celle de la première section du CHANGELOG"
    );
}

#[test]
fn readmes_install_the_current_tag() {
    for name in ["README.md", "README.en.md"] {
        let text = read(name);
        let tag = text
            .split("--tag ")
            .nth(1)
            .and_then(|r| r.split_whitespace().next())
            .unwrap_or_else(|| panic!("{name} : commande `cargo install … --tag` absente"));
        assert_eq!(tag, format!("v{VERSION}"), "{name}");
    }
}

/// Un tag `vX.Y.Z` poussé (ou testé) doit correspondre à la version du paquet.
#[test]
fn release_tag_matches_cargo_version() {
    if let Ok(reference) = std::env::var("GITHUB_REF") {
        if let Some(tag) = reference.strip_prefix("refs/tags/") {
            assert_eq!(tag.trim_start_matches('v'), VERSION, "tag {tag}");
        }
    }
}
