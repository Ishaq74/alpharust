---
name: no-eval
apply: "*"
severity: error
scope: code
pattern: "(?:^|[^.\\w$>:])eval\\s*\\(|\\b(?:window|globalThis|self)\\.eval\\s*\\("
examples:
  bad:
    - "eval(code)"
    - "x = eval (\"1+1\")"
    - "window.eval(code)"
  good:
    - "evaluate(x)"
    - "retrieval(y)"
    - "model.eval()"
    - "redis.eval(script)"
---

# Interdiction d’eval / évaluation dynamique

Aucun appel à `eval(`. Les méthodes nommées `eval` d'un objet (`model.eval()`, `redis.eval(…)`) ne sont pas
concernées, ni les commentaires (`scope: code`). Les équivalents propres à un langage ont leur règle : `exec` en Python,
`Invoke-Expression` en PowerShell (dossier `languages/`), `create_function` et `preg_replace` avec `/e` en PHP
(`core/no-dynamic-code`).
