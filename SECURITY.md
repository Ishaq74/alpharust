# Politique de sécurité

## Versions couvertes

Seule la dernière version publiée (voir [`CHANGELOG.md`](CHANGELOG.md)) reçoit des correctifs de sécurité.

## Signaler une vulnérabilité

**N'ouvrez pas d'issue publique.** Utilisez le signalement privé de GitHub :
*Security* → *Report a vulnerability* sur <https://github.com/Ishaq74/alpharust/security/advisories/new>.

Indiquez la version (`alpharust --version`), le système, les étapes pour reproduire et l'impact estimé. Vous recevrez un
accusé de réception sous 7 jours ; un correctif et un avis sont publiés d'un commun accord.

## Périmètre

Sont dans le périmètre : le binaire `alpharust` (CLI, TUI, GUI locale), les règles livrées, les couches de modèles qui
produisent des projets générés, et les workflows de release. Les vulnérabilités des outils tiers que `alpharust` lance
(create-astro, composer, wagtail…) sont à signaler à leurs mainteneurs.

## Modèle de menace de la GUI

`alpharust gui` écoute sur `127.0.0.1` seulement et exige un jeton d'accès aléatoire (affiché au démarrage) ainsi qu'un
`Host`/`Origin` locaux. Elle peut lancer des commandes (`npm install`, `composer install`…) dans `sites/` : ne l'exposez
jamais sur un réseau (proxy, redirection de port) et ne partagez pas son adresse avec `?token=…`.

## Vérifier une release

Les binaires et installateurs publiés portent une attestation de provenance :

```bash
gh attestation verify <fichier> --repo Ishaq74/alpharust
```
