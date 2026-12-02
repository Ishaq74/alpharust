"""Parcours de compte sur les 6 combinaisons (comptes : --auth) : inscription, « Mon compte », déconnexion, erreurs,
connexion en anglais et en arabe (RTL), erreur en espagnol — dans un vrai navigateur (Astro refuse les POST d'une autre origine).

Usage : python site_auth.py <dossier-de-sortie>   (mêmes serveurs que site_parity.py)
Écrit <sortie>/auth-<combo>-<étape>.png et site-auth.json ; code de sortie 1 au premier écart.
"""
import asyncio, json, os, re, sys, time, urllib.parse, urllib.request
from playwright.async_api import async_playwright

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from site_parity import STACKS  # noqa: E402

MAILPIT = os.environ.get('MAILPIT_URL', 'http://127.0.0.1:8025')


def mailpit_verify_link(email, timeout=30):
    """Attend le message de vérification dans Mailpit et en extrait le lien (API v1 officielle)."""
    deadline = time.time() + timeout
    query = urllib.parse.quote(f'to:{email}')
    last = ''
    while time.time() < deadline:
        try:
            with urllib.request.urlopen(f'{MAILPIT}/api/v1/search?query={query}', timeout=5) as r:
                data = json.load(r)
        except OSError:
            time.sleep(0.5)
            continue
        msgs = data.get('messages') or []
        if msgs:
            mid = msgs[0].get('ID') or msgs[0].get('id')
            with urllib.request.urlopen(f'{MAILPIT}/api/v1/message/{mid}', timeout=5) as r:
                msg = json.load(r)
            html = ((msg.get('HTML') or '') + '\n' + (msg.get('Text') or '')).replace('&amp;', '&')
            last = html[:2000]
            links = re.findall(r'https?://[^\s"\'<>]+', html)
            for u in links:
                if re.search(r'verify', u, re.I):
                    return u
            m = re.search(r'href=["\']([^"\']*verify[^"\']*)["\']', html, re.I)
            if m:
                return m.group(1)

        time.sleep(0.5)
    raise RuntimeError(f'pas d\'e-mail de vérification pour {email} via {MAILPIT} : {last}')




async def run(stack, browser, out, stamp):
    key, _, base, _ = stack
    ctx = await browser.new_context(viewport={'width': 1280, 'height': 900})
    page = await ctx.new_page()
    email = f'ada-{key}-{stamp}@example.com'
    checks = []

    def check(name, ok, detail=''):
        checks.append({'step': name, 'ok': bool(ok), 'detail': detail})

    async def account_label():
        return (await page.locator('.site-header__account').inner_text()).strip()

    async def submit(values):
        for name, value in values.items():
            await page.fill(f'#auth-{name}', value)
        async with page.expect_navigation():
            await page.click('.site-auth form [type=submit]')

    await page.goto(base + '/')
    check('header: Connexion', await account_label() == 'Connexion', await account_label())
    await page.click('.site-header__account')
    check('lien -> /auth/sign-in', page.url.rstrip('/').endswith('/auth/sign-in'), page.url)
    await page.screenshot(path=f'{out}/auth-{key}-sign-in.png', full_page=True)
    await page.click('.site-auth__alt a')
    await submit({'name': 'Ada Lovelace', 'email': email, 'password': 'motdepasse'})
    check('inscription -> /auth/verify', '/auth/verify' in page.url, page.url)
    link = await asyncio.to_thread(mailpit_verify_link, email)
    # L'e-mail peut citer le port par défaut (ex. Astro 4321) : on rouvre le lien sur le serveur réellement servi.
    src, dst = urllib.parse.urlsplit(link), urllib.parse.urlsplit(base)
    link = urllib.parse.urlunsplit((dst.scheme, dst.netloc, src.path, src.query, src.fragment))
    check('e-mail de vérification reçu', bool(link), link)
    await page.goto(link)
    await page.goto(base + '/auth/dashboard')
    check('lien de vérification -> /auth/dashboard', page.url.rstrip('/').endswith('/auth/dashboard'), page.url)
    body = await page.inner_text('main')
    check('Mon compte : nom et e-mail', 'Ada Lovelace' in body and email in body, body[:120])
    check('header: Mon compte', await account_label() == 'Mon compte', await account_label())
    await page.screenshot(path=f'{out}/auth-{key}-dashboard.png', full_page=True)
    async with page.expect_navigation():
        await page.click('.site-auth form [type=submit]')
    check('déconnexion -> accueil', page.url.rstrip('/') == base, page.url)
    check('header: Connexion après déconnexion', await account_label() == 'Connexion', await account_label())
    await page.goto(base + '/auth/sign-up')
    await submit({'name': 'Ada', 'email': email, 'password': 'motdepasse'})
    # Laravel / Wagtail affichent l'erreur ; Better Auth (vérification obligatoire) renvoie
    # un succès générique vers /auth/verify pour ne pas révéler si l'adresse existe.
    alert = page.locator('.site-auth [data-slot=alert]')
    err = (await alert.inner_text()).strip() if await alert.count() else ''
    check(
        'inscription en double',
        'Un compte existe déjà avec cette adresse.' in err or '/auth/verify' in page.url,
        err or page.url,
    )
    await page.goto(base + '/auth/sign-up')
    await submit({'name': 'Bob', 'email': f'bob-{key}-{stamp}@example.com', 'password': 'court'})
    err = await page.locator('.site-auth [data-slot=alert]').inner_text()
    check('mot de passe trop court', '8 caractères' in err, err)
    await page.goto(base + '/en/auth/sign-in')
    await submit({'email': email, 'password': 'mauvais!'})
    err = await page.locator('.site-auth [data-slot=alert]').inner_text()
    check('EN : identifiants refusés', 'Incorrect e-mail or password.' in err, err)
    check('EN : e-mail ré-affiché', await page.input_value('#auth-email') == email)
    await page.screenshot(path=f'{out}/auth-{key}-sign-in-error-en.png', full_page=True)
    await submit({'email': email, 'password': 'motdepasse'})
    check('EN : connexion -> /en/auth/dashboard', page.url.rstrip('/').endswith('/en/auth/dashboard'), page.url)
    check('EN header: My account', await account_label() == 'My account', await account_label())
    # arabe (RTL) : déconnexion depuis /ar/auth/dashboard, erreur puis connexion
    await page.goto(base + '/ar/auth/dashboard')
    check('AR : page compte en RTL', await page.evaluate('document.documentElement.dir') == 'rtl')
    async with page.expect_navigation():
        await page.click('.site-auth form [type=submit]')
    check('AR : déconnexion -> /ar', page.url.rstrip('/').endswith('/ar'), page.url)
    check('AR header: تسجيل الدخول', await account_label() == 'تسجيل الدخول', await account_label())
    await page.goto(base + '/ar/auth/sign-in')
    await submit({'email': email, 'password': 'mauvais!'})
    err = await page.locator('.site-auth [data-slot=alert]').inner_text()
    check('AR : identifiants refusés', 'البريد الإلكتروني أو كلمة المرور غير صحيحة.' in err, err)
    await page.screenshot(path=f'{out}/auth-{key}-sign-in-error-ar.png', full_page=True)
    await submit({'email': email, 'password': 'motdepasse'})
    check('AR : connexion -> /ar/auth/dashboard', page.url.rstrip('/').endswith('/ar/auth/dashboard'), page.url)
    check('AR header: حسابي', await account_label() == 'حسابي', await account_label())
    await page.screenshot(path=f'{out}/auth-{key}-dashboard-ar.png', full_page=True)
    # espagnol : mot de passe trop court (déconnecté)
    async with page.expect_navigation():
        await page.click('.site-auth form [type=submit]')
    await page.goto(base + '/es/auth/sign-up')
    await submit({'name': 'Bob', 'email': f'bob-es-{key}-{stamp}@example.com', 'password': 'corta'})
    err = await page.locator('.site-auth [data-slot=alert]').inner_text()
    check('ES : mot de passe trop court', 'La contraseña debe tener al menos 8 caracteres.' in err, err)
    await ctx.close()
    return key, checks


async def main(out):
    os.makedirs(out, exist_ok=True)
    stamp = str(int(time.time()))
    async with async_playwright() as p:
        chrome = os.environ.get('CHROME', '/usr/bin/google-chrome')
        launch = {'args': ['--no-sandbox']}
        if chrome and os.path.exists(chrome):
            launch['executable_path'] = chrome
        browser = await p.chromium.launch(**launch)
        results = dict([await run(s, browser, out, stamp) for s in STACKS])
        await browser.close()
    json.dump(results, open(f'{out}/site-auth.json', 'w'), ensure_ascii=False, indent=1)
    bad = 0
    for key, checks in results.items():
        ko = [c for c in checks if not c['ok']]
        bad += len(ko)
        print(f"{key}: {len(checks) - len(ko)}/{len(checks)}" + ''.join(f"\n   ✗ {c['step']} : {c['detail']}" for c in ko))
    sys.exit(1 if bad else 0)


if __name__ == '__main__':
    asyncio.run(main(sys.argv[1]))
