//! Interface en ligne de commande.

use crate::engine::{self, composer, reporter, validate};
use crate::generators::{checks, docs, readme};
use crate::parser::{cache, Rule};
use crate::profiles::Profile;
use crate::scaffold::astro::{AstroOptions, PackageManager, Template, TsLevel};
use crate::scaffold::laravel::{Database, LaravelOptions, Starter};
use crate::scaffold::platform::{Db, UiKit};
use crate::scaffold::rust::{CrateKind, RustOptions};
use crate::scaffold::smtp::{SmtpConfig, SmtpPreset};
use crate::scaffold::theme::ThemeColors;
use crate::scaffold::wagtail::{WagtailDb, WagtailOptions};
use crate::scaffold::{self, Event, Framework, Options, Request};
use crate::{gui, paths, sarif, tui};
use anyhow::{bail, Result};
use clap::{Parser, Subcommand, ValueEnum};
use std::io::Write;
use std::path::PathBuf;

mod progress;
mod wizard;

#[derive(Parser)]
#[command(
    name = "alpharust",
    version,
    about = "AlphaRust — règles de qualité, générateurs de projets, CLI + TUI + GUI web",
    long_about = None
)]
struct Cli {
    /// Ne pas utiliser le cache des règles (.alpharust-cache/)
    #[arg(long, global = true)]
    no_cache: bool,
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Lint un chemin avec les règles AlphaRust
    Lint {
        #[arg(default_value = ".")]
        path: PathBuf,
        #[arg(
            short,
            long,
            help = "Profil à utiliser (défaut: .alpharust.toml, sinon toutes les règles)"
        )]
        profile: Option<String>,
        #[arg(long, help = "Sortie au format SARIF 2.1.0", conflicts_with = "json")]
        sarif: bool,
        #[arg(long, help = "Sortie JSON")]
        json: bool,
        #[arg(
            long,
            value_enum,
            help = "Sévérité minimale qui fait échouer la commande (défaut: error)"
        )]
        fail_on: Option<Severity>,
        #[arg(long, help = "Analyser aussi les fichiers écartés par les .gitignore")]
        no_gitignore: bool,
        #[arg(
            long,
            help = "Lister (sur stderr) les violations masquées par `alpharust-ignore`"
        )]
        report_ignores: bool,
    },
    /// Lister les règles, les profils ou les checkers
    List {
        #[arg(long, help = "Lister les profils au lieu des règles")]
        profiles: bool,
        #[arg(
            long,
            help = "Lister les checkers sémantiques",
            conflicts_with = "profiles"
        )]
        checkers: bool,
    },
    /// Valider toutes les règles, exemples et profils
    CheckRules,
    /// Assistant interactif : questions guidées, aperçu des commandes, génération
    New {
        /// Nom du projet (sinon demandé)
        name: Option<String>,
        /// Framework (sinon demandé)
        #[arg(value_enum, short, long)]
        framework: Option<GeneratorKind>,
    },
    /// Générer un projet avec les outils officiels (create-astro, composer, wagtail start, cargo new)
    Generate {
        #[arg(value_enum)]
        framework: GeneratorKind,
        name: String,
        #[command(flatten)]
        opts: GenOpts,
    },
    /// Lister les projets générés (état, briques, tâches disponibles)
    Projects {
        #[arg(long, help = "Dossier à parcourir (défaut : sites/)")]
        dir: Option<PathBuf>,
        #[arg(long, help = "Sortie JSON")]
        json: bool,
    },
    /// Exécuter une tâche sur un projet généré : install, dev, build, check, test, lint, update
    Run {
        /// Nom (dans sites/) ou chemin du projet
        project: String,
        /// install | dev | build | check | test | lint | update
        task: String,
        #[arg(long, help = "Dossier des projets (défaut : sites/)")]
        dir: Option<PathBuf>,
        #[arg(long, help = "Événements en JSON (une ligne par événement)")]
        json: bool,
        #[arg(short, long, help = "Afficher toutes les lignes de journal")]
        verbose: bool,
    },
    /// Lister les préréglages de génération (`generate astro <nom> --preset …`)
    Presets {
        #[arg(long, help = "Sortie JSON")]
        json: bool,
    },
    /// Lister les modules d'un site (blog, boutique, cours…) et leur disponibilité par framework
    Modules {
        #[arg(long, help = "Sortie JSON")]
        json: bool,
    },
    /// Lister les starters : projets types fournis, du dépôt (`starters/`) et personnels
    Starters {
        #[arg(long, help = "Sortie JSON")]
        json: bool,
    },
    /// Créer un projet depuis un starter (voir `alpharust starters`)
    Create {
        /// Identifiant du starter
        starter: String,
        /// Nom du projet (créé dans sites/<nom>)
        name: String,
        #[arg(long, help = "Remplacer un projet généré par AlphaRust")]
        force: bool,
        #[arg(
            long,
            help = "Installer Node.js (nvm, fnm, Volta) s'il manque ou est trop ancien"
        )]
        install_tools: bool,
        #[arg(long, help = "Afficher le plan sans rien exécuter")]
        dry_run: bool,
        #[arg(long, help = "Événements en JSON (une ligne par événement)")]
        json: bool,
        #[arg(short, long, help = "Afficher toutes les lignes de journal")]
        verbose: bool,
    },
    /// Initialiser un projet Rust (alias de `generate rust`)
    Init {
        name: String,
        #[command(flatten)]
        opts: GenOpts,
    },
    /// Vérifier les outils installés (node, npm/pnpm/yarn/bun, php, composer, python, cargo, git)
    Doctor {
        #[arg(value_enum, short, long)]
        framework: Option<GeneratorKind>,
        #[arg(
            long,
            help = "Installer un outil manquant ou trop ancien quand c'est possible (Node.js avec nvm, fnm ou Volta)"
        )]
        install: bool,
    },
    /// Générer un README
    Readme { name: String },
    /// Générer de la documentation
    Docs { name: String },
    /// Générer une checklist Markdown des règles d'un profil
    Checks {
        #[arg(short, long)]
        profile: Option<String>,
    },
    /// Gérer le cache des règles compilées
    Cache {
        #[arg(value_enum)]
        action: CacheAction,
    },
    /// Mode TUI interactif
    Tui,
    /// Mode GUI web
    Gui {
        #[arg(short, long, default_value_t = gui::DEFAULT_PORT)]
        port: u16,
    },
}

#[derive(ValueEnum, Clone, Copy)]
enum Severity {
    Error,
    Warning,
    Info,
}

impl Severity {
    fn as_str(self) -> &'static str {
        match self {
            Severity::Error => "error",
            Severity::Warning => "warning",
            Severity::Info => "info",
        }
    }
}

#[derive(ValueEnum, Clone, Copy)]
enum GeneratorKind {
    Astro,
    Laravel,
    Wagtail,
    Rust,
}

impl GeneratorKind {
    fn framework(self) -> Framework {
        match self {
            GeneratorKind::Astro => Framework::Astro,
            GeneratorKind::Laravel => Framework::Laravel,
            GeneratorKind::Wagtail => Framework::Wagtail,
            GeneratorKind::Rust => Framework::Rust,
        }
    }
}

/// Options de génération (communes + propres à chaque framework).
#[derive(clap::Args, Clone, Default)]
struct GenOpts {
    #[arg(short, long, help = "Dossier du projet (défaut : sites/<name>)")]
    path: Option<PathBuf>,
    #[arg(
        long,
        help = "Remplacer un projet AlphaRust existant (jamais un dossier étranger)"
    )]
    force: bool,
    #[arg(long, help = "Ne pas installer les dépendances")]
    no_install: bool,
    #[arg(long, help = "Ne pas vérifier le résultat (build, tests, lint)")]
    no_verify: bool,
    #[arg(long, help = "Pas de dépôt Git")]
    no_git: bool,
    #[arg(
        long,
        help = "Installer automatiquement un outil manquant ou trop ancien quand c'est possible (Node.js avec nvm, fnm ou Volta)"
    )]
    install_tools: bool,
    #[arg(long, help = "Afficher le plan exact (commandes) sans rien exécuter")]
    dry_run: bool,
    #[arg(
        long,
        value_name = "ID,ID|none",
        value_delimiter = ',',
        help = "[site vitrine] modules à inclure (voir `alpharust modules`) ; `none` = aucun. Défaut : blog, services, contact"
    )]
    module: Option<Vec<String>>,
    #[arg(long, help = "Événements en JSON (une ligne par événement) sur stdout")]
    json: bool,
    #[arg(short, long, help = "Afficher toutes les lignes de journal")]
    verbose: bool,
    // — Astro —
    #[arg(
        long,
        value_name = "ID",
        help = "[astro] préréglage de briques (voir `alpharust presets`)"
    )]
    preset: Option<String>,
    #[arg(
        long,
        value_name = "npm|pnpm|yarn|bun",
        help = "[astro] gestionnaire de paquets"
    )]
    pm: Option<String>,
    #[arg(
        long,
        value_name = "alpharust|minimal|basics|blog",
        help = "[astro] template"
    )]
    template: Option<String>,
    #[arg(
        long = "ts",
        value_name = "base|strict|strictest",
        help = "[astro] niveau TypeScript"
    )]
    typescript: Option<String>,
    #[arg(
        short = 'i',
        long = "integration",
        value_delimiter = ',',
        help = "[astro] intégrations : tailwind, mdx, sitemap, react, vue, svelte"
    )]
    integrations: Vec<String>,
    #[arg(
        long,
        help = "[astro] URL publique du site (requise par sitemap et blog)"
    )]
    site: Option<String>,
    #[arg(long, help = "[astro] ne pas installer @astrojs/check")]
    no_typecheck: bool,
    #[arg(
        long,
        value_name = "none|starwind|concordia|css",
        help = "kit d'interface — astro : starwind (Tailwind) ou concordia (CSS) ; laravel, wagtail : css (design kit CSS) ou starwind (Tailwind + classes Starwind), même catalogue et même site"
    )]
    ui: Option<String>,
    #[arg(
        long,
        value_name = "#rrggbb",
        help = "[astro ; laravel, wagtail avec --ui css|starwind] couleur primaire de marque (WCAG)"
    )]
    theme_primary: Option<String>,
    #[arg(
        long,
        value_name = "#rrggbb",
        help = "[astro ; laravel, wagtail avec --ui css|starwind] couleur secondaire de marque"
    )]
    theme_secondary: Option<String>,
    #[arg(
        long,
        value_name = "#rrggbb",
        help = "[astro ; laravel, wagtail avec --ui css|starwind] couleur d'accent de marque"
    )]
    theme_accent: Option<String>,
    #[arg(
        long = "css-variant",
        value_delimiter = ',',
        help = "[astro, ui concordia] variantes : initial, retro, modern, futuristic (défaut : toutes)"
    )]
    css_variants: Vec<String>,
    #[arg(
        long,
        value_name = "URL",
        help = "[astro] URL de développement (postgres, mysql ou libsql/Turso) : applique les migrations"
    )]
    db_url: Option<String>,
    #[arg(
        long,
        help = "comptes du site : [astro] Better Auth (exige --db) ; [laravel] Fortify ; [wagtail] auth Django (exigent --ui none|css|starwind)"
    )]
    auth: bool,
    #[arg(
        long,
        value_name = "JEU",
        help = "[site vitrine] jeu d'icônes Iconify : mdi (défaut), lucide, ou tout jeu Iconify (tabler, ph…) ; drapeaux Circle Flags"
    )]
    icons: Option<String>,
    #[arg(
        long,
        value_delimiter = ',',
        value_name = "LANGUES",
        help = "langues : fr, en, es, ar (RTL) — site vitrine (fr toujours, défaut fr,en) ; [astro] sans --ui : routage i18n (la première est par défaut)"
    )]
    langs: Vec<String>,
    #[arg(
        long = "auth-plugin",
        value_delimiter = ',',
        help = "[astro] plugins Better Auth : username, admin, organization"
    )]
    auth_plugins: Vec<String>,
    #[arg(
        long,
        value_delimiter = ',',
        help = "[astro] déprécié : alias de --langs (la première langue est celle par défaut)"
    )]
    i18n: Vec<String>,
    #[arg(long, help = "[astro] Dockerfile + docker-compose")]
    docker: bool,
    #[arg(long, help = "[astro] workflow GitHub Actions")]
    ci: bool,
    // — Laravel —
    #[arg(
        long,
        value_name = "none|breeze-blade|breeze-livewire|breeze-react|breeze-vue|breeze-api",
        help = "[laravel] kit de démarrage"
    )]
    starter: Option<String>,
    #[arg(long, help = "[laravel] Breeze en mode sombre")]
    dark: bool,
    #[arg(long, help = "[laravel] Pest au lieu de PHPUnit (Breeze)")]
    pest: bool,
    #[arg(
        long,
        value_name = "sqlite|postgres|mysql|mariadb|sqlsrv|libsql|none",
        help = "base de données — [astro] none (défaut), sqlite, postgres, mysql, libsql (Turso) ; [laravel] sqlite (défaut), postgres (pgsql), mysql, mariadb, sqlsrv ; [wagtail] sqlite (défaut), postgres, mysql"
    )]
    db: Option<String>,
    #[arg(long, help = "[laravel] npm install && npm run build même sans kit")]
    frontend: bool,
    // — Wagtail —
    #[arg(
        long = "package",
        value_delimiter = ',',
        help = "[wagtail] paquets pip supplémentaires"
    )]
    packages: Vec<String>,
    #[arg(long, help = "[wagtail] ne pas exécuter migrate")]
    no_migrate: bool,
    // — Courrier (Astro, Laravel, Wagtail) —
    #[arg(
        long,
        value_name = "none|mailpit|gmail|brevo|mailgun|ses|resend|ovh|custom",
        help = "relais SMTP — Mailpit par défaut dès qu'il y a des comptes ou un formulaire de contact ; --smtp none désactive l'envoi"
    )]
    smtp: Option<String>,
    #[arg(
        long,
        value_name = "HOTE",
        help = "hôte SMTP (surcharge le préréglage, obligatoire avec --smtp custom)"
    )]
    smtp_host: Option<String>,
    #[arg(
        long,
        value_name = "PORT",
        help = "port SMTP (défaut du préréglage : 587, 465 pour OVH, 1025 pour Mailpit)"
    )]
    smtp_port: Option<u16>,
    #[arg(
        long,
        help = "TLS implicite (port 465) ; sans ce drapeau : STARTTLS (587) ou clair (Mailpit)"
    )]
    smtp_secure: bool,
    #[arg(
        long,
        value_name = "USER",
        help = "utilisateur SMTP (le mot de passe se renseigne dans .env : SMTP_PASS / MAIL_PASSWORD / EMAIL_HOST_PASSWORD)"
    )]
    smtp_user: Option<String>,
    #[arg(
        long,
        value_name = "EMAIL",
        help = "adresse d'expédition (SMTP_FROM_EMAIL / MAIL_FROM_ADDRESS / DEFAULT_FROM_EMAIL)"
    )]
    smtp_from: Option<String>,
    #[arg(long, value_name = "NOM", help = "nom d'expédition")]
    smtp_from_name: Option<String>,
    #[arg(
        long,
        value_name = "EMAIL",
        help = "destinataire des notifications du formulaire de contact"
    )]
    smtp_notify: Option<String>,
    #[arg(
        long,
        value_name = "REGION",
        help = "[smtp ses] région AWS (défaut eu-west-1)"
    )]
    smtp_region: Option<String>,
    // — Rust —
    #[arg(long, value_name = "bin|lib", help = "[rust] type de crate")]
    kind: Option<String>,
    #[arg(long, value_name = "2018|2021|2024", help = "[rust] édition")]
    edition: Option<String>,
    #[arg(
        long = "dep",
        value_delimiter = ',',
        help = "[rust] dépendances (cargo add) : clap, anyhow, serde…"
    )]
    deps: Vec<String>,
}

fn parse_opt<T>(
    label: &str,
    v: &Option<String>,
    f: impl Fn(&str) -> Option<T>,
    choices: &str,
) -> Result<Option<T>> {
    match v {
        None => Ok(None),
        Some(s) => f(s).map(Some).ok_or_else(|| {
            anyhow::anyhow!("valeur invalide pour {label} : `{s}` (attendu : {choices})")
        }),
    }
}

/// `--ui` pour Laravel et Wagtail : `css`, `starwind` ou `none` (site sans kit). Renvoie (site, starwind, kit).
fn parse_catalog_ui(v: &Option<String>) -> Result<(bool, bool, bool)> {
    // (site vitrine, starwind, kit de composants). `--ui` absent = pas de site ;
    // `--ui none` = site sans kit (vous apportez vos styles) ; css / starwind = catalogue.
    match v.as_deref() {
        None => Ok((false, false, false)),
        Some("none") => Ok((true, false, false)),
        Some("css") | Some("concordia") => Ok((true, false, true)),
        Some("starwind") => Ok((true, true, true)),
        Some(other) => {
            bail!("valeur invalide pour --ui : `{other}` (attendu pour laravel et wagtail : none, css, starwind)")
        }
    }
}

/// Palette de marque depuis `--theme-primary/secondary/accent` (Astro, et design kit Laravel/Wagtail).
fn theme_from(o: &GenOpts) -> Option<ThemeColors> {
    if o.theme_primary.is_none() && o.theme_secondary.is_none() && o.theme_accent.is_none() {
        return None;
    }
    let mut t = ThemeColors::default();
    if let Some(c) = &o.theme_primary {
        t.primary = c.clone();
    }
    if let Some(c) = &o.theme_secondary {
        t.secondary = c.clone();
    }
    if let Some(c) = &o.theme_accent {
        t.accent = c.clone();
    }
    Some(t)
}

fn smtp_from(o: &GenOpts) -> Result<Option<SmtpConfig>> {
    let preset = parse_opt(
        "--smtp",
        &o.smtp,
        SmtpPreset::parse,
        "none, mailpit, gmail, brevo, mailgun, ses, resend, ovh, custom",
    )?;
    let touched = preset.is_some()
        || o.smtp_host.is_some()
        || o.smtp_port.is_some()
        || o.smtp_secure
        || o.smtp_user.is_some()
        || o.smtp_from.is_some()
        || o.smtp_from_name.is_some()
        || o.smtp_notify.is_some()
        || o.smtp_region.is_some();
    if !touched {
        return Ok(None);
    }
    let preset = preset.unwrap_or(if o.smtp_host.is_some() {
        SmtpPreset::Custom
    } else {
        SmtpPreset::Mailpit
    });
    let cfg = SmtpConfig {
        preset,
        host: o.smtp_host.clone(),
        port: o.smtp_port,
        secure: o.smtp_secure.then_some(true),
        user: o.smtp_user.clone(),
        from_email: o.smtp_from.clone(),
        from_name: o.smtp_from_name.clone(),
        region: o.smtp_region.clone(),
        notify: o.smtp_notify.clone(),
    };
    cfg.validate()?;
    Ok(Some(cfg))
}

/// Construit la demande depuis les flags ; refuse les options d'un autre framework.
fn request_from(framework: Framework, name: &str, o: &GenOpts) -> Result<Request> {
    let mut foreign: Vec<&str> = Vec::new();
    let astro_set = o.pm.is_some()
        || o.preset.is_some()
        || o.template.is_some()
        || o.typescript.is_some()
        || !o.integrations.is_empty()
        || o.site.is_some()
        || o.no_typecheck
        || (o.ui.is_some() && !matches!(framework, Framework::Laravel | Framework::Wagtail))
        || ((o.theme_primary.is_some() || o.theme_secondary.is_some() || o.theme_accent.is_some())
            && !matches!(framework, Framework::Laravel | Framework::Wagtail))
        || !o.css_variants.is_empty()
        || o.db_url.is_some()
        || (o.auth && !matches!(framework, Framework::Laravel | Framework::Wagtail))
        || (o.icons.is_some() && !matches!(framework, Framework::Laravel | Framework::Wagtail))
        || (!o.langs.is_empty() && framework == Framework::Rust)
        || !o.auth_plugins.is_empty()
        || !o.i18n.is_empty()
        || o.docker
        || o.ci;
    let laravel_set = o.starter.is_some() || o.dark || o.pest || o.frontend;
    let wagtail_set = !o.packages.is_empty() || o.no_migrate;
    let rust_set = o.kind.is_some() || o.edition.is_some() || !o.deps.is_empty();
    if astro_set && framework != Framework::Astro {
        foreign.push("astro (--pm, --template, --ts, --integration, --site, --ui, --auth, --i18n, --docker…)");
    }
    if laravel_set && framework != Framework::Laravel {
        foreign.push("laravel (--starter, --dark, --pest, --db, --frontend)");
    }
    if wagtail_set && framework != Framework::Wagtail {
        foreign.push("wagtail (--package, --no-migrate)");
    }
    if o.db.is_some()
        && !matches!(
            framework,
            Framework::Astro | Framework::Laravel | Framework::Wagtail
        )
    {
        foreign.push("astro/laravel/wagtail (--db)");
    }
    if rust_set && framework != Framework::Rust {
        foreign.push("rust (--kind, --edition, --dep)");
    }
    let smtp_set = o.smtp.is_some()
        || o.smtp_host.is_some()
        || o.smtp_port.is_some()
        || o.smtp_secure
        || o.smtp_user.is_some()
        || o.smtp_from.is_some()
        || o.smtp_from_name.is_some()
        || o.smtp_notify.is_some()
        || o.smtp_region.is_some();
    if smtp_set && framework == Framework::Rust {
        foreign.push("smtp (--smtp, --smtp-host…) : disponible pour Astro, Laravel et Wagtail");
    }
    if !foreign.is_empty() {
        bail!(
            "options propres à un autre framework que {} : {}",
            framework.id(),
            foreign.join(" ; ")
        );
    }
    let mut req = Request::new(framework, name);
    req.path = o.path.clone();
    req.force = o.force;
    req.install = !o.no_install;
    req.verify = !o.no_verify;
    req.git = !o.no_git;
    req.install_tools = o.install_tools;
    req.modules = o.module.as_ref().map(|l| {
        l.iter()
            .filter(|m| m.as_str() != "none")
            .cloned()
            .collect::<Vec<_>>()
    });
    req.smtp = smtp_from(o)?;
    req.options = match framework {
        Framework::Astro => {
            let mut a = AstroOptions::default();
            if let Some(v) =
                parse_opt("--pm", &o.pm, PackageManager::parse, "npm, pnpm, yarn, bun")?
            {
                a.package_manager = v;
            }
            if let Some(v) = parse_opt(
                "--template",
                &o.template,
                Template::parse,
                "alpharust, minimal, basics, blog",
            )? {
                a.template = v;
            }
            if let Some(v) = parse_opt(
                "--ts",
                &o.typescript,
                TsLevel::parse,
                "base, strict, strictest",
            )? {
                a.typescript = v;
            }
            a.integrations = o.integrations.clone();
            a.site = o.site.clone();
            a.typecheck = !o.no_typecheck;
            if let Some(v) = parse_opt("--ui", &o.ui, UiKit::parse, "none, starwind, css")? {
                a.ui = v;
            }
            if let Some(v) = parse_opt(
                "--db",
                &o.db,
                Db::parse,
                "none, sqlite, postgres, mysql, libsql",
            )? {
                a.database = v;
            }
            a.db_url = o.db_url.clone();
            a.auth = o.auth;
            a.icons = o.icons.clone();
            a.langs = o.langs.clone();
            a.auth_plugins = o.auth_plugins.clone();
            a.i18n = o.i18n.clone();
            a.css_variants = o.css_variants.clone();
            a.theme = theme_from(o);
            a.docker = o.docker;
            a.ci = o.ci;
            if let Some(id) = &o.preset {
                let preset = scaffold::platform::Preset::find(id).ok_or_else(|| {
                    anyhow::anyhow!(
                        "préréglage inconnu `{id}` (disponibles : {})",
                        scaffold::platform::PRESETS
                            .iter()
                            .map(|p| p.id)
                            .collect::<Vec<_>>()
                            .join(", ")
                    )
                })?;
                preset.apply(&mut a);
            }
            // `--langs` est l'option des langues pour les 3 frameworks : sans site vitrine (pas de --ui), elle
            // règle le routage i18n de la plateforme Astro (l'ancien `--i18n`, gardé comme alias déprécié).
            if !a.vitrine() && a.i18n.is_empty() && !a.langs.is_empty() {
                a.i18n = std::mem::take(&mut a.langs);
            }
            if !o.i18n.is_empty() {
                eprintln!("avertissement : --i18n est déprécié, utilisez --langs (mêmes valeurs)");
            }
            Options::Astro(a)
        }
        Framework::Laravel => {
            let mut l = LaravelOptions::default();
            if let Some(v) = parse_opt(
                "--starter",
                &o.starter,
                Starter::parse,
                "none, breeze-blade, breeze-livewire, breeze-react, breeze-vue, breeze-api",
            )? {
                l.starter = v;
            }
            if let Some(v) = parse_opt(
                "--db",
                &o.db,
                Database::parse,
                "sqlite, postgres (pgsql), mysql, mariadb, sqlsrv",
            )? {
                l.database = v;
            }
            l.dark = o.dark;
            l.pest = o.pest;
            l.frontend = o.frontend;
            (l.ui, l.starwind, l.kit) = parse_catalog_ui(&o.ui)?;
            l.theme = theme_from(o);
            l.auth = o.auth;
            l.icons = o.icons.clone();
            l.langs = o.langs.clone();
            l.validate()?;
            Options::Laravel(l)
        }
        Framework::Wagtail => {
            let (ui, starwind, kit) = parse_catalog_ui(&o.ui)?;
            let mut w = WagtailOptions {
                packages: o.packages.clone(),
                migrate: !o.no_migrate,
                ui,
                starwind,
                kit,
                theme: theme_from(o),
                auth: o.auth,
                icons: o.icons.clone(),
                langs: o.langs.clone(),
                ..Default::default()
            };
            if let Some(v) = parse_opt("--db", &o.db, WagtailDb::parse, "sqlite, postgres, mysql")?
            {
                w.database = v;
            }
            w.validate()?;
            Options::Wagtail(w)
        }
        Framework::Rust => {
            let kind = match o.kind.as_deref() {
                None | Some("bin") => CrateKind::Bin,
                Some("lib") => CrateKind::Lib,
                Some(other) => {
                    bail!("valeur invalide pour --kind : `{other}` (attendu : bin, lib)")
                }
            };
            Options::Rust(RustOptions {
                kind,
                edition: o.edition.clone(),
                deps: o.deps.clone(),
            })
        }
    };
    req.validate()?;
    Ok(req)
}

/// Aperçu (dry-run) ou exécution d'une demande. Renvoie le code de sortie.
fn run_scaffold(req: &Request, dry_run: bool, json: bool, verbose: bool) -> Result<i32> {
    let plan = scaffold::plan(req)?;
    if dry_run {
        let tools = scaffold::preflight(req);
        if json {
            emit(&format!(
                "{}\n",
                serde_json::to_string(&serde_json::json!({
                    "tools": tools,
                    "steps": plan.infos(),
                    "target": plan.target.display().to_string(),
                }))?
            ));
        } else {
            let printer = progress::Printer::new(false);
            emit(&format!(
                "Outils détectés\n{}\n{}",
                printer.tools(&tools),
                plan.preview()
            ));
        }
        let ok = scaffold::preflight_check(&tools).is_ok();
        if !ok && !json {
            emit("\n⚠ Des outils requis manquent : la génération échouerait (voir ci-dessus).\n");
        }
        return Ok(if ok { 0 } else { 1 });
    }
    let cancel = cancel_on_ctrl_c();
    // le projet n'est "partiel" que si une étape après le contrôle de la destination a démarré
    let touched = std::cell::Cell::new(false);
    let result = if json {
        scaffold::execute(
            req,
            &mut |ev: Event| {
                if matches!(&ev, Event::StepStart { index, .. } if *index > 0) {
                    touched.set(true);
                }
                if let Ok(line) = serde_json::to_string(&ev) {
                    emit(&format!("{line}\n"));
                }
            },
            &cancel,
        )
    } else {
        let mut printer = progress::Printer::new(verbose);
        scaffold::execute(
            req,
            &mut |ev: Event| {
                if matches!(&ev, Event::StepStart { index, .. } if *index > 0) {
                    touched.set(true);
                }
                printer.handle(&ev);
            },
            &cancel,
        )
    };
    match result {
        Ok(report) => {
            if !json {
                let mut out = format!("\n{}\n", report.summary());
                if let Some(l) = &report.lint {
                    out.push_str(&format!(
                        "Lint AlphaRust : {} erreur(s), {} avertissement(s), {} info(s) sur {} fichier(s)\n",
                        l.errors, l.warnings, l.infos, l.files
                    ));
                }
                out.push_str("\nSuite :\n");
                for s in &report.next_steps {
                    out.push_str(&format!("  {s}\n"));
                }
                emit(&out);
            }
            Ok(0)
        }
        Err(_) => {
            // le message a déjà été affiché par l'événement `Failed`
            if !json && touched.get() {
                eprintln!(
                    "Le projet partiel reste dans {} pour analyse (relancer avec --force pour le remplacer).",
                    plan.target.display()
                );
            }
            Ok(1)
        }
    }
}

fn doctor(framework: Option<Framework>, install: bool) -> i32 {
    let frameworks: Vec<Framework> = framework
        .map(|f| vec![f])
        .unwrap_or_else(|| Framework::ALL.to_vec());
    let printer = progress::Printer::new(false);
    let cancel = cancel_on_ctrl_c();
    let mut all_ok = true;
    for f in frameworks {
        let req = Request::new(f, "doctor");
        let mut tools = scaffold::preflight(&req);
        if install {
            for spec in scaffold::toolchain::installable(&tools) {
                emit(&format!("{} : installation automatique…\n", spec.label));
                match scaffold::toolchain::install(spec, &cancel, &mut |l| eprintln!("  {l}")) {
                    Ok(m) => emit(&format!("{m}\n")),
                    Err(e) => emit(&format!("installation impossible : {e:#}\n")),
                }
            }
            tools = scaffold::preflight(&req);
        }
        let ready = scaffold::preflight_check(&tools).is_ok();
        all_ok &= ready;
        emit(&format!(
            "{} — {} ({})\n{}\n",
            f.label(),
            if ready { "prêt" } else { "outils manquants" },
            f.official_tool(),
            printer.tools(&tools)
        ));
    }
    if all_ok {
        0
    } else if framework.is_some() {
        1
    } else {
        0
    }
}

#[derive(ValueEnum, Clone, Copy)]
enum CacheAction {
    Status,
    Clear,
}

/// Drapeau d'annulation levé par Ctrl+C. Les commandes lancées par `exec` vivent dans leur propre groupe de processus
/// (pour pouvoir tuer tout l'arbre) : le terminal ne leur envoie plus le signal, c'est donc à nous de les arrêter.
/// Un second Ctrl+C force la sortie.
fn cancel_on_ctrl_c() -> std::sync::Arc<std::sync::atomic::AtomicBool> {
    use std::sync::atomic::{AtomicBool, Ordering};
    let cancel = std::sync::Arc::new(AtomicBool::new(false));
    let flag = cancel.clone();
    tokio::spawn(async move {
        if tokio::signal::ctrl_c().await.is_ok() {
            flag.store(true, Ordering::Relaxed);
            eprintln!("\nInterruption : arrêt des commandes en cours (Ctrl+C encore pour forcer)…");
            if tokio::signal::ctrl_c().await.is_ok() {
                std::process::exit(130);
            }
        }
    });
    cancel
}

/// Écrit sur stdout ; un tube fermé (`| head`) termine proprement.
fn emit(text: &str) {
    let mut out = std::io::stdout().lock();
    if out
        .write_all(text.as_bytes())
        .and_then(|_| out.flush())
        .is_err()
    {
        std::process::exit(0);
    }
}

/// Exécute la CLI et renvoie le code de sortie.
pub async fn run() -> Result<i32> {
    let cli = Cli::parse();
    if cli.no_cache {
        std::env::set_var("ALPHARUST_NO_CACHE", "1");
    }

    match cli.command {
        Commands::Lint {
            path,
            profile,
            sarif: as_sarif,
            json,
            fail_on,
            no_gitignore,
            report_ignores,
        } => {
            let report = engine::lint_with(&path, profile.as_deref(), no_gitignore)?;
            if as_sarif {
                emit(&format!("{}\n", sarif::to_sarif(&report.violations)));
            } else if json {
                emit(&format!(
                    "{}\n",
                    serde_json::to_string_pretty(&report.violations)?
                ));
            } else {
                emit(&reporter::render(&report.violations));
                eprintln!(
                    "{} fichier(s) analysé(s), {} règle(s) actives{}",
                    report.files_scanned,
                    report.rules_used,
                    report
                        .profile
                        .as_ref()
                        .map(|p| format!(", profil {p}"))
                        .unwrap_or_default()
                );
            }
            // Angles morts : jamais silencieux (stderr, pour ne pas polluer les sorties JSON et SARIF)
            if !report.skipped.is_empty() {
                eprintln!(
                    "attention : {} fichier(s) NON analysé(s) :",
                    report.skipped.len()
                );
                for s in report.skipped.iter().take(10) {
                    eprintln!("  {} ({})", s.file, s.reason);
                }
                if report.skipped.len() > 10 {
                    eprintln!("  … et {} autre(s)", report.skipped.len() - 10);
                }
            }
            if !report.suppressed.is_empty() {
                eprintln!(
                    "{} violation(s) masquée(s) par `alpharust-ignore` (--report-ignores pour le détail)",
                    report.suppressed.len()
                );
            }
            if report_ignores {
                for v in &report.suppressed {
                    eprintln!(
                        "  ignorée : {}:{} [{}] {}",
                        v.file, v.line, v.rule_id, v.message
                    );
                }
            }
            Ok(report.exit_code(fail_on.map(Severity::as_str)))
        }
        Commands::List { profiles, checkers } => {
            let mut out = String::new();
            if profiles {
                let all = Rule::load_all()?;
                for name in Profile::list()? {
                    let p = Profile::load(&name)?;
                    out.push_str(&format!(
                        "{:<12} {:>3} règles  {}\n",
                        name,
                        p.select(all.clone()).len(),
                        p.description
                    ));
                }
            } else if checkers {
                for (name, desc) in crate::checkers::catalog() {
                    out.push_str(&format!("{name:<22} {desc}\n"));
                }
            } else {
                let rules = Rule::load_all()?;
                out.push_str(&format!("{} règles\n", rules.len()));
                for r in &rules {
                    out.push_str(&format!(
                        "  {:<44} {:<8} {:<7} {}\n",
                        r.id,
                        r.severity,
                        r.kind(),
                        r.apply
                    ));
                }
            }
            emit(&out);
            Ok(0)
        }
        Commands::CheckRules => {
            let report = validate::check_all();
            emit(&format!(
                "{} règle(s), {} profil(s), {} exemple(s) vérifiés\n",
                report.rules, report.profiles, report.examples
            ));
            if report.problems.is_empty() {
                emit("✓ Toutes les règles, exemples et profils sont valides\n");
                Ok(0)
            } else {
                for p in &report.problems {
                    emit(&format!("✗ {p}\n"));
                }
                Ok(1)
            }
        }
        Commands::New { name, framework } => {
            use std::io::IsTerminal;
            if !std::io::stdin().is_terminal() {
                bail!("`alpharust new` est interactif et nécessite un terminal : utiliser `alpharust generate <framework> <nom> [options]`");
            }
            let req = wizard::ask(name, framework.map(GeneratorKind::framework))?;
            if !wizard::confirm_plan(&req)? {
                emit("Annulé.\n");
                return Ok(0);
            }
            run_scaffold(&req, false, false, false)
        }
        Commands::Generate {
            framework,
            name,
            opts,
        } => {
            let req = request_from(framework.framework(), &name, &opts)?;
            run_scaffold(&req, opts.dry_run, opts.json, opts.verbose)
        }
        Commands::Init { name, opts } => {
            let req = request_from(Framework::Rust, &name, &opts)?;
            run_scaffold(&req, opts.dry_run, opts.json, opts.verbose)
        }
        Commands::Projects { dir, json } => {
            let root = dir.unwrap_or_else(crate::paths::sites_dir);
            Ok(projects_command(&root, json))
        }
        Commands::Run {
            project,
            task,
            dir,
            json,
            verbose,
        } => {
            let root = dir.unwrap_or_else(crate::paths::sites_dir);
            run_project_task(&root, &project, &task, json, verbose)
        }
        Commands::Presets { json } => Ok(presets_command(json)),
        Commands::Starters { json } => Ok(starters_command(json)),
        Commands::Modules { json } => Ok(modules_command(json)),
        Commands::Create {
            starter,
            name,
            force,
            install_tools,
            dry_run,
            json,
            verbose,
        } => {
            let (user, root) = (crate::paths::user_dir(), crate::paths::root());
            let Some(s) = crate::library::find_starter(&user, &root, &starter) else {
                let ids: Vec<String> = crate::library::list_starters(&user, &root)
                    .into_iter()
                    .map(|s| s.id)
                    .collect();
                bail!(
                    "starter `{starter}` introuvable (disponibles : {})",
                    ids.join(", ")
                );
            };
            let mut req = s.to_request(&name)?;
            req.force = force;
            req.install_tools |= install_tools;
            req.validate()?;
            run_scaffold(&req, dry_run, json, verbose)
        }
        Commands::Doctor { framework, install } => {
            Ok(doctor(framework.map(GeneratorKind::framework), install))
        }
        Commands::Readme { name } => {
            crate::generators::validate_name(&name)?;
            emit(&readme::generate(&name));
            Ok(0)
        }
        Commands::Docs { name } => {
            crate::generators::validate_name(&name)?;
            emit(&docs::generate(&name));
            Ok(0)
        }
        Commands::Checks { profile } => {
            let (title, rules) = match &profile {
                Some(p) => (format!("profil {p}"), Profile::load(p)?.resolve_rules()?),
                None => ("toutes les règles".to_string(), Rule::load_all()?),
            };
            emit(&checks::generate(&title, &composer::compose(rules)));
            Ok(0)
        }
        Commands::Cache { action } => {
            match action {
                CacheAction::Status => {
                    let (exists, size) = cache::status();
                    emit(&format!(
                        "cache : {} ({}) — {}\n",
                        cache::cache_file().display(),
                        if exists {
                            format!("{size} octets")
                        } else {
                            "absent".into()
                        },
                        if std::env::var_os("ALPHARUST_NO_CACHE").is_some() {
                            "désactivé"
                        } else {
                            "actif"
                        }
                    ));
                }
                CacheAction::Clear => {
                    let removed = cache::clear();
                    emit(if removed {
                        "✓ Cache supprimé\n"
                    } else {
                        "Aucun cache à supprimer\n"
                    });
                }
            }
            Ok(0)
        }
        Commands::Tui => {
            tui::run()?;
            Ok(0)
        }
        Commands::Gui { port } => {
            if !paths::rules_dir().is_dir() {
                bail!("dossier rules/ introuvable (définir ALPHARUST_HOME)");
            }
            gui::run(port).await?;
            Ok(0)
        }
    }
}

fn projects_command(root: &std::path::Path, json: bool) -> i32 {
    let list = scaffold::projects::list(root);
    if json {
        emit(&format!(
            "{}\n",
            serde_json::to_string_pretty(&list).unwrap_or_default()
        ));
        return 0;
    }
    if list.is_empty() {
        emit(&format!(
            "Aucun projet AlphaRust dans {} (créez-en un : alpharust generate astro mon-site)\n",
            root.display()
        ));
        return 0;
    }
    let mut out = format!("Projets dans {}\n\n", root.display());
    for p in &list {
        let git = p.git.as_ref().map_or(String::new(), |g| {
            format!(
                " · git {}{}",
                g.branch,
                if g.dirty { " (modifié)" } else { "" }
            )
        });
        out.push_str(&format!(
            "  {} — {}{}{}\n",
            p.name,
            p.framework.label(),
            p.package_manager
                .as_deref()
                .map_or(String::new(), |pm| format!(" · {pm}")),
            git
        ));
        out.push_str(&format!(
            "      {}\n",
            if p.installed {
                "dépendances installées"
            } else {
                "dépendances non installées"
            }
        ));
        if !p.features.is_empty() {
            out.push_str(&format!("      briques : {}\n", p.features.join(", ")));
        }
        out.push_str(&format!(
            "      tâches : {}\n",
            p.tasks.iter().map(|t| t.id).collect::<Vec<_>>().join(", ")
        ));
    }
    out.push_str("\nLancer une tâche : alpharust run <projet> <tâche>\n");
    emit(&out);
    0
}

fn run_project_task(
    root: &std::path::Path,
    project: &str,
    task: &str,
    json: bool,
    verbose: bool,
) -> Result<i32> {
    let task = scaffold::projects::Task::parse(task).ok_or_else(|| {
        anyhow::anyhow!(
            "tâche inconnue `{task}` (disponibles : {})",
            scaffold::projects::Task::ALL
                .iter()
                .map(|t| t.id())
                .collect::<Vec<_>>()
                .join(", ")
        )
    })?;
    let p = scaffold::projects::resolve(root, project)?;
    let cancel = cancel_on_ctrl_c();
    let result = if json {
        scaffold::projects::run(
            &p,
            task,
            &mut |ev: Event| {
                if let Ok(line) = serde_json::to_string(&ev) {
                    emit(&format!("{line}\n"));
                }
            },
            &cancel,
        )
    } else {
        let mut printer = progress::Printer::new(verbose || task.is_long_running());
        scaffold::projects::run(&p, task, &mut |ev: Event| printer.handle(&ev), &cancel)
    };
    match result {
        Ok(report) => {
            if !json {
                if let Some(l) = &report.lint {
                    emit(&format!(
                        "\nLint AlphaRust : {} erreur(s), {} avertissement(s), {} info(s) sur {} fichier(s)\n",
                        l.errors, l.warnings, l.infos, l.files
                    ));
                }
            }
            Ok(0)
        }
        // l'échec a déjà été affiché (événement `Failed`)
        Err(_) => Ok(1),
    }
}

fn modules_command(json: bool) -> i32 {
    if json {
        emit(&format!(
            "{}\n",
            serde_json::to_string_pretty(&crate::modules::describe()).unwrap_or_default()
        ));
        return 0;
    }
    use crate::modules::Support;
    let mark = |s: Support| match s {
        Support::Ready => "✔ prêt".to_string(),
        Support::Planned(src) => format!("… prévu (source : {src})"),
        Support::No => "—".to_string(),
    };
    let mut out = String::from(
        "Modules d'un site vitrine (alpharust generate <astro|laravel|wagtail> <nom> --ui css --module blog,faq)\n\n",
    );
    for m in crate::modules::MODULES {
        out.push_str(&format!(
            "  {:<14} {}{}\n",
            m.id,
            m.label,
            if m.core {
                "  (présent par défaut)"
            } else {
                ""
            }
        ));
        out.push_str(&format!("                 {}\n", m.description));
        for (label, s) in [
            ("Astro", m.astro),
            ("Laravel", m.laravel),
            ("Wagtail", m.wagtail),
        ] {
            out.push_str(&format!("                 {label:<8} {}\n", mark(s)));
        }
        out.push('\n');
    }
    out.push_str("`--module none` retire tous les modules ; sans `--module`, blog, services et contact sont inclus.\n");
    emit(&out);
    0
}

fn starters_command(json: bool) -> i32 {
    let list = crate::library::list_starters(&crate::paths::user_dir(), &crate::paths::root());
    if json {
        let v: Vec<_> = list.iter().map(crate::library::Starter::summary).collect();
        emit(&format!(
            "{}\n",
            serde_json::to_string_pretty(&v).unwrap_or_default()
        ));
        return 0;
    }
    let mut out = String::from("Starters (alpharust create <id> <nom>)\n\n");
    for s in &list {
        out.push_str(&format!(
            "  {:<24} {} [{}]\n",
            s.id,
            s.label,
            s.framework().map_or("?", Framework::id)
        ));
        if !s.description.is_empty() {
            out.push_str(&format!("  {:<24} {}\n", "", s.description));
        }
        out.push_str(&format!("  {:<24} origine : {}\n\n", "", s.source));
    }
    out.push_str(
        "Créez les vôtres dans la GUI (Générer un projet › Enregistrer comme starter) ou en déposant un .json dans starters/.\n",
    );
    emit(&out);
    0
}

fn presets_command(json: bool) -> i32 {
    let list = scaffold::platform::PRESETS;
    if json {
        let v: Vec<_> = list
            .iter()
            .map(|p| serde_json::json!({"id": p.id, "label": p.label, "description": p.description, "options": p.flags}))
            .collect();
        emit(&format!(
            "{}\n",
            serde_json::to_string_pretty(&v).unwrap_or_default()
        ));
        return 0;
    }
    let mut out =
        String::from("Préréglages Astro (alpharust generate astro <nom> --preset <id>)\n\n");
    for p in list {
        out.push_str(&format!("  {:<12} {}\n", p.id, p.label));
        out.push_str(&format!("               {}\n", p.description));
        out.push_str(&format!("               équivaut à : {}\n\n", p.flags));
    }
    out.push_str(
        "Les options explicites (--db, --ui, --i18n…) complètent ou remplacent le préréglage.\n",
    );
    emit(&out);
    0
}
