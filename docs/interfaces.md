# TUI et GUI

Les trois interfaces (CLI, TUI, GUI) appellent le même moteur : `engine::lint` pour l'analyse et
`scaffold::{plan, preflight, execute}` pour la génération (mêmes options, mêmes événements).

## TUI (`alpharust tui`)

Menu à gauche, résultat à droite, barre d'aide en bas. Nécessite un terminal interactif.

| Touche | Action |
|--------|--------|
| ↑ ↓ / j k | Naviguer |
| Entrée | Lancer : lint, générer Astro / Laravel / Wagtail / Rust, lister les projets, vérifier les outils (doctor), lister règles / profils / checkers |
| p | Changer de profil (cycle, puis « toutes les règles ») |
| x | Annuler la génération en cours |
| PgUp / PgDn | Défiler (désactive le suivi automatique du journal) |
| q / Échap / Ctrl-C | Quitter (le terminal est toujours restauré) |

Une génération demande le nom du projet puis s'exécute **en arrière-plan** : le journal défile en direct
(étapes, commandes officielles, sortie des outils, durées). Pour choisir toutes les options, utiliser
`alpharust new` (assistant) ou `alpharust generate … --flags`, ou la GUI.

## GUI (`alpharust gui [--port 3000]`)

Après une génération réussie, le bouton **Télécharger le ZIP** appelle `GET /api/jobs/{id}/zip` : archive du projet
sans `node_modules`, `vendor`, `.venv`, `.git`, `dist`, fichiers de bases (`.db`, `.sqlite*`, journaux `-wal`/`-shm`),
messages de contact (`.jsonl`) ni secrets (**tout** `.env*` sauf `.env.example`/`.env.sample`/`.env.dist`, clés `.pem`/`.key`/
`.p12`, `id_rsa*`, `auth.json`). Les liens symboliques ne sont jamais suivis ; au-delà de 512 Mo après filtrage, l'export est refusé.
Les options de la fiche (base, design `--ui none|css|starwind`, SMTP) sont les mêmes que la CLI et l'assistant.


Application web d'une page, servie par le binaire (HTML/CSS/JS embarqués, **aucune ressource externe**) sur
`127.0.0.1` uniquement. Thème sombre/clair (préférence système, mémorisé), responsive (menu mobile), navigation clavier,
lien d'évitement, régions ARIA, `prefers-reduced-motion`.

| Page | Contenu |
|------|---------|
| Tableau de bord | Compteurs (règles, profils, checkers, projets), état des chaînes d'outils, générations récentes, profils |
| Générer un projet | Préréglages, choix du framework, briques plateforme (UI Starwind/Concordia ; case « Catalogue de composants (CSS) » pour Laravel et Wagtail, thème WCAG avec contraste **en direct**, base, auth, langues, Docker/CI), formulaire complet (toutes les options du générateur, incompatibilités appliquées en direct), **aperçu à droite** : commandes officielles exactes, outils détectés, équivalent en ligne de commande ; état mémorisé |
| Génération (`#/jobs/<id>`) | **Progression en direct** (SSE) : barre, liste d'étapes avec durées, journal filtrable par étape, annulation, rapport final (fichiers, lint, commandes suivantes) |
| Projets | Une carte par projet de `sites/` : framework, gestionnaire, git, briques, dépendances ; actions **Installer / Construire / Vérifier / Tester / Mettre à jour / Lint** (job en direct) |
| Historique | Exécutions de la session (génération et tâches) avec statut et durée, journal rejouable |
| Lint | Dossier + profil ; résultats avec filtres par sévérité, texte et règle, regroupement par fichier, export JSON / SARIF |
| Règles | Recherche instantanée (`/` focalise), filtres sévérité/catégorie/type, détail d'une règle ; **Nouvelle règle** : éditeur (regex ou checker + arguments), test en direct sur un extrait, exemples vérifiés à l'enregistrement, dupliquer une règle existante |
| Checkers | Catalogue des checkers (réutilisables dans vos règles via « checker + arguments ») |
| Atelier | **Starters** (utiliser, supprimer, ajouter au dépôt), **profils de règles** (créer, supprimer, ajouter au dépôt), **outils** (détection, installation de Node.js) |
| Générer un projet | Un seul fil : framework et nom (+ contenu de départ), design, langues, fonctionnalités, réglages techniques (repliés), exécution ; un modèle (starter) facultatif pré-remplit tout, et « Enregistrer cette configuration comme starter » crée le vôtre |

### API (JSON)

| Route | Rôle |
|-------|------|
| `GET /api/meta` | Version, compteurs, profils, schéma des options de chaque framework |
| `GET /api/doctor[?framework=]` | Outils détectés |
| `POST /api/plan` | Valide une demande et renvoie les étapes/commandes, les outils et la destination (422 si invalide) |
| `POST /api/jobs` · `GET /api/jobs[/:id]` · `POST /api/jobs/:id/cancel` | Lance / liste / annule une génération (un seul job à la fois, 409 sinon) |
| `GET /api/jobs/:id/events[?from=N]` | Flux **SSE** rejouable (`Last-Event-ID`), se termine par `event: end` |
| `GET /api/projects` | Projets générés (briques, git, tâches) |
| `POST /api/projects/:nom/tasks/:tâche` | Lance une tâche sur un projet de `sites/` (job ; `dev` refusé) |
| `POST /api/theme/check` | Contraste WCAG d'un thème (`primary`, `secondary`, `accent`) |
| `GET /api/lint?path=&profile=` · `/api/sarif` | Résultats du lint (JSON / SARIF 2.1.0) |
| `GET /api/rules` · `/api/rule?id=` · `/api/checkers` | Règles et checkers |
| `GET /api/library` | Starters (fournis, dépôt, personnels), profils avec leur origine, dossiers utilisés |
| `POST /api/starters` · `DELETE /api/starters/:id` | Enregistre (demande validée, sans nom de projet) / supprime un starter personnel |
| `POST /api/rules/test` | Essaie une règle brouillon sur un extrait (lignes détectées), rien n'est enregistré |
| `POST /api/rules` · `DELETE /api/rule?id=user/…` | Enregistre une règle personnelle (exemples `bad`/`good` vérifiés, 422 sinon) / la supprime |
| `POST /api/profiles` · `DELETE /api/profile?name=` | Crée (motifs vérifiés contre les règles) / supprime un profil personnel |
| `POST /api/promote` | Déplace un starter, une règle ou un profil personnel dans le dépôt (`{kind, id}`) |
| `POST /api/tools/install` | Installe Node.js (nvm, fnm, Volta) : job `install`, mêmes événements SSE |

### Sécurité

* écoute sur `127.0.0.1` ; les `POST` exigent `Origin` **et** `Host` locaux (CSRF, DNS rebinding) → 403 sinon ;
* **jeton d'accès** : le port est prévisible et n'importe quel processus local pourrait lancer des `npm install`. Au démarrage,
  un jeton aléatoire (128 bits) figure dans l'adresse affichée (`http://127.0.0.1:3000/?token=…`). La première visite le
  transforme en cookie `HttpOnly; SameSite=Strict` puis redirige vers `/` ; les scripts peuvent l'envoyer dans l'en-tête
  `X-AlphaRust-Token`. Sans jeton valide : 401 sur toutes les routes sauf `/healthz`. `ALPHARUST_GUI_TOKEN` impose le jeton
  (16 caractères minimum). Le jeton n'est honoré dans l'URL que pour `GET /` ;
* un seul job actif : la réservation du créneau est atomique (deux requêtes simultanées ne lancent jamais deux générations) ;
  les identifiants de job sont aléatoires et le journal d'un job est plafonné (20 000 événements, les lignes de journal
  excédentaires sont comptées dans `log_dropped`) ;
* la destination d'un projet est toujours `sites/<nom>` (le client ne choisit jamais un chemin) ; le lint n'accepte que le
  dossier courant ou `sites/` (chemins canonisés) ;
* le client n'utilise jamais `innerHTML` (un test le vérifie) : tout texte passe par `textContent` ;
  en-têtes `Content-Security-Policy` (`default-src 'self'`), `X-Frame-Options: DENY`, `Referrer-Policy: no-referrer` ;
* noms et options validés côté serveur avant toute exécution ; commandes construites sans shell (arguments séparés).
