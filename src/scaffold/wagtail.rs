//! Wagtail : venv + `pip install wagtail` + `wagtail start` officiel, puis couche AlphaRust.

use super::exec::{Cmd, Cwd};
use super::tools::{self, ToolStatus};
use super::{DesignTarget, Internal, Phase, Request, Step};
use crate::generators::Vars;
use anyhow::{bail, Result};
use serde::{Deserialize, Serialize};

/// Moteurs officiels de Django : SQLite, PostgreSQL (`django.db.backends.postgresql`) et MySQL.
/// Oracle (`django.db.backends.oracle`) n'est pas proposé : le client est lourd et rarement utile en dev.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum WagtailDb {
    #[default]
    Sqlite,
    Postgres,
    Mysql,
}

impl WagtailDb {
    pub const ALL: [WagtailDb; 3] = [WagtailDb::Sqlite, WagtailDb::Postgres, WagtailDb::Mysql];
    pub fn id(self) -> &'static str {
        match self {
            WagtailDb::Sqlite => "sqlite",
            WagtailDb::Postgres => "postgres",
            WagtailDb::Mysql => "mysql",
        }
    }
    pub fn parse(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "pg" | "pgsql" | "postgresql" => Some(WagtailDb::Postgres),
            "mariadb" => Some(WagtailDb::Mysql),
            other => Self::ALL.into_iter().find(|d| d.id() == other),
        }
    }
    /// Paquet pip officiel du pilote, borné à sa série majeure (vide pour SQLite, déjà dans la bibliothèque standard).
    pub fn pip_package(self) -> Option<&'static str> {
        match self {
            WagtailDb::Sqlite => None,
            WagtailDb::Postgres => Some("psycopg[binary]>=3.2,<4"),
            WagtailDb::Mysql => Some("mysqlclient>=2.2,<3"),
        }
    }
    pub fn engine(self) -> &'static str {
        match self {
            WagtailDb::Sqlite => "django.db.backends.sqlite3",
            WagtailDb::Postgres => "django.db.backends.postgresql",
            WagtailDb::Mysql => "django.db.backends.mysql",
        }
    }
}

/// Nom d'un paquet pip sans extras ni contrainte de version (`psycopg[binary]>=3.2,<4` → `psycopg`).
fn pip_name(spec: &str) -> &str {
    spec.split(['[', '=', '<', '>', '~', '!'])
        .next()
        .unwrap_or(spec)
        .trim()
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WagtailOptions {
    /// Paquets pip supplémentaires (ex. `psycopg[binary]`, `django-debug-toolbar`).
    pub packages: Vec<String>,
    /// Base de données Django (`--db sqlite|postgres|mysql`).
    pub database: WagtailDb,
    /// `manage.py migrate` après la création.
    pub migrate: bool,
    /// Catalogue de composants du design kit partagé (application Django `ds`, balises `{% ds_… %}`, `/components/`).
    pub ui: bool,
    /// Kit Tailwind + Starwind (`--ui starwind`), compilé par la CLI autonome de Tailwind.
    pub starwind: bool,
    /// Catalogue de composants (`--ui css|starwind`). `--ui none` : site sans kit (vous apportez vos styles).
    pub kit: bool,
    /// Palette de marque (exige `ui`) : même `themes/theme.css` qu'Astro, donc même rendu.
    pub theme: Option<super::theme::ThemeColors>,
    /// Comptes du site (exige `ui`) : authentification Django, pages connexion / inscription / compte du site.
    pub auth: bool,
    /// Jeu d'icônes Iconify du site (`--icons`, MDI par défaut ; drapeaux Circle Flags).
    pub icons: Option<String>,
    /// Langues du site vitrine (`--langs`, vide = fr,en) : internationalisation de Wagtail.
    pub langs: Vec<String>,
}

impl Default for WagtailOptions {
    fn default() -> Self {
        Self {
            packages: vec![],
            database: WagtailDb::Sqlite,
            migrate: true,
            ui: false,
            starwind: false,
            kit: true,
            theme: None,
            auth: false,
            icons: None,
            langs: vec![],
        }
    }
}

/// Un nom de paquet pip : lettres, chiffres, `-_.`, extras `[x]` et contraintes simples.
pub fn valid_pip_spec(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 80
        && !s.starts_with('-')
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || "-_.[],<>=~!".contains(c))
}

impl WagtailOptions {
    pub fn validate(&self) -> Result<()> {
        for p in &self.packages {
            if !valid_pip_spec(p) {
                bail!("paquet pip invalide : `{p}`");
            }
        }
        if (self.auth || self.icons.is_some() || !self.langs.is_empty()) && !self.ui {
            bail!("--auth, --icons et --langs s'appliquent au site vitrine : ajoutez --ui none, --ui css ou --ui starwind");
        }
        super::site::validate(&self.langs)?;
        if let Some(set) = &self.icons {
            if !super::internal::valid_icon_set(set) {
                bail!(
                    "--icons : nom de jeu Iconify invalide `{set}` (ex. mdi, lucide, tabler, ph)"
                );
            }
        }
        if self.theme.is_some() && !self.ui {
            bail!("--theme-* s'applique au site vitrine : ajoutez --ui none, --ui css ou --ui starwind");
        }
        if let Some(t) = &self.theme {
            t.validate()?;
        }
        Ok(())
    }
}

fn python() -> &'static str {
    if tools::which("python3").is_some() || tools::which("python").is_none() {
        "python3"
    } else {
        "python"
    }
}

fn venv_bin(name: &str) -> String {
    if cfg!(windows) {
        format!("./.venv/Scripts/{name}")
    } else {
        format!("./.venv/bin/{name}")
    }
}

pub fn tools(_req: &Request, _o: &WagtailOptions) -> Vec<ToolStatus> {
    let mut v = vec![tools::detect(&tools::PYTHON, true)];
    if let Some(py) = tools::PYTHON.programs.iter().find_map(|p| tools::which(p)) {
        let ok = tools::python_venv_available(&py);
        v.push(ToolStatus {
            id: "venv".into(),
            label: "python -m venv (venv + ensurepip)".into(),
            required: true,
            found: true,
            path: None,
            via: None,
            version: Some(if ok {
                "disponible".into()
            } else {
                "indisponible".into()
            }),
            min: None,
            ok,
            hint: "Installer le module venv : `apt install python3-venv` (Debian/Ubuntu)".into(),
        });
    }
    v
}

pub fn steps(req: &Request, o: &WagtailOptions) -> Vec<Step> {
    let vars = Vars::new(&req.name).expect("nom validé");
    let py = venv_bin("python");
    let mut steps = vec![
        Step::internal(
            "prepare",
            Phase::Prepare,
            "Contrôle de la destination",
            Internal::Prepare,
        ),
        Step::internal(
            "mkdir",
            Phase::Prepare,
            "Créer le dossier du projet",
            Internal::Mkdir,
        ),
        Step::run(
            "venv",
            Phase::Scaffold,
            "Créer l'environnement virtuel (python -m venv .venv)",
            Cmd::new(python(), &["-m", "venv", ".venv"], Cwd::Project),
        ),
    ];
    let mut pip = vec![
        "-m".to_string(),
        "pip".into(),
        "install".into(),
        super::pins::WAGTAIL_PIP.into(),
    ];
    if let Some(drv) = o.database.pip_package() {
        if !o.packages.iter().any(|p| p.starts_with(pip_name(drv))) {
            pip.push(drv.to_string());
        }
    }
    pip.extend(o.packages.iter().cloned());
    steps.push(Step::run(
        "pip-wagtail",
        Phase::Install,
        "Installer Wagtail (pip install \"wagtail>=8.1,<8.2\")",
        Cmd::owned(&py, pip, Cwd::Project),
    ));
    steps.push(Step::run(
        "start",
        Phase::Scaffold,
        &format!("Créer le projet avec wagtail start {}", vars.pkg),
        Cmd::owned(
            &venv_bin("wagtail"),
            vec!["start".into(), vars.pkg.clone(), ".".into()],
            Cwd::Project,
        ),
    ));
    let mut req_pkgs = o.packages.clone();
    if let Some(drv) = o.database.pip_package() {
        if !req_pkgs.iter().any(|p| p.starts_with(pip_name(drv))) {
            req_pkgs.push(drv.to_string());
        }
    }
    if !req_pkgs.is_empty() {
        steps.push(Step::internal(
            "requirements",
            Phase::Configure,
            "Ajouter les paquets supplémentaires à requirements.txt",
            Internal::Requirements(req_pkgs),
        ));
    }
    steps.push(Step::run(
        "pip-requirements",
        Phase::Install,
        "Installer requirements.txt",
        Cmd::new(
            &py,
            &["-m", "pip", "install", "-r", "requirements.txt"],
            Cwd::Project,
        ),
    ));
    steps.push(Step::internal(
        "layer",
        Phase::Layer,
        "Ajouter les fichiers AlphaRust (réglages qualité, documentation, tests)",
        Internal::Layer(if o.ui {
            let mut v = vec!["common", "wagtail"];
            if o.kit {
                v.extend(["ui-django", "wagtail-ds"]);
            }
            v.push("site-wagtail");
            if o.starwind {
                v.push("wagtail-starwind");
            }
            v
        } else {
            vec!["common", "wagtail"]
        }),
    ));
    if o.ui && o.kit {
        steps.push(Step::internal(
            "design-kit",
            Phase::Layer,
            "Copier le design kit (ds/static/ds)",
            Internal::DesignKit(DesignTarget::Wagtail),
        ));
        steps.push(Step::internal(
            "design-wire",
            Phase::Configure,
            "Brancher l'application ds (INSTALLED_APPS, /components/, feuille et script du kit)",
            Internal::WagtailDesign(o.starwind, super::site::codes(&o.langs)),
        ));
        if !o.starwind {
            steps.push(Step::run(
                "ds-bundle",
                Phase::Configure,
                "Regrouper le kit CSS en une feuille (manage.py ds_bundle → ds/static/ds/css/ds.bundle.css)",
                Cmd::new(&py, &["manage.py", "ds_bundle"], Cwd::Project),
            ));
        }
    }
    if o.ui {
        if let Some(set) = o.icons.as_ref().filter(|s| s.as_str() != "mdi") {
            steps.push(super::site_icons_step(set));
        }
        // Avant la compilation Tailwind : input.css importe themes/theme.css, et la CLI
        // autonome fige la feuille (contrairement à Vite côté Laravel, qui lit le thème au build).
        if let Some(t) = &o.theme {
            steps.push(Step::internal(
                "theme",
                Phase::Layer,
                "Écrire la palette de marque (thème du site, contrôle WCAG)",
                Internal::DesignTheme(t.clone(), DesignTarget::Wagtail),
            ));
        }
    }
    if o.ui && o.kit && o.starwind {
        steps.push(Step::internal(
            "tailwind",
            Phase::Install,
            "Compiler le kit Starwind (CLI autonome Tailwind : tailwind/input.css → static/css/tailwind.css)",
            Internal::TailwindStandalone,
        ));
    }
    if o.ui {
        steps.push(Step::internal(
            "compilemessages",
            Phase::Configure,
            "Compiler les traductions du site (layout/locale/<langue>/LC_MESSAGES/django.po -> django.mo)",
            Internal::CompileMessages,
        ));
    }
    steps.push(Step::internal(
        "db-env",
        Phase::Configure,
        &format!("Base de données : {} (.env et settings)", o.database.id()),
        Internal::WagtailEnv(o.database),
    ));
    if o.ui {
        // Migrations des applications du site (layout, site_settings, flex, service, blog, contact, home) :
        // générées par Django pour la version de Wagtail installée.
        steps.push(Step::run(
            "makemigrations",
            Phase::Configure,
            "Créer les migrations du site (manage.py makemigrations)",
            Cmd::new(
                &py,
                &["manage.py", "makemigrations", "--no-input"],
                Cwd::Project,
            ),
        ));
    }
    if o.migrate {
        let mig = Step::run(
            "migrate",
            Phase::Configure,
            "Migrer la base (manage.py migrate)",
            Cmd::new(&py, &["manage.py", "migrate", "--no-input"], Cwd::Project),
        );
        steps.push(if o.database == WagtailDb::Sqlite {
            mig
        } else {
            mig.soft()
        });
        if o.ui {
            let seed = Step::run(
                "seed-site",
                Phase::Configure,
                "Créer les pages, menus et réglages du site (manage.py seed_site)",
                Cmd::new(&py, &["manage.py", "seed_site"], Cwd::Project),
            );
            steps.push(if o.database == WagtailDb::Sqlite {
                seed
            } else {
                seed.soft()
            });
        }
    }
    steps.push(Step::internal(
        "freeze",
        Phase::Configure,
        "Figer les versions installées (requirements-lock.txt)",
        Internal::Freeze,
    ));
    steps.push(Step::internal(
        "smtp-env",
        Phase::Configure,
        "Configurer le courrier SMTP (.env)",
        Internal::SmtpEnv,
    ));
    steps.push(Step::internal(
        "manifest",
        Phase::Configure,
        "Écrire le manifeste du projet",
        Internal::WriteManifest,
    ));
    if req.verify {
        steps.push(Step::run(
            "check",
            Phase::Verify,
            "Contrôles Django (manage.py check)",
            Cmd::new(&py, &["manage.py", "check"], Cwd::Project),
        ));
        steps.push(Step::run(
            "migrations",
            Phase::Verify,
            "Migrations à jour (makemigrations --check)",
            Cmd::new(
                &py,
                &["manage.py", "makemigrations", "--check", "--dry-run"],
                Cwd::Project,
            ),
        ));
        steps.push(Step::run(
            "test",
            Phase::Verify,
            "Lancer les tests (manage.py test)",
            Cmd::new(&py, &["manage.py", "test"], Cwd::Project),
        ));
        steps.push(
            Step::internal(
                "lint",
                Phase::Verify,
                "Lint AlphaRust du projet généré",
                Internal::Lint,
            )
            .soft(),
        );
    }
    if req.git {
        steps.push(
            Step::internal(
                "git",
                Phase::Finish,
                "Dépôt Git et commit initial",
                Internal::GitInit,
            )
            .soft(),
        );
    }
    steps
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scaffold::{Action, Framework, Options};

    #[test]
    fn plan_uses_wagtail_start_in_a_venv() {
        let r = Request::new(Framework::Wagtail, "Mon-CMS");
        let o = WagtailOptions::default();
        let s = steps(&r, &o);
        let ids: Vec<&str> = s.iter().map(|s| s.id).collect();
        assert_eq!(
            ids,
            [
                "prepare",
                "mkdir",
                "venv",
                "pip-wagtail",
                "start",
                "pip-requirements",
                "layer",
                "db-env",
                "migrate",
                "freeze",
                "smtp-env",
                "manifest",
                "check",
                "migrations",
                "test",
                "lint",
                "git"
            ]
        );
        let start = s.iter().find(|s| s.id == "start").unwrap();
        match &start.action {
            Action::Run(c) => {
                assert!(c.program.ends_with("wagtail"));
                assert_eq!(c.args, ["start", "mon_cms", "."]);
            }
            _ => panic!(),
        }
    }

    #[test]
    fn extra_packages_are_validated_and_installed() {
        assert!(valid_pip_spec("psycopg[binary]"));
        assert!(valid_pip_spec("django>=5"));
        for bad in ["", "-r evil.txt", "a b", "x;rm -rf /", "$(id)", "../x"] {
            assert!(!valid_pip_spec(bad), "{bad}");
        }
        let o = WagtailOptions {
            packages: vec!["psycopg[binary]".into()],
            migrate: false,
            ..Default::default()
        };
        let mut r = Request::new(Framework::Wagtail, "x");
        r.options = Options::Wagtail(o.clone());
        let s = steps(&r, &o);
        assert!(s.iter().any(|s| s.id == "requirements"));
        assert!(!s.iter().any(|s| s.id == "migrate"));
        let pip = s.iter().find(|s| s.id == "pip-wagtail").unwrap();
        match &pip.action {
            Action::Run(c) => assert!(c.args.contains(&"psycopg[binary]".to_string())),
            _ => panic!(),
        }
    }

    #[test]
    fn starwind_kit_is_compiled_by_the_tailwind_standalone_cli() {
        let o = WagtailOptions {
            ui: true,
            starwind: true,
            theme: Some(crate::scaffold::theme::ThemeColors::default()),
            ..Default::default()
        };
        let mut r = Request::new(Framework::Wagtail, "x");
        r.options = Options::Wagtail(o.clone());
        let s = steps(&r, &o);
        let layer = s.iter().find(|s| s.id == "layer").unwrap();
        assert!(
            matches!(&layer.action, Action::Do(Internal::Layer(v)) if v.contains(&"wagtail-starwind"))
        );
        assert!(s
            .iter()
            .any(|s| matches!(s.action, Action::Do(Internal::WagtailDesign(true, _)))));
        let tw = s
            .iter()
            .position(|s| s.id == "tailwind")
            .expect("étape CLI Tailwind");
        let theme = s.iter().position(|s| s.id == "theme").expect("étape thème");
        assert!(tw > s.iter().position(|s| s.id == "design-kit").unwrap());
        assert!(
            tw > theme,
            "la palette doit être écrite avant la compilation Tailwind"
        );
        let css = WagtailOptions {
            ui: true,
            ..Default::default()
        };
        assert!(!steps(&r, &css).iter().any(|s| s.id == "tailwind"));
    }

    #[test]
    fn auth_and_icons_need_the_site() {
        assert!(WagtailOptions {
            auth: true,
            ..Default::default()
        }
        .validate()
        .is_err());
        assert!(WagtailOptions {
            ui: true,
            icons: Some("Bad Set".into()),
            ..Default::default()
        }
        .validate()
        .is_err());
        let o = WagtailOptions {
            ui: true,
            auth: true,
            icons: Some("tabler".into()),
            ..Default::default()
        };
        assert!(o.validate().is_ok());
        let r = Request::new(Framework::Wagtail, "x");
        assert!(steps(&r, &o)
            .iter()
            .any(|s| matches!(&s.action, Action::Do(Internal::SiteIcons(set)) if set == "tabler")));
    }

    #[test]
    fn install_is_mandatory() {
        let mut r = Request::new(Framework::Wagtail, "x");
        r.install = false;
        assert!(r.validate().is_err());
    }
}
