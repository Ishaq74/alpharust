# Configuration `.alpharust.toml`

Lu dans le dossier analysé s'il en contient un, sinon dans le répertoire courant. Les clés inconnues
et les valeurs invalides sont refusées avec un message clair.

```toml
profile  = "strict"                  # profil par défaut de `lint`
exclude  = ["vendor/**", "dist/**"]  # globs relatifs à la racine analysée (`*`, `**`, `?`, `[a-z]`, `{js,ts}`)
disable  = ["core/no-hardcoded-urls"]  # ids ou noms de règles (globs acceptés)
fail_on  = "error"                   # error | warning | info
respect_gitignore = true             # défaut : ignorer les fichiers écartés par les .gitignore du dossier analysé

[severity]                           # surcharge de sévérité par règle
"core/no-todo-in-prod" = "warning"
```

Dossiers jamais analysés, à toute profondeur : `target`, `.git`, `node_modules`, `.venv`, `__pycache__`,
`.alpharust-cache`, `.astro`, `.next`, `.pytest_cache`. Ignorés **à la racine analysée seulement** (ailleurs, ce sont souvent
de vrais dossiers de code) : `vendor`, `dist`, `.cache`, `storage`, `staticfiles`.

Aucun angle mort silencieux : un fichier de plus de 2 Mo ou illisible est listé sur stderr (« NON analysé »). Les fichiers
UTF-8 (avec ou sans BOM), UTF-16 (BOM) et Latin-1 sont analysés ; seuls les binaires (octet nul) sont écartés sans bruit.

## Suppression ponctuelle

`alpharust-ignore: règle1, règle2` (nom ou id) sur la ligne ou la ligne précédente masque ces règles.
Sans liste, `alpharust-ignore` ne masque **que les règles dont la sévérité n'est pas `error`** : une règle `error`
(secrets, injections de commandes…) doit être nommée. `alpharust lint --report-ignores` liste les violations masquées
(leur nombre est toujours affiché).

## Cache des règles

Le parsing YAML de toutes les règles est mis en cache dans `.alpharust-cache/rules.json` (ou `ALPHARUST_CACHE_DIR`).
L'empreinte (chemins, tailles, dates de modification, version) invalide le cache dès qu'une règle change ;
un cache illisible est ignoré. `--no-cache` ou `ALPHARUST_NO_CACHE=1` le désactive ; `alpharust cache clear` le supprime.
Les regex sont compilées une seule fois par exécution (et non plus par fichier).

## Variables d'environnement

| Variable | Effet |
|----------|-------|
| `ALPHARUST_HOME` | Racine contenant `rules/`, `profiles/`, `sites/` |
| `ALPHARUST_USER_DIR` | Dossier personnel : `starters/`, `rules/`, `profiles/` de l'utilisateur (défaut : `%APPDATA%\alpharust` sous Windows, `$XDG_CONFIG_HOME/alpharust` ou `~/.config/alpharust` ailleurs) |
| `ALPHARUST_CACHE_DIR` | Dossier du cache |
| `ALPHARUST_NO_CACHE` | Désactive le cache |
| `ALPHARUST_GUI_TOKEN` | Jeton d'accès de la GUI imposé (16 caractères minimum, lettres, chiffres, `-`, `_`) |
