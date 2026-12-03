//! Vue « code » d'un fichier pour les règles à `scope: code` : les commentaires sont remplacés par des espaces,
//! les chaînes de caractères sont conservées (une URL dans une chaîne reste visible, pas dans un commentaire).
//!
//! L'analyse est volontairement légère (une passe, sans grammaire complète) : commentaires de ligne et de bloc
//! (ces derniers sur plusieurs lignes), guillemets simples, doubles et accents graves sur une seule ligne.
//! Un langage sans syntaxe connue renvoie `None` : la règle regarde alors tout le texte.

struct Style {
    line: &'static [&'static str],
    block: &'static [(&'static str, &'static str)],
    quotes: &'static [char],
    /// `#` ne commence un commentaire qu'en début de ligne ou après un espace (shell, YAML, TOML…).
    hash_after_space: bool,
}

const BLOCK_C: &[(&str, &str)] = &[("/*", "*/")];
const BLOCK_C_HTML: &[(&str, &str)] = &[("/*", "*/"), ("<!--", "-->")];
const BLOCK_HTML: &[(&str, &str)] = &[("<!--", "-->")];
const BLOCK_PS: &[(&str, &str)] = &[("<#", "#>")];

static RUST: Style = Style {
    line: &["//"],
    block: BLOCK_C,
    quotes: &['"'],
    hash_after_space: false,
};
static C_LIKE: Style = Style {
    line: &["//"],
    block: BLOCK_C,
    quotes: &['"', '\'', '`'],
    hash_after_space: false,
};
static WEB_TEMPLATE: Style = Style {
    line: &["//"],
    block: BLOCK_C_HTML,
    quotes: &['"', '\'', '`'],
    hash_after_space: false,
};
static CSS: Style = Style {
    line: &[],
    block: BLOCK_C,
    quotes: &['"', '\''],
    hash_after_space: false,
};
static SCSS: Style = Style {
    line: &["//"],
    block: BLOCK_C,
    quotes: &['"', '\''],
    hash_after_space: false,
};
static PHP: Style = Style {
    line: &["//", "#"],
    block: BLOCK_C,
    quotes: &['"', '\''],
    hash_after_space: false,
};
static PYTHON: Style = Style {
    line: &["#"],
    block: &[],
    quotes: &['"', '\''],
    hash_after_space: false,
};
static HASH: Style = Style {
    line: &["#"],
    block: &[],
    quotes: &['"', '\''],
    hash_after_space: true,
};
static POWERSHELL: Style = Style {
    line: &["#"],
    block: BLOCK_PS,
    quotes: &['"', '\''],
    hash_after_space: true,
};
static SQL: Style = Style {
    line: &["--"],
    block: BLOCK_C,
    quotes: &['\''],
    hash_after_space: false,
};
static MARKUP: Style = Style {
    line: &[],
    block: BLOCK_HTML,
    quotes: &[],
    hash_after_space: false,
};

fn style(ext: &str) -> Option<&'static Style> {
    Some(match ext {
        "rs" => &RUST,
        "js" | "mjs" | "cjs" | "jsx" | "ts" | "tsx" | "java" | "kt" | "go" | "c" | "h" | "cpp"
        | "hpp" | "cs" | "swift" | "scala" | "dart" => &C_LIKE,
        "astro" | "vue" | "svelte" => &WEB_TEMPLATE,
        "css" => &CSS,
        "scss" | "less" => &SCSS,
        "php" | "phtml" => &PHP,
        "py" => &PYTHON,
        "sh" | "bash" | "zsh" | "yml" | "yaml" | "toml" | "env" | "rb" | "conf" => &HASH,
        "ps1" | "psm1" | "psd1" => &POWERSHELL,
        "sql" => &SQL,
        "html" | "htm" | "xml" | "md" | "markdown" | "mdx" => &MARKUP,
        _ => return None,
    })
}

/// Les lignes du fichier sans leurs commentaires ; `None` si l'extension n'a pas de syntaxe connue.
pub fn code_lines(ext: &str, content: &str) -> Option<Vec<String>> {
    let st = style(ext)?;
    let mut block_end: Option<&'static str> = None;
    Some(
        content
            .lines()
            .map(|line| strip_line(st, line, &mut block_end))
            .collect(),
    )
}

fn push_blank(out: &mut String, text: &str) {
    out.extend(text.chars().map(|_| ' '));
}

fn strip_line(st: &Style, line: &str, block_end: &mut Option<&'static str>) -> String {
    let mut out = String::with_capacity(line.len());
    let mut quote: Option<char> = None;
    let mut i = 0;
    while i < line.len() {
        let rest = &line[i..];
        if let Some(end) = *block_end {
            if let Some(p) = rest.find(end) {
                push_blank(&mut out, &rest[..p + end.len()]);
                i += p + end.len();
                *block_end = None;
            } else {
                push_blank(&mut out, rest);
                break;
            }
            continue;
        }
        let Some(c) = rest.chars().next() else { break };
        if let Some(q) = quote {
            out.push(c);
            i += c.len_utf8();
            if c == '\\' {
                if let Some(next) = line[i..].chars().next() {
                    out.push(next);
                    i += next.len_utf8();
                }
            } else if c == q {
                quote = None;
            }
            continue;
        }
        if st.quotes.contains(&c) {
            quote = Some(c);
            out.push(c);
            i += c.len_utf8();
            continue;
        }
        if let Some(&(start, end)) = st.block.iter().find(|(s, _)| rest.starts_with(s)) {
            *block_end = Some(end);
            push_blank(&mut out, start);
            i += start.len();
            continue;
        }
        let comment = st.line.iter().any(|p| {
            rest.starts_with(p)
                && (*p != "#"
                    || !st.hash_after_space
                    || out.is_empty()
                    || out.ends_with(char::is_whitespace))
        });
        if comment {
            break;
        }
        out.push(c);
        i += c.len_utf8();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::code_lines;

    fn one(ext: &str, line: &str) -> String {
        code_lines(ext, line).unwrap().remove(0)
    }

    #[test]
    fn line_comments_are_removed_but_strings_stay() {
        assert_eq!(
            one("js", "run(); // note : voir la doc").trim_end(),
            "run();"
        );
        assert!(one("js", "const u = \"a//b\"; // x").contains("a//b"));
        assert_eq!(one("py", "x = 1  # danger(y)").trim_end(), "x = 1");
        assert!(one("py", "x = '#danger(y)'").contains("danger"));
    }

    #[test]
    fn block_comments_span_lines() {
        let out = code_lines("rs", "a /* danger(\nstill */ b\nc").unwrap();
        assert!(!out[0].contains("danger"));
        assert!(out[1].contains('b') && !out[1].contains("still"));
        assert_eq!(out[2], "c");
    }

    #[test]
    fn hash_needs_space_in_yaml_and_shell() {
        assert!(one("yml", "url: a#b").contains("a#b"));
        assert_eq!(one("yml", "k: v # note").trim_end(), "k: v");
    }

    #[test]
    fn html_comments_and_unknown_extensions() {
        assert!(!one("html", "<p>x</p><!-- danger( -->").contains("danger"));
        assert!(code_lines("txt", "x").is_none());
    }
}
