#!/usr/bin/env bash
# Génère (si absent) et sert le même site sur les 6 combinaisons, aux ports attendus par site_parity.py,
# site_auth.py et site_axe.py : 4401 Astro Starwind, 4402 Astro CSS, 4403 Laravel CSS, 4404 Wagtail CSS,
# 4405 Laravel Starwind, 4406 Wagtail Starwind. Toutes avec --auth et les 4 langues, sans --theme-* (palette par défaut).
#
# Usage : serve_combos.sh <dossier> [binaire alpharust]   (SITE_STACKS=clé1,clé2 pour n'en garder que certaines)
# Journaux : <dossier>/<combo>.log (génération) et <dossier>/<combo>.serve.log (serveur).
set -euo pipefail
DIR=$(mkdir -p "$1" && cd "$1" && pwd)
BIN=${2:-alpharust}
LANGS=fr,en,es,ar

want() { [[ -z "${SITE_STACKS:-}" || ",$SITE_STACKS," == *",$1,"* ]]; }

# Catcher SMTP local (https://mailpit.axllent.org/) : les 3 frameworks envoient ici (vérification, reset, contact).
start_mailpit() {
  if curl -sf -o /dev/null "http://127.0.0.1:8025/api/v1/info"; then
    echo "✔ Mailpit déjà sur le port 8025"
    return 0
  fi
  if command -v docker >/dev/null 2>&1; then
    echo "→ Mailpit (docker :1025 / UI :8025)"
    docker rm -f alpharust-mailpit >/dev/null 2>&1 || true
    docker run -d --rm --name alpharust-mailpit -p 1025:1025 -p 8025:8025 axllent/mailpit >/dev/null
  elif command -v mailpit >/dev/null 2>&1; then
    nohup mailpit -l 127.0.0.1:8025 -s 127.0.0.1:1025 > "$DIR/mailpit.log" 2>&1 &
  else
    echo "✘ Mailpit introuvable : installez Docker ou le binaire (https://mailpit.axllent.org/docs/install/)"
    exit 1
  fi
  for _ in $(seq 1 30); do
    curl -sf -o /dev/null "http://127.0.0.1:8025/api/v1/info" && { echo "✔ Mailpit sur le port 8025"; return 0; }
    sleep 1
  done
  echo "✘ Mailpit ne répond pas sur le port 8025"
  exit 1
}

start_mailpit

gen() { # combo framework options…
  local combo=$1 fw=$2; shift 2
  want "$combo" || return 0
  if [[ ! -f "$DIR/$combo/vitrine/.alpharust-project.json" ]]; then
    echo "→ génération $combo"
    "$BIN" generate "$fw" vitrine -p "$DIR/$combo/vitrine" --force --langs "$LANGS" --auth "$@" > "$DIR/$combo.log" 2>&1 \
      || { tail -n 40 "$DIR/$combo.log"; exit 1; }
  fi
}

serve() { # combo port commande…
  local combo=$1 port=$2; shift 2
  want "$combo" || return 0
  (cd "$DIR/$combo/vitrine" && nohup "$@" > "$DIR/$combo.serve.log" 2>&1 &)
  for _ in $(seq 1 60); do
    curl -s -o /dev/null "http://127.0.0.1:$port/" && { echo "✔ $combo sur le port $port"; return 0; }
    sleep 1
  done
  echo "✘ $combo ne répond pas sur le port $port"; tail -n 40 "$DIR/$combo.serve.log"; exit 1
}

gen astro-starwind astro --ui starwind --db sqlite
gen astro-css astro --ui concordia --db sqlite
gen laravel-css laravel --ui css
gen wagtail-css wagtail --ui css
gen laravel-starwind laravel --ui starwind
gen wagtail-starwind wagtail --ui starwind

# Wagtail : DEBUG=False (settings/local.py, lu en fin de dev.py) pour servir la vraie page 404 du site
# au lieu de la page technique de Django ; --insecure laisse runserver servir les fichiers statiques.
for combo in wagtail-css wagtail-starwind; do
  want "$combo" || continue
  echo "DEBUG = False" > "$DIR/$combo/vitrine/vitrine/settings/local.py"
done

serve astro-starwind 4401 env HOST=0.0.0.0 PORT=4401 BETTER_AUTH_URL=http://127.0.0.1:4401 SITE_URL=http://127.0.0.1:4401 node dist/server/entry.mjs
serve astro-css 4402 env HOST=0.0.0.0 PORT=4402 BETTER_AUTH_URL=http://127.0.0.1:4402 SITE_URL=http://127.0.0.1:4402 node dist/server/entry.mjs
serve laravel-css 4403 env APP_URL=http://127.0.0.1:4403 php artisan serve --host=127.0.0.1 --port=4403
serve wagtail-css 4404 env WAGTAILADMIN_BASE_URL=http://127.0.0.1:4404 .venv/bin/python manage.py runserver 127.0.0.1:4404 --noreload --insecure
serve laravel-starwind 4405 env APP_URL=http://127.0.0.1:4405 php artisan serve --host=127.0.0.1 --port=4405
serve wagtail-starwind 4406 env WAGTAILADMIN_BASE_URL=http://127.0.0.1:4406 .venv/bin/python manage.py runserver 127.0.0.1:4406 --noreload --insecure
