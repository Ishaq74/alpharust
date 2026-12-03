---
name: python-no-exec
apply: "python"
severity: error
scope: code
pattern: "(?:^|[^.\\w])(exec|eval)\\s*\\("
examples:
  file: example.py
  bad:
    - "exec(code)"
    - "result = eval(expr)"
  good:
    - "cursor.execute(q)"
    - "ast.literal_eval(s)"
    - "model.eval()"
    - "# exec(code) désactivé"
---

# Interdiction d’exec et eval en Python

`exec()` et `eval()` sont interdits sauf cas extrêmement justifié et isolé.
