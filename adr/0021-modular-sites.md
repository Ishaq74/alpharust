# ADR 0021 — Sites modulaires : modules à cocher, fonctions transverses et organisations

## Statut

**Proposé** (à valider avant le code ; complète les ADR 0015 à 0019)

## Contexte

Aujourd'hui le site vitrine généré est monolithique : toujours les mêmes pages (accueil, à propos, services, blog,
contact, mentions légales), rendues à l'identique par Astro, Laravel et Wagtail à partir d'une spec commune
(`tools/dsgen/vitrine`). Il n'existe ni boutique, ni cours, ni commentaires, ni avis, ni organisations, et on ne peut pas
retirer le blog ou les services. Le formulaire de génération part de la technologie (« Astro, Laravel, Wagtail »), pas de
ce que l'utilisateur veut construire.

Le dépôt `atomic` (Astro + Drizzle + Better Auth) montre le modèle visé : pour **chaque module de contenu** (blog, services)
traductions, catégories, tags, SEO, révisions, verrous d'édition, médias et galeries ; en transverse commentaires modérés,
avis avec « utile », réactions, favoris, signalements, notifications, abonnés ; et des **organisations** (membres, rôles,
administration propre à chaque organisation, URL `/<langue>/<organisation>/…`).

## Décision (proposée)

Un site = **un framework × un design × un ensemble de modules cochés**. Le formulaire commence par ce que l'on veut
(le framework passe après).

### 1. Un module est une unité autonome

`tools/dsgen/modules/<id>/` contient : sa spec (champs, pages, sections d'accueil, entrées de menu et de pied de page,
données d'exemple, textes traduits), un écrivain par framework (Astro : collection ou tables Drizzle ; Laravel : migration,
modèle, contrôleur ; Wagtail : modèles et pages), ses tests, et ses dépendances (`requires`). Un module n'édite jamais
un autre module : il déclare des **points d'accroche** (menu, pied de page, accueil, plan du site, administration,
tableau de bord, recherche) que le moteur assemble.

### 2. Fonctions transverses (activables par module qui les prend en charge)

| Fonction | Contenu |
|----------|---------|
| Commentaires | fils de discussion, modération, signalement |
| Avis | note, texte, « utile », réponse du propriétaire |
| Réactions et favoris | |
| Propositions de contenu | un membre propose un article ou une fiche ; relecture et publication par un rôle |
| Notifications et abonnés | newsletter, alertes de nouveau contenu |
| Révisions et verrous | historique, brouillon, un seul éditeur à la fois |
| Médias et galeries | |

Matrice « fonction × module » déclarée dans les specs : la GUI ne propose que les combinaisons qui existent.

### 3. Organisations (multi-tenant) : un interrupteur de fondation

`--organizations` ajoute organisations, membres, invitations, rôles et un espace d'administration par organisation. Comme
cela touche le **modèle de données de tous les modules** (rattachement à une organisation), il se décide **avant** les
modules : phase 0. Mécanismes officiels : plugin `organization` de Better Auth (Astro) ; côté Laravel et Wagtail, choix à
faire (voir questions).

### 4. Catalogue, par vagues

| Vague | Modules |
|-------|---------|
| 0. Fondation | moteur de modules, options `--modules` (CLI, assistant, GUI, TUI), organisations, passage du site actuel en modules sans changer son rendu (accueil, à propos, contact, mentions légales) |
| 1. Contenu | blog, services, FAQ, témoignages, équipe et profils, réalisations (portfolio), agenda ; commentaires, avis, propositions de contenu |
| 2. Cours | cours, leçons, inscriptions, progression, quiz, certificats |
| 3. Boutique | catalogue et variantes, stocks, panier, commande, paiement (Stripe, puis d'autres), livraisons et expéditions (zones, tarifs, suivi), taxes, codes promo, factures, remboursements, avis produits ; découpée en trois sous-lots (catalogue + stock ; panier + commande + paiement ; livraison + facturation) |

### 5. Preuves

Chaque module est couvert par les contrôles existants (parité structure et pixels sur les 6 combinaisons, comptes, axe-core
WCAG, e2e réels) **et** par un test de combinatoire : chaque module seul, et les paires qui partagent une fonction
transverse. Rien n'entre dans le catalogue sans cette parité sur les trois frameworks.

## Conséquences

- Le contenu actuel (blog, services) devient le premier module ; le site par défaut reste identique pixel pour pixel.
- La spec partagée passe d'un fichier unique à un registre de modules ; `dsgen` génère les trois frameworks depuis lui.
- Le nombre de combinaisons à prouver croît vite : la CI nocturne doit échantillonner (modules seuls, paires, « tout coché »)
  au lieu de tout croiser.
- La boutique est un chantier à lui seul (plusieurs ADR : paiement, livraison, fiscalité) ; elle ne doit pas retarder les vagues 0 et 1.

## Questions ouvertes

1. Organisations côté Laravel et Wagtail : modèle maison commun (mêmes tables que Better Auth) ou paquets du marché
   (Laravel : Jetstream/Teams, Spatie ; Django : django-organizations) ?
2. Paiement : Stripe d'abord, puis lesquels (PayPal, Mollie, virement) ? Quels pays pour les taxes et la livraison ?
3. Cours : contenu texte et vidéo seulement, ou quiz et certificats dès la première version ?
4. Référence `polyweb` : le dépôt `polpotweb/polyweb` est introuvable (ni GitHub, ni cette machine) ; fournir le dossier ou
   un export pour reprendre ses modèles de cours.
