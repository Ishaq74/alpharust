---
name: js-no-eval
apply: "javascript"
severity: error
scope: code
pattern: "(?:^|[^.\\w$])eval\\s*\\(|\\b(?:window|globalThis|self)\\.eval\\s*\\("
examples:
  file: example.js
  bad:
    - "const r = eval(input);"
    - "window.eval(input)"
  good:
    - "const r = JSON.parse(input);"
    - "// eval(input) était ici"
---

# Interdiction d’eval en JavaScript

`eval()` et `new Function()` avec du code dynamique sont interdits.
