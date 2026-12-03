# Journal des versions

Format : [Keep a Changelog](https://keepachangelog.com/fr/1.1.0/), versions [SemVer](https://semver.org/lang/fr/).
Les notes de chaque release GitHub reprennent la section de sa version (cargo-dist).

## [0.4.0] - 2026-12-02

Courrier, bases, design et export : on peut tout choisir sans être bloqué (les trois frameworks actuels).

### Courrier SMTP universel
- Un seul jeu de réglages (hôte, port, TLS, identifiant, expéditeur) pour Astro, Laravel et Wagtail, calqué sur le SMTP d'atomic.
- Préréglages officiels : Mailpit (développement), Gmail, Brevo, Mailgun, Amazon SES, Resend SMTP, OVH, ou hôte personnalisé. `--smtp none` désactive l'envoi.
- Mailpit est choisi automatiquement dès qu'il y a des comptes ou un formulaire de contact.
- Le mot de passe n'est jamais passé en ligne de commande : uniquement dans `.env`.
- Mécanismes officiels : Nodemailer + hooks Better Auth (Astro), `MAIL_*` + Fortify (Laravel), `EMAIL_*` + `default_token_generator` (Django/Wagtail).
- Modèles d'e-mail communs (vérification, reset, notification de contact) en fr/en/es/ar, RTL pour l'arabe.

### Bases de données
- Astro / Drizzle : SQLite, PostgreSQL, **MySQL** (`mysql2`) et **libSQL/Turso** (`@libsql/client`).
- Laravel : SQLite, MySQL, **MariaDB**, PostgreSQL (`pgsql`) et **SQL Server** (`sqlsrv`, `pdo_sqlsrv`).
- Wagtail / Django : `--db sqlite|postgres|mysql` (pilotes `psycopg[binary]` et `mysqlclient`). Oracle n'est pas proposé (client trop lourd).
- Mêmes choix dans la CLI, l'assistant et la GUI ; `.env` et pré-vérification des extensions officielles.

### Design
- `--ui none` génère le **site vitrine sans kit** (vous apportez vos styles). `--auth`, `--langs`, `--icons` et `--theme-*` restent autorisés.
- Kits existants inchangés : Starwind et CSS pur, plus jetons de thème (themecustomizer) partout.

### Export ZIP (GUI)
- Après une génération réussie : bouton « Télécharger le ZIP », `GET /api/jobs/{id}/zip`.
- L'archive exclut `node_modules`, `vendor`, `.venv`, les fichiers de bases et les secrets `.env` (`.env.example` est conservé).

### CI et preuves
- Au moins un run **PostgreSQL** et un run **MySQL** par framework (services Docker dans `generated-projects`).
- Job **Mailpit e2e** : inscription → e-mail de vérification → le lien ouvre le compte, sur Astro, Laravel et Wagtail.
- La parité nocturne démarre Mailpit et suit le même parcours de compte.

### Atelier : starters, règles et profils personnels (ADR 0022)

- **Starters** : un projet type complet (framework + toutes les options). Trois couches, la dernière l'emporte : *fournis*
  (préréglages Astro + projets vides et vitrines Laravel / Wagtail / Rust), *dépôt* (`starters/*.json`), *personnels*
  (`<dossier personnel>/starters`). Créés depuis le formulaire de génération (« Enregistrer cette configuration comme
  starter »), listés par `alpharust starters`, utilisés par `alpharust create <starter> <nom>` ou dans la GUI.
- **Règles personnelles** : éditeur de la GUI (regex, ou checker existant + arguments JSON), test en direct, exemples
  `bad` / `good` vérifiés avant l'écriture ; chargées avec les règles du dépôt sous l'identifiant `user/<nom>`.
- **Profils personnels** : sélection de motifs vérifiés contre les règles existantes ; fusionnés avec ceux du dépôt.
- **Promotion** : « Ajouter au dépôt » déplace l'élément vers `starters/`, `rules/custom/` ou `profiles/` pour le versionner.
- **Installation automatique de Node.js** depuis l'Atelier (bouton « Installer Node.js »), en plus de `--install-tools`.
- Le formulaire de génération suit un seul fil : 1. Framework et nom (+ contenu de départ, modèle facultatif) · 2. Design · 3. Langues (une seule langue ou multilingue) · 4. Fonctionnalités · 5. Réglages techniques (repliés) · 6. Exécution. Plus de « Options <framework> ».
- Le nom « Concordia » disparaît de l'interface : « CSS pur » ; `--ui css` et le préréglage `css-pur` (les anciens noms restent acceptés).

### Audit de décembre 2026 (ADR 0020)

Corrections de l'audit complet, intégrées à cette version (la 0.4.0 n'avait pas encore été publiée : `Cargo.toml` indiquait
encore 0.3.0, et `tests/release.rs` vérifie désormais que Cargo.toml, ce journal, les README et le tag concordent).

**Sécurité et robustesse**
- Annulation et délai maximal tuent tout l'arbre de processus (npm → node, composer → php…) : plus de blocage de la
  lecture de la sortie, ni de job « en cours » indéfiniment sous Windows. La CLI intercepte Ctrl+C pour annuler proprement
  (les commandes vivent dans leur propre groupe de processus sous Unix).
- GUI : jeton d'accès aléatoire (URL d'ouverture → cookie `HttpOnly; SameSite=Strict`, ou en-tête `X-AlphaRust-Token`,
  variable `ALPHARUST_GUI_TOKEN`) ; réservation atomique du job actif ; identifiants de job aléatoires ; journal plafonné.
- Export ZIP : tout `.env*` sauf les modèles, clés privées, `auth.json`, bases et journaux WAL/SHM, `.git`, messages de
  contact exclus ; liens symboliques jamais suivis ; plafond de 512 Mo.
- `BETTER_AUTH_SECRET` : la génération échoue sans source d'aléa du système (plus de repli dérivé de l'heure).
- SMTP : `notify`, `user` et `from_name` validés (injection de lignes dans `.env`) ; noms de projet : noms réservés de
  Windows et point final refusés.
- Racine AlphaRust : `rules/` **et** `profiles/` requis ; règles embarquées extraites dans le cache de l'utilisateur et non
  dans un dossier temporaire partagé ; écriture du cache de règles atomique.

**Lint**
- Plus d'angle mort silencieux : fichiers de plus de 2 Mo ou illisibles signalés ; UTF-16 et Latin-1 lus ; `storage`,
  `dist`, `vendor`, `.cache` et `staticfiles` ignorés seulement à la racine analysée.
- `alpharust-ignore` sans nom ne masque plus les règles `error` ; `lint --report-ignores` ; fautes de frappe d'`apply`
  détectées par `check-rules` ; `.gitignore` respecté (`--no-gitignore`, `respect_gitignore`).
- Nouvelle clé de règle `scope: code` (commentaires ignorés) ; `no-eval` ne signale plus `model.eval()` ni `redis.eval(…)` ;
  règles d'URLs, de chemins, d'injection et de code dynamique limitées au code.
- Moteur parallèle (`rayon`), parcours `ignore`, globs `globset` (classes `[a-z]`, alternatives `{js,ts}`).
- SARIF : chemins relatifs et `uriBaseId`, `partialFingerprints`, description et `helpUri` par règle ; téléversé dans
  l'onglet Code scanning par la CI. Chaque violation JSON porte une `fingerprint`.

**Chaîne d'approvisionnement et CI**
- Actions épinglées par SHA, `permissions` minimales, `--locked` partout, outils Python de la CI épinglés et suivis par
  Dependabot, attestations de provenance des releases (cargo-dist).
- Dépendances npm de la plateforme Astro, squelette Laravel et pilotes pip bornés à une série majeure (`pins.rs`).
- Le dépôt s'analyse lui-même en entier (`templates/` et `tests/` compris).
- Astro : `create-astro` ne fait plus l'installation lui-même (son `install` interne avale les erreurs de délai ou de réseau
  et sort en code 0, la génération continuait sans `node_modules`) ; une étape `install` explicite, fatale, la remplace.
- `doctor` exige Node ≥ 22.23.4 (minimum de `create-astro` 5.3.1+ et d'Astro 7) au lieu de 22.12.
- **Versions d'outils trouvées automatiquement** : si le `node`, le `php` ou le `python` du PATH est trop ancien, AlphaRust
  cherche une version suffisante déjà installée par nvm / nvm-windows / Herd / fnm / Volta / asdf (Node), Laragon / XAMPP /
  Herd / Scoop / Homebrew (PHP), pyenv / uv / Homebrew (Python) et la place devant le PATH **des seules commandes de la
  génération** (le PATH du terminal n'est pas modifié). `doctor` l'indique : `Node.js 22.23.4 (via nvm)`.
  `ALPHARUST_NO_TOOLCHAIN_SCAN=1` coupe cette recherche. Node.js manquant peut être installé avec nvm, nvm-windows, fnm ou
  Volta (`generate --install-tools`, `doctor --install`, case « Installer les outils manquants » de la GUI).
- Astro sous Windows : `astro add` est lancé avec `node` directement (pnpm réécrit `.bin/astro.cmd` pendant son exécution,
  ce qui faisait échouer l'étape avec « 'ode' n'est pas reconnu »).
- Formulaire de génération (GUI) et assistant : libellés en français courant (« CSS pur, sans Tailwind » au lieu de
  « Concordia », « Fonctionnalités du site », « Comptes utilisateurs »…).

**Documentation** : `SECURITY.md`, `CONTRIBUTING.md`, ADR 0020, README (Rust ≥ 1.89), docs à jour.

## [0.3.0] - 2026-11-25

Version « qualité prouvée et publiée » : corrige les 19 constats de l'audit de novembre 2026 (C1–C3, I1–I8, M1–M9).

### Sécurité
- Projets Astro : la base SQLite (`data/*.db*`) n'entre plus jamais dans le premier commit Git ; un test le vérifie (C1).
- CLI Tailwind autonome : somme SHA-256 publiée avec la release vérifiée avant installation (I3).
- Versions des outils officiels épinglées (`create-astro`, `starwind`, Better Auth CLI, Wagtail) dans `src/scaffold/pins.rs` (I3) ; Dependabot pour Cargo et GitHub Actions.
- GUI : contrôle de l'en-tête `Host` sur toutes les routes, GET compris (M6).
- Même CSP de base sur Astro, Laravel et Wagtail en production ; `settings/production.py` Wagtail durci selon la liste de contrôle Django (M9).
- Dépendances à jour, `cargo deny` propre : ratatui 0.30, crossterm 0.29, axum 0.8, `serde_yaml` remplacé par `serde-saphyr` (I4).

### Site vitrine (6 combinaisons)
- Une seule palette par défaut pour les 6 combinaisons, texte de marque au contraste WCAG AA (C2, I1).
- Le formulaire de contact Astro enregistre les messages (table Drizzle `contact_message`), comme Laravel et Wagtail (C3).
- Référencement identique sur les 3 frameworks : canonical, hreflang + x-default, Open Graph, JSON-LD `Organization`/`BlogPosting`, `robots.txt`, `sitemap.xml` multilingue (I5).
- Wagtail CSS pur : `ds.bundle.css` produit par `manage.py ds_bundle` au lieu de 55 `@import` en cascade (I7).
- Design kit en propriétés logiques (RTL), nouvelle règle de lint `logical-properties` (M8).
- Astro : `allowScripts` npm déclaré (esbuild, better-sqlite3), composants repris d'atomic nettoyés (M7).

### CLI et outillage
- `--langs` est l'unique option de langues ; `--i18n` reste un alias déprécié ; `--db` accepte les mêmes noms partout (M4).
- La règle CSRF reconnaît `checkOrigin` d'Astro : plus de faux positifs en profil strict (M5).
- Assistant `alpharust new` testable (trait `Prompter`) et couvert par 10 tests scriptés ; e2e marqués `#[ignore]` et lancés avec `--ignored` en CI (M2).
- `scaffold/internal.rs` découpé par domaine (icônes, Tailwind, gettext, git) ; lints clippy ciblés (M3).
- `tools/dsgen` : vrais modules Python importés (plus d'`exec()`), ruff et pytest avec fichiers de référence (M1).
- Couches : `@@meta mode=delete@@` ; `-p` relatif corrigé.

### CI et publication
- Build et tests sur Windows et macOS, job MSRV (Rust 1.89), `cargo deny`, `cargo package` (I2).
- Workflow nocturne : 6 combinaisons × 4 langues avec `--auth`, parité (structure, SEO, pixels), parcours de compte, axe-core WCAG 2.1 AA clair/sombre, captures en artefacts (I2).
- Releases cargo-dist : binaires Linux, macOS (Intel et Apple Silicon) et Windows, installateurs shell et PowerShell (I6).
- Suppression automatique des branches fusionnées sur GitHub (I8).

## [0.2.0]

Site vitrine en 6 combinaisons (Astro, Laravel, Wagtail × Starwind, CSS pur), langues et RTL, comptes, icônes (voir les ADR 0014 à 0017).
