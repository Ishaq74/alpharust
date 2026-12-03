---
name: php-no-eval
apply: "php"
severity: error
scope: code
pattern: "(?:^|[^.\\w$>:])eval\\s*\\("
examples:
  bad:
    - "eval($_GET[\"code\"]);"
  good:
    - "$x = evaluate($y);"
    - "$twig->eval($tpl);"
---

# Interdiction d’eval en PHP

`eval()` est interdit. Utiliser des alternatives sûres (templates, configuration, etc.).
