# Contribuer à AlphaRust

Merci de votre aide ! Le guide complet (architecture, écrire des règles, générateurs, couches) est dans le
[README](README.md#contribuer--règles-générateurs-couches) et dans [`docs/`](docs/).

## Avant d'ouvrir une PR

```bash
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --all-targets
./target/release/alpharust check-rules      # règles, exemples et profils (cargo build --release d'abord)
./target/release/alpharust lint --profile strict
```

* **Une décision structurante = un ADR** dans [`adr/`](adr/README.md) (statut, contexte, décision, conséquences).
* **Une règle** : un fichier Markdown sous `rules/` avec ses `examples` (testés par `check-rules`) ; voir
  [`docs/rule-format.md`](docs/rule-format.md) et [`docs/writing-rules.md`](docs/writing-rules.md). Une règle regex qui cherche
  du code (et non du texte) déclare `scope: code`.
* **Les modèles de projets** (`templates/layers/`) sont générés pour partie par `tools/dsgen` : modifiez la source puis
  lancez `python3 tools/dsgen/gen_ds.py` (la CI vérifie que rien ne dérive).
* **Versions des outils officiels** : uniquement dans `src/scaffold/pins.rs`, jamais `@latest`.
* **Version** : `Cargo.toml`, la première section de `CHANGELOG.md` et la commande `--tag` des README doivent concorder
  (`tests/release.rs` le vérifie).
* Ajoutez des tests pour ce que vous changez ; les tests de génération réels sont `ALPHARUST_E2E=1` (voir
  [`docs/tests.md`](docs/tests.md)).
* Pas de `unwrap`/`expect` dans le code de production sans justification ; pas de secret dans le dépôt.

## Sécurité

Une vulnérabilité ne se signale pas dans une issue publique : voir [`SECURITY.md`](SECURITY.md).
