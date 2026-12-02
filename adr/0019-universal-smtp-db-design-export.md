# ADR 0019 — v0.4.0 : SMTP universel, bases officielles, design sans blocage et export ZIP

## Statut

Accepté (complète les ADR 0011, 0012, 0015 et 0016)

## Contexte

Après v0.3.0, un projet généré restait bloqué dès qu'on sortait du couple « SQLite ou Postgres / kit CSS ou Starwind / pas de courrier réel ».
L'objectif est le même que pour le SMTP d'atomic : **n'importe lequel des trois frameworks, n'importe quelle base officielle, n'importe quel design, n'importe quel SMTP**, sans inventer d'API propriétaire.

## Décision

1. **Un SMTP, trois piles.** On ne configure que le relais SMTP (hôte, port, STARTTLS ou TLS implicite, identifiant, expéditeur). Les hooks officiels font le reste : Nodemailer et les callbacks Better Auth (`sendVerificationEmail`, `sendResetPassword`) côté Astro ; `MAIL_*` et Fortify (`emailVerification`, `resetPasswords`, `MustVerifyEmail`, `toMailUsing`) côté Laravel ; `EMAIL_*` et `default_token_generator` côté Django/Wagtail (Django n'a pas de vérification d'inscription intégrée : le compte est créé inactif jusqu'au lien). Le mot de passe ne transite jamais par la CLI.
2. **Préréglages documentés par l'éditeur** : Mailpit (1025, sans auth ni TLS, UI 8025) pour le développement, puis Gmail, Brevo, Mailgun, SES, Resend SMTP et OVH. Mailpit est le défaut dès qu'il y a des comptes ou un contact, sauf `--smtp none`.
3. **Bases = pilotes officiels seulement.** Astro/Drizzle : SQLite, PostgreSQL, MySQL (`mysql2`), libSQL/Turso (`@libsql/client`, dialecte Better Auth `sqlite`). Laravel : sqlite, mysql, mariadb, pgsql, sqlsrv. Wagtail : sqlite, postgres, mysql (`psycopg`, `mysqlclient`). Oracle Django n'est pas proposé : le client est lourd et rarement utile en développement. Chaque option existe dans la CLI, l'assistant et la GUI.
4. **`--ui none` ne bloque plus le site.** Sans drapeau `--ui`, Laravel et Wagtail restent un squelette nu. Avec `--ui none`, le site vitrine est généré sans catalogue de composants ; `--auth`, `--langs`, `--icons` et `--theme-*` sont acceptés. Les kits Starwind et CSS pur restent les deux catalogues fournis.
5. **Export ZIP** après une génération réussie (`GET /api/jobs/{id}/zip`) : l'archive omet les dépendances installées, les fichiers de bases et les secrets `.env`, et conserve `.env.example`.
6. **Preuves en CI** : un run PostgreSQL et un run MySQL par framework ; un job Mailpit qui joue le parcours inscription → e-mail de vérification → lien sur les trois frameworks. La parité nocturne réutilise Mailpit et `site_auth.py`.

## Conséquences

- Ajouter un moteur ou un kit se fait par l'énumération officielle, les templates et les trois interfaces (voir `docs/generators.md`).
- Les tests unitaires Laravel/Wagtail utilisent `Notification::fake` / `mail.outbox` ; le parcours réel passe par Mailpit.
- La publication crates.io n'est toujours pas faite (jeton du propriétaire).
