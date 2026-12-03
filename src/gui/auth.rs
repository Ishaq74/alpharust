//! Jeton d'accès de la GUI.
//!
//! Le serveur n'écoute que sur 127.0.0.1, mais le port est prévisible et n'importe quel processus local (ou autre
//! utilisateur de la machine) pourrait lancer des générations, donc des `npm install`. Au démarrage, un jeton
//! aléatoire est donc généré et inclus dans l'URL affichée dans le terminal : `http://127.0.0.1:3000/?token=…`.
//! La première visite le transforme en cookie `HttpOnly; SameSite=Strict`, puis redirige vers `/` : le code de la
//! page n'a rien à gérer. Les scripts peuvent aussi l'envoyer dans l'en-tête `X-AlphaRust-Token`.

use axum::http::{header, HeaderMap, Method};

pub const COOKIE: &str = "alpharust_token";
pub const HEADER: &str = "x-alpharust-token";
/// Variable d'environnement qui impose le jeton (scripts, conteneurs) au lieu d'un jeton aléatoire.
pub const ENV: &str = "ALPHARUST_GUI_TOKEN";

/// Jeton aléatoire de 32 caractères hexadécimaux (ou celui de `ALPHARUST_GUI_TOKEN`, d'au moins 16 caractères).
pub fn new_token() -> anyhow::Result<String> {
    if let Some(t) = std::env::var(ENV).ok().filter(|t| !t.is_empty()) {
        if t.len() < 16
            || !t
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        {
            anyhow::bail!("{ENV} : au moins 16 caractères parmi lettres, chiffres, `-` et `_`");
        }
        return Ok(t);
    }
    let mut buf = [0u8; 16];
    getrandom::fill(&mut buf)
        .map_err(|e| anyhow::anyhow!("aucune source d'aléa pour le jeton de la GUI : {e}"))?;
    Ok(buf.iter().map(|b| format!("{b:02x}")).collect())
}

/// Comparaison en temps constant (pas de fuite par la durée).
pub fn same(a: &str, b: &str) -> bool {
    a.len() == b.len()
        && a.bytes()
            .zip(b.bytes())
            .fold(0u8, |acc, (x, y)| acc | (x ^ y))
            == 0
}

/// Jeton présenté par la requête : en-tête dédié, sinon cookie.
pub fn presented(headers: &HeaderMap) -> Option<String> {
    if let Some(v) = headers.get(HEADER).and_then(|v| v.to_str().ok()) {
        return Some(v.to_string());
    }
    let cookies = headers.get(header::COOKIE)?.to_str().ok()?;
    cookies
        .split(';')
        .filter_map(|c| c.trim().strip_prefix(COOKIE)?.strip_prefix('='))
        .map(str::to_string)
        .next()
}

/// Jeton de l'URL d'ouverture (`/?token=…`), seulement pour un `GET /`.
pub fn from_query(method: &Method, path: &str, query: Option<&str>) -> Option<String> {
    if method != Method::GET || path != "/" {
        return None;
    }
    query?
        .split('&')
        .find_map(|kv| kv.strip_prefix("token="))
        .map(str::to_string)
}

pub fn cookie_header(token: &str) -> String {
    format!("{COOKIE}={token}; Path=/; HttpOnly; SameSite=Strict")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_are_random_and_compared_exactly() {
        let a = new_token().unwrap();
        let b = new_token().unwrap();
        assert_eq!(a.len(), 32);
        assert_ne!(a, b);
        assert!(same(&a, &a) && !same(&a, &b) && !same(&a, "short"));
    }

    #[test]
    fn token_is_read_from_header_cookie_or_query() {
        let mut h = HeaderMap::new();
        assert_eq!(presented(&h), None);
        h.insert(
            header::COOKIE,
            "a=1; alpharust_token=abc; b=2".parse().unwrap(),
        );
        assert_eq!(presented(&h).as_deref(), Some("abc"));
        h.insert(HEADER, "zzz".parse().unwrap());
        assert_eq!(presented(&h).as_deref(), Some("zzz"));
        assert_eq!(
            from_query(&Method::GET, "/", Some("x=1&token=abc")).as_deref(),
            Some("abc")
        );
        assert_eq!(
            from_query(&Method::GET, "/api/meta", Some("token=abc")),
            None
        );
        assert_eq!(from_query(&Method::POST, "/", Some("token=abc")), None);
    }
}
