//! Globs (moteur `globset`, motifs compilés une fois par fil d'exécution).
//!
//! * `?`  : un caractère (hors `/`)
//! * `*`  : n'importe quelle suite de caractères hors `/`
//! * `**` : n'importe quelle suite, `/` compris ; `**/` peut aussi correspondre à « rien »
//! * `[abc]`, `[a-z]`, `{a,b}` : classes et alternatives
//!
//! Le mode « lâche » ([`glob_match_loose`]) fait traverser les `/` à `*`
//! (utilisé par les profils : `domains/database/*` couvre aussi les sous-dossiers).
//! Un motif invalide ne correspond qu'à lui-même (jamais d'erreur à l'exécution).

use globset::{GlobBuilder, GlobMatcher};
use std::cell::RefCell;
use std::collections::HashMap;

type Cache = HashMap<String, Option<GlobMatcher>>;

thread_local! {
    /// Un cache pour le mode strict, un pour le mode lâche.
    static CACHES: RefCell<[Cache; 2]> = RefCell::new([Cache::new(), Cache::new()]);
}

pub fn glob_match(pattern: &str, text: &str) -> bool {
    matches(pattern, text, false)
}

pub fn glob_match_loose(pattern: &str, text: &str) -> bool {
    matches(pattern, text, true)
}

fn compile(pattern: &str, loose: bool) -> Option<GlobMatcher> {
    GlobBuilder::new(pattern)
        .literal_separator(!loose)
        .backslash_escape(false)
        .build()
        .ok()
        .map(|g| g.compile_matcher())
}

fn matches(pattern: &str, text: &str, loose: bool) -> bool {
    CACHES.with(|caches| {
        let mut caches = caches.borrow_mut();
        let cache = &mut caches[usize::from(loose)];
        if !cache.contains_key(pattern) {
            cache.insert(pattern.to_string(), compile(pattern, loose));
        }
        match &cache[pattern] {
            Some(m) => m.is_match(text),
            None => pattern == text,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn star_does_not_cross_slash() {
        assert!(glob_match("*.rs", "main.rs"));
        assert!(!glob_match("*.rs", "src/main.rs"));
        assert!(glob_match("src/*.rs", "src/main.rs"));
    }

    #[test]
    fn double_star_crosses_slash() {
        assert!(glob_match("**/*.rs", "src/a/b.rs"));
        assert!(glob_match("**/*.rs", "b.rs"));
        assert!(glob_match("rules/**", "rules/core/no-eval.md"));
        assert!(!glob_match("rules/**", "src/rules.rs"));
    }

    #[test]
    fn question_mark() {
        assert!(glob_match("a?c", "abc"));
        assert!(!glob_match("a?c", "a/c"));
    }

    #[test]
    fn classes_and_alternatives() {
        assert!(glob_match("*.{js,ts}", "a.ts"));
        assert!(!glob_match("*.{js,ts}", "a.rs"));
        assert!(glob_match("v[0-9].md", "v3.md"));
    }

    #[test]
    fn loose_mode_for_profiles() {
        assert!(glob_match_loose(
            "domains/database/*",
            "domains/database/mysql/ssl-required"
        ));
        assert!(glob_match_loose("core/*", "core/no-eval"));
        assert!(!glob_match_loose("core/*", "languages/core/x"));
        assert!(glob_match_loose("core/no-eval", "core/no-eval"));
    }

    #[test]
    fn many_stars_do_not_blow_up() {
        let text = "a".repeat(60);
        assert!(!glob_match("*a*a*a*a*a*a*a*a*a*b", &text));
    }

    #[test]
    fn invalid_pattern_matches_only_itself() {
        assert!(!glob_match("[", "x"));
        assert!(glob_match("[", "["));
    }
}
