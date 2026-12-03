# ADR 0020 — Audit de décembre 2026 : processus, angles morts du lint, GUI, chaîne d'approvisionnement

## Statut

Accepté (complète les ADR 0004, 0006, 0008, 0011, 0018 et 0019)

## Contexte

Un audit complet du dépôt (décembre 2026) a relevé trois familles de problèmes : des défaillances **silencieuses** du
linter (un scanner de secrets qui ignore sans le dire), un bug de **processus** réel sous Windows (annulation et délai
maximal pouvaient bloquer indéfiniment) et un durcissement insuffisant de la **GUI locale** et de la **chaîne
d'approvisionnement**. La version annoncée (`Cargo.toml` 0.3.0) ne correspondait pas non plus au CHANGELOG (0.4.0).

## Décision

1. **Arbre de processus.** `exec::run` lance chaque commande dans son propre groupe (Unix) et tue tout l'arbre à
   l'annulation ou au délai (`kill(-pgid)` sous Unix, `taskkill /T /F` sous Windows). Après un arrêt forcé, les fils de
   lecture ne sont plus attendus (ils s'arrêtent à la fermeture des tubes) ; une ligne de sortie est bornée à 64 Ko.
   Comme le terminal n'envoie plus Ctrl+C aux enfants (groupe séparé), la CLI l'intercepte (`tokio::signal`) et annule
   proprement ; un second Ctrl+C force la sortie.
2. **Aucun angle mort silencieux.** Le moteur signale les fichiers non analysés (trop gros, illisibles) ; il lit UTF-8,
   UTF-16 (BOM) et Latin-1 et n'écarte que les binaires. `storage`, `dist`, `vendor`, `.cache` et `staticfiles` ne sont
   plus ignorés qu'à la racine analysée. `alpharust-ignore` sans nom ne masque plus les règles `error` ; les violations
   masquées sont comptées et listables (`--report-ignores`). `check-rules` signale les fautes de frappe probables dans
   `apply` (`pyhton`). Les `.gitignore` sont respectés par défaut (`--no-gitignore`, `respect_gitignore = false`).
3. **Précision des règles.** Nouvelle clé `scope: code` : le motif regex ne regarde que le code (commentaires retirés,
   chaînes conservées) pour les langages à syntaxe connue (`engine::code_view`). `no-eval` ne signale plus
   `model.eval()` ni `redis.eval(…)`. Mesuré sur 209 crates du registre Cargo (profil `strict`, `--no-gitignore`) :
   `no-hardcoded-urls` passe de 10 076 à 329 avertissements (−97 %, les URLs en commentaire ne comptent plus),
   `no-eval` de 15 à 12, `no-command-injection` de 25 à 22. Le glob maison (backtracking exponentiel, sans classes)
   est remplacé par `globset`.
4. **Moteur parallèle.** Les fichiers sont analysés avec `rayon` ; le parcours s'appuie sur `ignore`. Le résultat reste
   trié et déterministe.
5. **GUI.** Jeton d'accès aléatoire (cookie `HttpOnly; SameSite=Strict` posé par l'URL d'ouverture, ou en-tête
   `X-AlphaRust-Token`) ; réservation atomique du job actif (`Jobs::try_start`) ; identifiants de job aléatoires ;
   journal plafonné ; une tâche bloquante interrompue donne un 500, pas un panic. Le code des jobs vit dans `gui/jobs.rs`,
   le jeton dans `gui/auth.rs`.
6. **Export ZIP.** Tout `.env*` sauf les modèles, clés privées, `auth.json`, bases et journaux WAL/SHM, `.git`, `.tailwind`,
   messages de contact ; liens symboliques jamais suivis ; plafond de 512 Mo.
7. **Secrets et saisies.** `BETTER_AUTH_SECRET` : sans source d'aléa du système, la génération échoue (plus de repli
   dérivé de l'heure). SMTP : `notify`, `user`, `from_name` validés comme `host` (aucune injection de ligne dans `.env`).
   Noms de projet : noms réservés de Windows et point final refusés.
8. **Racine et caches.** Une racine AlphaRust contient `rules/` **et** `profiles/`. Les règles embarquées sont extraites
   dans le cache de l'utilisateur, plus dans un dossier temporaire partagé. L'écriture du cache de règles est atomique.
9. **SARIF.** Chemins relatifs avec `uriBaseId`, `partialFingerprints` (règle + texte de la ligne), description et
   `helpUri` par règle ; la CI le téléverse dans l'onglet Code scanning.
10. **Chaîne d'approvisionnement.** Actions épinglées par SHA, `permissions` minimales, `--locked` partout, outils Python
    de la CI épinglés (`requirements*.txt`, suivis par Dependabot), attestations de provenance cargo-dist. Les dépendances
    npm de la plateforme Astro, le squelette Laravel et les pilotes pip sont bornés à une série majeure (`pins.rs`).
11. **Cohérence de version.** `tests/release.rs` compare `Cargo.toml`, la première section du CHANGELOG, la commande
    d'installation des README et le tag poussé.
12. **Dogfooding complet.** `.alpharust.toml` n'exclut plus `templates/`, `tests/` ni `todos/` en bloc : seules des
    exceptions précises et justifiées subsistent (exemples volontairement mauvais des règles, fixtures, identifiants de
    développement local des modèles `.env`/CI).

## Conséquences

- Une régression de ces garanties casse un test ou la CI.
- `.gitignore` respecté par défaut : un `.env` ignoré par Git n'est plus analysé (un secret non versionné n'est pas fuité) ;
  `--no-gitignore` rétablit l'ancien comportement.
- Les scripts qui pilotaient la GUI sans jeton doivent lire l'URL affichée ou fixer `ALPHARUST_GUI_TOKEN`.
- `release.yml` reste celui généré par `dist generate` (le modifier à la main ferait échouer `dist plan`) : ses actions ne
  sont donc pas épinglées par SHA, contrairement à `ci.yml` et `nightly.yml`.
- Les gros modules (`scaffold/internal/mod.rs`, `astro.rs`, `cli/mod.rs`, `gui/mod.rs`) n'ont été allégés que là où ce
  chantier les touchait (jobs et jeton de la GUI extraits) ; un découpage complet reste une refonte mécanique à part.
