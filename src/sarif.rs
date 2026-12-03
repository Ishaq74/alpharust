//! Export SARIF 2.1.0 (spécification OASIS).

use crate::engine::runner::Violation;
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::Path;

/// Clé d'empreinte pour la déduplication des alertes (GitHub code scanning).
const FINGERPRINT_KEY: &str = "alpharustFingerprint/v1";

#[derive(Serialize)]
struct SarifLog {
    #[serde(rename = "$schema")]
    schema: &'static str,
    version: &'static str,
    runs: Vec<SarifRun>,
}

#[derive(Serialize)]
struct SarifRun {
    tool: SarifTool,
    results: Vec<SarifResult>,
}

#[derive(Serialize)]
struct SarifTool {
    driver: SarifDriver,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SarifDriver {
    name: &'static str,
    version: &'static str,
    information_uri: &'static str,
    rules: Vec<SarifRule>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SarifRule {
    id: String,
    name: String,
    short_description: SarifMessage,
    full_description: SarifMessage,
    help_uri: String,
    default_configuration: SarifConfiguration,
}

#[derive(Serialize)]
struct SarifConfiguration {
    level: &'static str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SarifResult {
    rule_id: String,
    rule_index: usize,
    level: &'static str,
    message: SarifMessage,
    locations: Vec<SarifLocation>,
    partial_fingerprints: BTreeMap<&'static str, String>,
}

#[derive(Serialize)]
struct SarifMessage {
    text: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SarifLocation {
    physical_location: SarifPhysicalLocation,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SarifPhysicalLocation {
    artifact_location: SarifArtifactLocation,
    region: SarifRegion,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SarifArtifactLocation {
    uri: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    uri_base_id: Option<&'static str>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SarifRegion {
    start_line: usize,
}

/// Niveau SARIF pour une sévérité AlphaRust (`info` → `note`).
fn level(severity: &str) -> &'static str {
    match severity {
        "error" => "error",
        "warning" => "warning",
        _ => "note",
    }
}

/// Chemin relatif à `base` (le dossier d'où part l'analyse, normalement la racine du dépôt) avec des `/` ;
/// `(chemin, relatif ?)`. Un chemin hors de `base` devient une URI `file:///`.
fn uri(file: &str, base: Option<&Path>) -> (String, bool) {
    let norm = file.replace('\\', "/");
    // préfixe « verbatim » de Windows laissé par `canonicalize`
    let norm = norm.trim_start_matches("./");
    let norm = norm.strip_prefix("//?/").unwrap_or(norm);
    if let Some(base) = base {
        let b = base.to_string_lossy().replace('\\', "/");
        let b = b.strip_prefix("//?/").unwrap_or(&b);
        if let Some(rest) = norm
            .strip_prefix(b.trim_end_matches('/'))
            .and_then(|r| r.strip_prefix('/'))
        {
            return (rest.to_string(), true);
        }
    }
    let absolute = norm.starts_with('/') || norm.chars().nth(1) == Some(':');
    if absolute {
        (format!("file:///{}", norm.trim_start_matches('/')), false)
    } else {
        (norm.to_string(), true)
    }
}

/// SARIF avec chemins relatifs au dossier courant.
pub fn to_sarif(violations: &[Violation]) -> String {
    to_sarif_in(violations, std::env::current_dir().ok().as_deref())
}

pub fn to_sarif_in(violations: &[Violation], base: Option<&Path>) -> String {
    // Une entrée `rules[]` par règle effectivement signalée ; `ruleIndex` y renvoie.
    let mut index: BTreeMap<&str, usize> = BTreeMap::new();
    let mut rules = Vec::new();
    for v in violations {
        if !index.contains_key(v.rule_id.as_str()) {
            index.insert(&v.rule_id, rules.len());
            rules.push(SarifRule {
                id: v.rule_id.clone(),
                name: v.rule.clone(),
                short_description: SarifMessage {
                    text: v.rule.clone(),
                },
                full_description: SarifMessage {
                    text: v.message.clone(),
                },
                help_uri: format!(
                    // alpharust-ignore: no-hardcoded-urls
                    "https://github.com/Ishaq74/alpharust/blob/main/rules/{}.md",
                    v.rule_id
                ),
                default_configuration: SarifConfiguration {
                    level: level(&v.severity),
                },
            });
        }
    }
    let results = violations
        .iter()
        .map(|v| {
            let (uri, relative) = uri(&v.file, base);
            SarifResult {
                rule_id: v.rule_id.clone(),
                rule_index: index[v.rule_id.as_str()],
                level: level(&v.severity),
                message: SarifMessage {
                    text: v.message.clone(),
                },
                locations: vec![SarifLocation {
                    physical_location: SarifPhysicalLocation {
                        artifact_location: SarifArtifactLocation {
                            uri,
                            uri_base_id: relative.then_some("%SRCROOT%"),
                        },
                        region: SarifRegion { start_line: v.line },
                    },
                }],
                partial_fingerprints: BTreeMap::from([(FINGERPRINT_KEY, v.fingerprint.clone())]),
            }
        })
        .collect();

    let log = SarifLog {
        // alpharust-ignore: no-hardcoded-urls
        schema: "https://json.schemastore.org/sarif-2.1.0.json",
        version: "2.1.0",
        runs: vec![SarifRun {
            tool: SarifTool {
                driver: SarifDriver {
                    name: "alpharust",
                    version: env!("CARGO_PKG_VERSION"),
                    // alpharust-ignore: no-hardcoded-urls
                    information_uri: "https://github.com/Ishaq74/alpharust",
                    rules,
                },
            },
            results,
        }],
    };
    serde_json::to_string_pretty(&log).unwrap_or_else(|_| "{}".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(rule: &str, sev: &str, line: usize) -> Violation {
        Violation {
            file: "./src\\a.rs".into(),
            line,
            rule: rule.into(),
            rule_id: format!("core/{rule}"),
            message: "m".into(),
            severity: sev.into(),
            fingerprint: "abc123".into(),
        }
    }

    #[test]
    fn valid_sarif_structure() {
        let out = to_sarif_in(
            &[v("a", "error", 3), v("b", "info", 4), v("a", "error", 9)],
            None,
        );
        let json: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert_eq!(json["version"], "2.1.0");
        let run = &json["runs"][0];
        assert_eq!(run["tool"]["driver"]["name"], "alpharust");
        let rules = run["tool"]["driver"]["rules"].as_array().unwrap();
        assert_eq!(rules.len(), 2);
        assert_eq!(rules[0]["shortDescription"]["text"], "a");
        assert!(rules[0]["helpUri"]
            .as_str()
            .unwrap()
            .ends_with("rules/core/a.md"));
        let results = run["results"].as_array().unwrap();
        assert_eq!(results.len(), 3);
        assert_eq!(results[0]["ruleId"], "core/a");
        assert_eq!(results[0]["ruleIndex"], 0);
        assert_eq!(results[1]["level"], "note");
        assert_eq!(results[2]["ruleIndex"], 0);
        assert_eq!(
            results[0]["partialFingerprints"]["alpharustFingerprint/v1"],
            "abc123"
        );
        let loc = &results[0]["locations"][0]["physicalLocation"];
        assert_eq!(loc["artifactLocation"]["uri"], "src/a.rs");
        assert_eq!(loc["artifactLocation"]["uriBaseId"], "%SRCROOT%");
        assert_eq!(loc["region"]["startLine"], 3);
    }

    #[test]
    fn absolute_paths_are_made_relative_to_the_base() {
        assert_eq!(
            uri("/work/repo/src/a.rs", Some(Path::new("/work/repo"))),
            ("src/a.rs".to_string(), true)
        );
        // alpharust-ignore: no-hardcoded-paths
        let win = ("C:\\work\\repo\\src\\a.rs", "C:\\work\\repo");
        assert_eq!(
            uri(win.0, Some(Path::new(win.1))),
            ("src/a.rs".to_string(), true)
        );
        // hors de la base : URI absolue, sans uriBaseId
        assert_eq!(
            uri("/etc/x.conf", Some(Path::new("/work/repo"))),
            ("file:///etc/x.conf".to_string(), false)
        );
    }

    #[test]
    fn empty_results_are_valid() {
        let json: serde_json::Value = serde_json::from_str(&to_sarif_in(&[], None)).unwrap();
        assert!(json["runs"][0]["results"].as_array().unwrap().is_empty());
    }
}
