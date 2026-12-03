# ADR 0022 — Starters et atelier : tout ce qui se configure se crée, se range et se partage

## Statut

**Accepté**

## Contexte

Les préréglages de génération étaient cinq entrées codées en dur (`PRESETS`), limitées à Astro. Les règles, checkers et
profils étaient en lecture seule dans la GUI, la page « Outils » ne faisait que lancer `doctor`, et l'écran de génération
mêlait trois choses : le point de départ (« Options Astro »), la configuration et l'exécution. Un produit censé être
paramétrable de bout en bout ne pouvait pas enregistrer *sa* manière de démarrer un projet, ni écrire ses propres règles.

## Décision

Trois niveaux, un seul mécanisme de couches (`src/library.rs`) :

1. **Fournis** : starters codés (préréglages Astro, projets vides, vitrines Laravel / Wagtail, application Rust).
2. **Dépôt** : `starters/*.json`, `rules/`, `profiles/` du dépôt AlphaRust, versionnés avec Git.
3. **Personnel** : `<dossier personnel>/{starters,rules,profiles}` (`ALPHARUST_USER_DIR`, sinon `%APPDATA%\alpharust` ou
   `~/.config/alpharust`). La couche la plus à droite l'emporte pour un même identifiant.

« Ajouter au dépôt » (`promote`) déplace un élément personnel vers le dépôt.

### Starters

- Un starter = une demande de génération complète (format de `POST /api/jobs`) sans nom, destination ni `force`. Le format
  est donc celui que la CLI, l'assistant et la GUI produisent déjà : aucun second modèle à maintenir.
- À l'enregistrement la demande est désérialisée et validée avec un nom d'essai : un starter invalide n'existe jamais.
- `alpharust starters` les liste, `alpharust create <starter> <nom>` crée le projet ; la GUI les propose en tête du formulaire
  (« Partir d'un modèle enregistré », sous le nom du projet, filtré sur le framework choisi) et les remplit en un clic.

### Règles et checkers

- Un « checker » ne s'écrit pas en Rust à l'exécution : une règle personnelle choisit un **checker existant** et ses
  arguments, ou une expression régulière. Le fichier produit est un fichier de règle ordinaire (YAML écrit en JSON, donc
  toujours valide) : rien de spécial à charger ou à maintenir.
- Les exemples `bad` / `good` sont vérifiés comme ceux de `check-rules` avant l'écriture ; une règle dont les exemples
  mentent est refusée.
- Les règles personnelles sont chargées avec celles du dépôt (identifiant `user/<nom>`), hors cache.
- Un essai en direct (`POST /api/rules/test`) exécute la règle sur un extrait, dans un dossier temporaire supprimé ensuite.

### Profils

Un profil est une liste de motifs ; chaque motif doit sélectionner au moins une règle. Ils sont fusionnés avec ceux du dépôt.

### Outils

La page « Outils » devient l'onglet « Outils » de l'Atelier. Quand Node.js manque ou est trop ancien, un bouton lance
l'installation avec nvm, fnm ou Volta (job `install`, même flux SSE qu'une génération). Le bouton « Générer » n'est plus
bloqué quand l'installation automatique est cochée.

## Sécurité

- Tous les `POST` / `DELETE` exigent l'origine locale (même contrôle que les générations) et passent par le jeton d'accès.
- Identifiants limités à `[a-z0-9_-]` (48 caractères) : jamais de séparateur de chemin dans un nom de fichier.
- Les starters ne contiennent ni mot de passe ni chemin imposé (la destination reste `sites/<nom>`).
- La suppression ne touche que le dossier personnel ; un élément fourni ou du dépôt se duplique, il ne se supprime pas.
- L'extrait d'essai est plafonné (200 000 caractères) et son nom de fichier réduit à son nom de base.

## Conséquences

- (+) Ce qui était figé devient une donnée que l'on enregistre, partage (promotion → Git) et versionne.
- (+) Un seul format de demande pour CLI, GUI, starters et API.
- (−) Un starter enregistré garde les options d'aujourd'hui : un champ supprimé plus tard est ignoré, un nouveau champ prend
  sa valeur par défaut (désérialisation tolérante).
- (−) Les modules (blog, boutique, cours, organisations) restent à venir : voir ADR 0021. Ils s'ajouteront à la demande, donc
  aux starters, sans changer ce mécanisme.
