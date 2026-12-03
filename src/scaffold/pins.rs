//! Versions épinglées des outils officiels lancés par les générateurs.
//!
//! Aucune commande ne tire `@latest` : les outils lancés (`create-astro`, `starwind`, la CLI Better Auth) sont à
//! la version exacte, les dépendances du projet généré (npm, pip, Composer) à une série majeure bornée
//! ([`NPM_RANGES`], `psycopg`/`mysqlclient` dans `wagtail.rs`, [`LARAVEL_SERIES`]). Une nouvelle série n'entre
//! qu'après passage de la CI (mettre à jour ici, puis `cargo test` et le job e2e).
//! Vérification : `npm view create-astro version`, `npm view starwind version`, `npm view auth version`,
//! https://pypi.org/project/wagtail/ (alpharust-ignore: no-hardcoded-urls ; même série que le `requirements.txt` de `wagtail start`).

/// `npm create astro@<version>` (paquet `create-astro`).
pub const CREATE_ASTRO: &str = "5.3.2";
/// CLI Starwind UI (`starwind init`).
pub const STARWIND_CLI: &str = "3.6.0";
/// CLI Better Auth (`auth generate`), même série que la bibliothèque `better-auth` 1.7 installée.
pub const BETTER_AUTH_CLI: &str = "1.7.28";
/// Spécification pip de Wagtail (série 8.1, correctifs de sécurité compris).
pub const WAGTAIL_PIP: &str = "wagtail>=8.1,<8.2";
/// Série du squelette `composer create-project laravel/laravel` (une nouvelle majeure n'entre qu'ici, après la CI réelle).
pub const LARAVEL_SERIES: &str = "^13.0";

/// `create-astro` épinglé, au format `astro@<version>` attendu par `npm|pnpm|bun create`.
pub fn create_astro() -> String {
    format!("astro@{CREATE_ASTRO}")
}

/// Séries (plages semver) des dépendances npm de la plateforme Astro. Elles ne sont pas figées à la version
/// exacte : le `package-lock.json` du projet généré le fait, et les correctifs de sécurité passent. Mais une
/// nouvelle série majeure (ou, pour `0.x`, mineure) n'entre qu'ici, après un passage vert de la CI réelle.
pub const NPM_RANGES: &[(&str, &str)] = &[
    ("better-auth", "^1.7"),
    ("drizzle-orm", "^0.45"),
    ("drizzle-kit", "^0.31"),
    ("nodemailer", "^10"),
    ("@types/nodemailer", "^8"),
    ("mysql2", "^3"),
    ("@libsql/client", "^0.18"),
    ("pg", "^8"),
    ("@types/pg", "^8"),
    ("better-sqlite3", "^13"),
    ("@types/better-sqlite3", "^9"),
    ("vitest", "^5"),
    ("dotenv", "^18"),
];

/// Spécification npm d'un paquet : `nom@série` s'il est suivi ci-dessus, sinon le nom tel quel
/// (une version déjà donnée, `typescript@^6` par exemple, est conservée).
pub fn npm_spec(name: &str) -> String {
    match NPM_RANGES.iter().find(|(n, _)| *n == name) {
        Some((n, range)) => format!("{n}@{range}"),
        None => name.to_string(),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn no_floating_tags() {
        for v in [
            super::CREATE_ASTRO,
            super::STARWIND_CLI,
            super::BETTER_AUTH_CLI,
        ] {
            assert!(
                v.split('.').count() == 3 && v.split('.').all(|p| p.parse::<u32>().is_ok()),
                "{v}"
            );
        }
        assert_eq!(super::create_astro(), "astro@5.3.2");
    }

    #[test]
    fn npm_ranges_are_bounded_series_not_floating_tags() {
        for (name, range) in super::NPM_RANGES {
            assert!(range.starts_with('^') && range[1..].chars().next().unwrap().is_ascii_digit());
            assert!(!range.contains("latest") && !range.contains('*'), "{name}");
        }
        assert_eq!(super::npm_spec("drizzle-orm"), "drizzle-orm@^0.45");
        assert_eq!(super::npm_spec("astro-icon"), "astro-icon");
        assert_eq!(super::npm_spec("typescript@^6"), "typescript@^6");
    }
}
