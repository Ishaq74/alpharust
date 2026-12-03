//! Modules d'un site : blocs fonctionnels que l'on coche (blog, boutique, cours, organisations…).
//!
//! Un module est décrit une seule fois ici (nom, explication, dépendances) et chaque framework dit s'il le fournit
//! (`Support`). Une demande liste les modules voulus ; les modules prêts activent le drapeau `mod_<id>` des templates
//! (`@@if mod_blog@@ … @@end@@`), ce qui garde un seul moteur de templates pour les trois frameworks.
//!
//! `modules` absent d'une demande = comportement historique : tous les modules « de base » du site vitrine
//! (blog, services, contact) sont présents. Une liste explicite remplace ce défaut, ce qui permet de les retirer.

use crate::scaffold::Framework;
use anyhow::{bail, Result};
use serde::Serialize;

/// Ce qu'un framework sait faire d'un module.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(tag = "state", content = "source", rename_all = "snake_case")]
pub enum Support {
    /// Généré et vérifié par AlphaRust.
    Ready,
    /// Prévu : la source existe (dépôt de référence) mais le module n'est pas encore porté.
    Planned(&'static str),
    /// Sans objet pour ce framework.
    No,
}

#[derive(Debug, Clone, Copy)]
pub struct Module {
    pub id: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub group: &'static str,
    /// Modules qui doivent être cochés avec celui-ci.
    pub requires: &'static [&'static str],
    /// Présent par défaut dans le site vitrine historique (donc retirable).
    pub core: bool,
    pub astro: Support,
    pub laravel: Support,
    pub wagtail: Support,
}

use Support::{No, Planned, Ready};

/// Dépôts de référence de l'utilisateur, d'où viennent les modules.
const ATOMIC: &str = "Ishaq74/atomic";
const MANECMS: &str = "Ishaq74/manecms";
const WAGTAIL_CMS: &str = "Ishaq74/wagtail-cms";
const TETOUAN: &str = "Ishaq74/tetouanluxury";
const ZAMZAT: &str = "Ishaq74/zamzat";

pub const MODULES: &[Module] = &[
    Module {
        id: "blog",
        label: "Blog",
        description: "Articles, catégories, étiquettes, page de lecture et liste paginée.",
        group: "Contenu",
        requires: &[],
        core: true,
        astro: Planned(ATOMIC),
        laravel: Planned(MANECMS),
        wagtail: Planned(WAGTAIL_CMS),
    },
    Module {
        id: "services",
        label: "Services",
        description: "Fiches de services avec description, tarifs et demande de devis.",
        group: "Contenu",
        requires: &[],
        core: true,
        astro: Planned(ATOMIC),
        laravel: Planned(MANECMS),
        wagtail: Planned(WAGTAIL_CMS),
    },
    Module {
        id: "contact",
        label: "Contact",
        description: "Formulaire de contact avec envoi d'e-mail et message enregistré.",
        group: "Échange",
        requires: &[],
        core: true,
        astro: Planned(ATOMIC),
        laravel: Planned(MANECMS),
        wagtail: Planned(WAGTAIL_CMS),
    },
    Module {
        id: "portfolio",
        label: "Portfolio",
        description: "Réalisations avec images, catégories et page de détail.",
        group: "Contenu",
        requires: &[],
        core: false,
        astro: Planned(ZAMZAT),
        laravel: Planned(MANECMS),
        wagtail: Planned(WAGTAIL_CMS),
    },
    Module {
        id: "team",
        label: "Équipe",
        description: "Profils des membres : photo, rôle, présentation.",
        group: "Contenu",
        requires: &[],
        core: false,
        astro: Planned(ATOMIC),
        laravel: Planned(MANECMS),
        wagtail: Planned(WAGTAIL_CMS),
    },
    Module {
        id: "faq",
        label: "FAQ",
        description: "Questions fréquentes regroupées par thème.",
        group: "Contenu",
        requires: &[],
        core: false,
        astro: Planned(TETOUAN),
        laravel: Planned(MANECMS),
        wagtail: Planned(WAGTAIL_CMS),
    },
    Module {
        id: "testimonials",
        label: "Témoignages",
        description: "Avis de clients affichés sur le site.",
        group: "Contenu",
        requires: &[],
        core: false,
        astro: Planned(ATOMIC),
        laravel: Planned(MANECMS),
        wagtail: Planned(WAGTAIL_CMS),
    },
    Module {
        id: "agenda",
        label: "Agenda",
        description: "Événements et réservations.",
        group: "Échange",
        requires: &[],
        core: false,
        astro: Planned(TETOUAN),
        laravel: Planned(MANECMS),
        wagtail: Planned(WAGTAIL_CMS),
    },
    Module {
        id: "comments",
        label: "Commentaires et avis",
        description: "Commentaires modérés, avis avec note, « utile », signalement.",
        group: "Échange",
        requires: &[],
        core: false,
        astro: Planned(ATOMIC),
        laravel: Planned(MANECMS),
        wagtail: Planned(WAGTAIL_CMS),
    },
    Module {
        id: "proposals",
        label: "Propositions d'articles",
        description: "Les lecteurs proposent un article ; l'équipe le relit et le publie.",
        group: "Échange",
        requires: &["blog"],
        core: false,
        astro: Planned(ATOMIC),
        laravel: Planned(MANECMS),
        wagtail: Planned(WAGTAIL_CMS),
    },
    Module {
        id: "shop",
        label: "Boutique",
        description: "Catalogue, panier, paiement, commandes, stocks, livraisons, factures, taxes et devises.",
        group: "Commerce",
        requires: &[],
        core: false,
        astro: Planned(ZAMZAT),
        laravel: Planned(MANECMS),
        wagtail: Planned(WAGTAIL_CMS),
    },
    Module {
        id: "courses",
        label: "Cours",
        description: "Formations en leçons, inscriptions et progression.",
        group: "Commerce",
        requires: &[],
        core: false,
        astro: Planned(ATOMIC),
        laravel: Planned(MANECMS),
        wagtail: Planned(WAGTAIL_CMS),
    },
    Module {
        id: "organizations",
        label: "Organisations",
        description: "Plusieurs structures sur un même site : membres, rôles, administration propre à chacune.",
        group: "Structure",
        requires: &[],
        core: false,
        astro: Planned(ATOMIC),
        laravel: Planned(MANECMS),
        wagtail: Planned(WAGTAIL_CMS),
    },
];

impl Module {
    pub fn find(id: &str) -> Option<&'static Module> {
        MODULES.iter().find(|m| m.id == id)
    }

    pub fn support(&self, f: Framework) -> Support {
        match f {
            Framework::Astro => self.astro,
            Framework::Laravel => self.laravel,
            Framework::Wagtail => self.wagtail,
            Framework::Rust => No,
        }
    }
}

/// Identifiants des modules présents par défaut dans un site vitrine.
pub fn defaults() -> Vec<String> {
    MODULES
        .iter()
        .filter(|m| m.core)
        .map(|m| m.id.to_string())
        .collect()
}

/// Modules effectifs d'une demande : la liste explicite, sinon les modules de base.
pub fn effective(requested: Option<&[String]>) -> Vec<String> {
    match requested {
        Some(list) => list.to_vec(),
        None => defaults(),
    }
}

/// Contrôle une liste de modules pour un framework : ids connus, sans doublon, dépendances cochées,
/// modules disponibles seulement. Un module « prévu » est refusé avec le dépôt d'où il viendra.
pub fn validate(framework: Framework, site: bool, list: &[String]) -> Result<()> {
    let mut seen = std::collections::BTreeSet::new();
    for id in list {
        if Module::find(id).is_none() {
            let all: Vec<&str> = MODULES.iter().map(|m| m.id).collect();
            bail!("module inconnu `{id}` (disponibles : {})", all.join(", "));
        }
        if !seen.insert(id.as_str()) {
            bail!("module `{id}` en double");
        }
    }
    if !list.is_empty() && !site {
        bail!("les modules s'ajoutent à un site vitrine : choisir « Site vitrine » comme type de projet");
    }
    for id in list {
        let Some(m) = Module::find(id) else { continue };
        match m.support(framework) {
            Ready => {}
            Planned(src) => bail!(
                "le module `{id}` n'est pas encore disponible pour {} (source : {src})",
                framework.label()
            ),
            No => bail!("le module `{id}` n'existe pas pour {}", framework.label()),
        }
        for dep in m.requires {
            if !list.iter().any(|x| x == dep) {
                bail!("le module `{id}` demande aussi le module `{dep}`");
            }
        }
    }
    Ok(())
}

/// JSON de description pour la GUI et la CLI.
pub fn describe() -> Vec<serde_json::Value> {
    MODULES
        .iter()
        .map(|m| {
            serde_json::json!({
                "id": m.id,
                "label": m.label,
                "description": m.description,
                "group": m.group,
                "requires": m.requires,
                "core": m.core,
                "support": {
                    "astro": m.astro,
                    "laravel": m.laravel,
                    "wagtail": m.wagtail,
                },
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_unique_and_dependencies_exist() {
        let mut ids: Vec<&str> = MODULES.iter().map(|m| m.id).collect();
        ids.sort_unstable();
        let n = ids.len();
        ids.dedup();
        assert_eq!(ids.len(), n);
        for m in MODULES {
            for d in m.requires {
                assert!(Module::find(d).is_some(), "{} → {d}", m.id);
            }
        }
    }

    #[test]
    fn default_modules_are_the_historical_vitrine() {
        assert_eq!(defaults(), ["blog", "services", "contact"]);
        assert_eq!(effective(None), defaults());
        assert_eq!(effective(Some(&["blog".to_string()])), ["blog"]);
        assert!(effective(Some(&[])).is_empty());
    }

    #[test]
    fn validation_explains_unknown_planned_and_missing_modules() {
        let ask = |f, site, l: &[&str]| {
            validate(
                f,
                site,
                &l.iter().map(ToString::to_string).collect::<Vec<_>>(),
            )
            .map_err(|e| e.to_string())
        };
        assert!(ask(Framework::Wagtail, true, &[]).is_ok());
        assert!(ask(Framework::Wagtail, true, &["nexiste-pas"])
            .unwrap_err()
            .contains("inconnu"));
        assert!(ask(Framework::Wagtail, true, &["blog", "blog"])
            .unwrap_err()
            .contains("double"));
        assert!(ask(Framework::Wagtail, false, &["blog"])
            .unwrap_err()
            .contains("site vitrine"));
        assert!(ask(Framework::Rust, true, &["blog"]).is_err());
    }
}
