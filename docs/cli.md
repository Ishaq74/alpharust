# CLI AlphaRust

```text
alpharust [--no-cache] <commande>
```

## Commandes

| Commande | Description |
|----------|-------------|
| `lint [path]` | Lint un chemin (défaut : `.`). Code de sortie 1 si une violation atteint le seuil `fail_on` (défaut : `error`) |
| `lint --profile <nom>` | Restreint aux règles d'un profil (`list --profiles`) |
| `lint --sarif` | Sortie SARIF 2.1.0 pure sur stdout (compatible GitHub code scanning) |
| `lint --json` | Violations au format JSON |
| `lint --fail-on error\|warning\|info` | Sévérité minimale qui fait échouer la commande |
| `lint --no-gitignore` | Analyse aussi les fichiers écartés par les `.gitignore` |
| `lint --report-ignores` | Liste les violations masquées par `alpharust-ignore` (sur stderr) |
| `list` | Liste les règles : id, sévérité, type (`regex`, `checker`, `info`), `apply` |
| `list --profiles` | Liste les profils et le nombre de règles sélectionnées |
| `list --checkers` | Liste les checkers sémantiques |
| `check-rules` | Valide toutes les règles (YAML, regex, checkers), leurs exemples et les profils |
| `new [name] [-f framework]` | Assistant interactif : questions guidées, aperçu des commandes, confirmation, génération (TTY requis) |
| `generate astro\|laravel\|wagtail\|rust <name>` | Projet créé avec l'outil officiel, dépendances installées, couche de modèles, vérifications (`docs/generators.md`) |
| `generate … --dry-run` / `--json` / `-v` | Aperçu des commandes sans rien écrire / événements JSON / journal complet |
| `generate … --path <dir>` / `--force` | Destination personnalisée / remplace un projet *généré par AlphaRust* (jamais un dossier étranger) |
| `generate … --no-install --no-verify --no-git` | Sans installation / sans vérification / sans dépôt Git |
| `generate … --install-tools` | Installe un outil manquant ou trop ancien quand c'est possible (Node.js avec nvm, nvm-windows, fnm ou Volta) ; case cochée par défaut dans la GUI |
| `generate astro … --preset <id>` | Préréglage de briques plateforme (`presets` les liste) |
| `presets [--json]` | Préréglages Astro disponibles et options équivalentes |
| `projects [--dir d] [--json]` | Projets générés : briques, dépendances installées, git, tâches |
| `run <projet> <tâche>` | `install`, `dev`, `build`, `check`, `test`, `lint`, `update` d'un projet (nom dans `sites/` ou chemin ; `--json`, `-v`) |
| `init <name>` | Alias de `generate rust <name>` |
| `doctor [-f framework] [--install]` | Outils détectés (node, npm/pnpm/yarn/bun, php, composer, python, cargo, git), versions minimales, conseils. Une version suffisante installée par nvm, fnm, Volta, Laragon, pyenv… est trouvée et indiquée (`via nvm`) ; `--install` installe Node.js manquant avec nvm, fnm ou Volta |
| `readme <name>` / `docs <name>` | Affiche un README / une documentation de départ |
| `checks [--profile p]` | Checklist Markdown des règles actives |
| `cache status\|clear` | Cache des règles parsées (`.alpharust-cache/`) |
| `tui` | Interface terminal interactive (nécessite un TTY) |
| `gui [--port 3000]` | Interface web sur `http://127.0.0.1:<port>/?token=…` (jeton d'accès affiché au démarrage : ouvrir l'adresse complète) |

## Codes de sortie

| Code | Signification |
|------|---------------|
| 0 | Succès (ou violations sous le seuil `fail_on`) |
| 1 | Violations au-dessus du seuil, `check-rules` en échec, ou génération en échec (outil manquant, commande en échec) |
| 2 | Erreur d'utilisation (chemin introuvable, profil inconnu, nom invalide, option incompatible ou d'un autre framework…) |

## Résolution de la racine

Les dossiers `rules/`, `profiles/` et `sites/` sont cherchés dans l'ordre :
1. `ALPHARUST_HOME` ;
2. le répertoire courant et ses parents — un dossier n'est la racine que s'il contient `rules/` **et** `profiles/`
   (un simple dossier `rules/` d'un autre projet ne suffit pas) ;
3. les parents de l'exécutable (`target/release/alpharust` → racine du dépôt).

`alpharust` fonctionne donc depuis n'importe quel dossier. Sans racine trouvée (binaire installé seul), les règles et profils
embarqués sont extraits une fois dans le cache de l'utilisateur (`%LOCALAPPDATA%\alpharust`, `$XDG_CACHE_HOME/alpharust` ou
`~/.cache/alpharust`, `~/Library/Caches/alpharust` sous macOS), jamais dans un dossier temporaire partagé.

## Suppression ponctuelle

`alpharust-ignore: no-eval, no-hardcoded-urls` (nom ou id) sur la ligne ou la ligne précédente masque ces règles.
Sans liste, `alpharust-ignore` ne masque que les règles qui ne sont pas des `error` ; une règle `error` doit être nommée.
Le nombre de violations masquées est toujours affiché, le détail avec `--report-ignores`.

## Angles morts signalés

`lint` écrit sur stderr (donc sans polluer `--json` ni `--sarif`) la liste des fichiers **non analysés** : plus de 2 Mo,
illisibles. Les UTF-16 (BOM) et Latin-1 sont lus ; seuls les binaires sont écartés.

## Exemples

```bash
alpharust lint --profile strict
alpharust lint src --sarif > alpharust.sarif
alpharust new
alpharust generate astro mon-site -i tailwind,mdx --pm pnpm --ts strictest
alpharust generate laravel mon-app --starter breeze-blade --pest
alpharust generate astro mon-site --dry-run
alpharust doctor
alpharust check-rules
```
