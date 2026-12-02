# Généré par tools/dsgen/vitrine (spec.py) : même site qu’Astro et Laravel.
"""Processeur de contexte : ``site`` (navigation, pied de page, coordonnées, langues) pour base.html et les blocs.

Mêmes clés que src/lib/site.ts (Astro) et App\\Support\\SiteData (Laravel) : le balisage produit est identique.
Langues : internationalisation de Wagtail (pages et menus traduits, même ``translation_key``) ; les réglages et
libellés d'interface passent par gettext (layout/locale/<langue>/LC_MESSAGES/django.po).
"""
import json
import re
from datetime import date

from django.conf import settings
from django.utils.functional import SimpleLazyObject
from django.utils.safestring import mark_safe
from django.utils.translation import get_language, gettext
from wagtail.models import Locale, Site

from layout.models import FooterSettings, HeaderSettings
from site_settings.models import ContactSettings, OrganisationSettings, SocialMediaSettings

SOCIAL = [("github", "GitHub"), ("linkedin", "LinkedIn"), ("mastodon", "Mastodon")]
UI = {'skip': 'Aller au contenu', 'main_nav': 'Navigation principale', 'mobile_nav': 'Navigation mobile', 'theme': 'Changer de thème', 'open_menu': 'Ouvrir le menu', 'social': 'Réseaux sociaux', 'language': 'Langue', 'contact': 'Contact', 'more': 'En savoir plus', 'more_label': 'En savoir plus : ', 'details': 'Coordonnées', 'included': 'Ce qui est inclus', 'all_posts': 'Tous les articles', 'services': 'Services', 'blog': 'Blog', 'home': 'Accueil', 'not_found': 'Page introuvable', 'not_found_text': 'La page demandée n’existe pas ou a été déplacée.', 'back_home': 'Retour à l’accueil', 'required': 'Ce champ est obligatoire.', 'invalid_email': 'Adresse e-mail invalide.', 'sign_in': 'Connexion', 'sign_in_lead': 'Accédez à votre espace client.', 'sign_in_submit': 'Se connecter', 'sign_up': 'Créer un compte', 'sign_up_lead': 'Quelques secondes suffisent.', 'sign_up_submit': 'Créer mon compte', 'account': 'Mon compte', 'account_lead': 'Vous êtes connecté.', 'sign_out': 'Se déconnecter', 'field_name': 'Nom', 'field_email': 'E-mail', 'field_password': 'Mot de passe', 'no_account': 'Pas encore de compte ?', 'have_account': 'Déjà inscrit ?', 'err_credentials': 'E-mail ou mot de passe incorrect.', 'err_exists': 'Un compte existe déjà avec cette adresse.', 'err_password': 'Le mot de passe doit contenir au moins 8 caractères.', 'err_required': 'Tous les champs sont obligatoires.', 'err_generic': 'Une erreur est survenue, réessayez.', 'forgot': 'Mot de passe oublié ?', 'forgot_lead': 'Indiquez votre e-mail : nous vous enverrons un lien de réinitialisation.', 'forgot_submit': 'Envoyer le lien', 'forgot_sent': 'Si un compte existe pour cette adresse, un e-mail vient de partir.', 'reset': 'Nouveau mot de passe', 'reset_lead': 'Choisissez un mot de passe d’au moins 8 caractères.', 'reset_submit': 'Enregistrer le mot de passe', 'reset_done': 'Votre mot de passe a été mis à jour. Vous pouvez vous connecter.', 'verify': 'Vérifiez votre e-mail', 'verify_lead': 'Nous vous avons envoyé un lien de confirmation. Consultez votre boîte de réception.', 'verify_resend': 'Renvoyer l’e-mail', 'verify_sent': 'Un nouveau lien de confirmation a été envoyé.', 'verify_ok': 'Votre adresse e-mail est confirmée.', 'field_password_confirm': 'Confirmer le mot de passe', 'err_unverified': 'Confirmez votre e-mail avant de vous connecter.', 'mail_subject': 'Nouveau message depuis le site', 'menu_main': 'Principal'}
# Libellé du sélecteur et sens d'écriture de chaque langue (vitrine/locales) ; les langues servies sont settings.LANGUAGES.
LOCALES = {'fr': {'label': 'FR', 'dir': 'ltr'}, 'en': {'label': 'EN', 'dir': 'ltr'}, 'es': {'label': 'ES', 'dir': 'ltr'}, 'ar': {'label': 'AR', 'dir': 'rtl'}}
# Open Graph (og:locale) de chaque langue, comme Astro (src/data/locales) et Laravel (config/site.php).
OG_LOCALES = {'fr': 'fr_FR', 'en': 'en_US', 'es': 'es_ES', 'ar': 'ar_AR'}


def locale_code():
    code = (get_language() or settings.LANGUAGE_CODE).split("-")[0]
    return code if code in dict(settings.LANGUAGES) else settings.LANGUAGE_CODE


def prefix(code):
    return "" if code == settings.LANGUAGE_CODE else "/" + code


def href(url, code=None):
    """Adresse interne au format Wagtail (barre finale) ; les chemins de la spec reçoivent le préfixe de langue."""
    if not url or re.match(r"^[a-z]+:", url):
        return url or "/"
    return "/" + url.strip("/") + "/" if url != "/" else "/"


def localize(url):
    """Chemin de la spec (`/contact`) dans la langue active (`/en/contact/`) ; adresses externes inchangées."""
    if not url or re.match(r"^[a-z]+:", url):
        return url
    code = locale_code()
    if code != settings.LANGUAGE_CODE and not (url + "/").startswith("/" + code + "/"):
        url = "/" + code + ("" if url == "/" else url)
    return href(url)


def home_url(code=None):
    return prefix(code or locale_code()) + "/"


def current(url, path):
    """'page' (page exacte), 'true' (rubrique) ou None — même règle que les autres frameworks."""
    u, p = href(url), href(path)
    if p == u:
        return "page"
    return "true" if u != home_url() and p.startswith(u) else None


def link(label, url, path=None):
    out = {"label": label, "url": href(url)}
    if path is not None:
        out["current"] = current(url, path)
    return out


def localized_url(page):
    return page.localized.url if page else None


def services(path=None):
    from service.models import ServicePage

    pages = ServicePage.objects.live().filter(locale=Locale.get_active()).order_by("path")
    return [link(p.title, p.url, path) for p in pages]


def menu_links(menu, path=None):
    return [link(i.label, i.get_url(), path) for i in menu.items.filter(parent__isnull=True)] if menu else []


def unprefixed(path):
    for code, _ in settings.LANGUAGES:
        if code != settings.LANGUAGE_CODE and (path == "/" + code + "/" or path.startswith("/" + code + "/")):
            return path[len(code) + 1:] or "/"
    return path


def build_site(request):
    path = request.path
    code = locale_code()
    wsite = Site.find_for_request(request)
    header = HeaderSettings.load(request_or_site=request)
    footer = FooterSettings.load(request_or_site=request)
    org = OrganisationSettings.load(request_or_site=request)
    contact = ContactSettings.load(request_or_site=request)
    social = SocialMediaSettings.load(request_or_site=request)
    name = wsite.site_name if wsite and wsite.site_name else "@@title@@"
    main_menu = header.selected_menu.localized if header.selected_menu else None
    nav = []
    if main_menu:
        for item in main_menu.items.filter(parent__isnull=True):
            children = [link(c.label, c.get_url(), path) for c in item.children.all().order_by("sort_order")]
            nav.append({**link(item.label, item.get_url(), path), "children": children or None})
    columns = []
    for menu in (footer.selected_menu_1, None, footer.selected_menu_2):
        if menu is None and footer.services_title:
            columns.append({"title": gettext(footer.services_title), "links": [link(s["label"], s["url"]) for s in services()]})
        elif menu is not None:
            menu = menu.localized
            columns.append({"title": menu.title, "links": menu_links(menu)})
    rest = unprefixed(path)
    copyright = gettext(org.copyright) if org.copyright else ""
    return {
        "locale": code,
@@if auth@@
        "account": account(request),
@@else@@
        "account": None,
@@end@@
        "dir": LOCALES.get(code, {}).get("dir", "ltr"),
        "multilingual": len(settings.LANGUAGES) > 1,
        "sheet_side": "left" if LOCALES.get(code, {}).get("dir") == "rtl" else "right",
        "languages": [
            {"code": c, "label": LOCALES.get(c, {}).get("label", c.upper()), "name": n, "flag": f"flag-{c}", "url": prefix(c) + rest, "current": "page" if c == code else None}
            for c, n in settings.LANGUAGES
        ],
        "ui": {k: gettext(v) for k, v in UI.items()},
        "name": name,
        "initial": name[:1].upper(),
        "tagline": gettext(org.tagline) if org.tagline else "",
        "description": gettext(org.description) if org.description else "",
        "home_url": home_url(code),
        "cta": link(gettext(header.cta_label) if header.cta_label else "", localized_url(header.cta_page) or home_url(code)),
        "nav": nav,
        "footer": columns,
        "social": [
            {"label": label, "url": getattr(social, key), "icon": key} for key, label in SOCIAL if getattr(social, key)
        ],
        "contact": {
            "email": contact.email,
            "email_url": f"mailto:{contact.email}",
            "phone": contact.phone,
            "phone_url": "tel:" + re.sub(r"\s+", "", contact.phone),
            "address": gettext(contact.address) if contact.address else "",
            "hours": gettext(contact.hours) if contact.hours else "",
        },
        "year": date.today().year,
        "copyright": copyright,
        "copyright_line": f"© {date.today().year} {name} · {copyright}",
    }


@@if auth@@
AUTH_ROUTES = {'sign_in': '/auth/sign-in', 'sign_up': '/auth/sign-up', 'account': '/auth/dashboard', 'forgot': '/auth/forgot', 'reset': '/auth/reset', 'verify': '/auth/verify'}


def account(request):
    """Lien de l'en-tête : « Mon compte » une fois connecté, sinon « Connexion »."""
    if request.user.is_authenticated:
        return {"url": localize(AUTH_ROUTES["account"]), "label": gettext(UI["account"])}
    return {"url": localize(AUTH_ROUTES["sign_in"]), "label": gettext(UI["sign_in"])}


@@end@@
def json_ld(data):
    """JSON-LD sûr dans <script> : < > & échappés (comme JSON_HEX_TAG côté Laravel et l'échappement d'Astro)."""
    text = json.dumps(data, ensure_ascii=False)
    return mark_safe(text.replace("<", "\\u003c").replace(">", "\\u003e").replace("&", "\\u0026"))


def build_seo(request, site):
    """Adresse canonique (sans paramètres), alternatives hreflang (+ x-default), og:locale, JSON-LD Organization."""
    code = locale_code()
    rest = unprefixed(request.path)
    alternates = []
    if len(settings.LANGUAGES) > 1:
        alternates = [{"hreflang": c, "href": request.build_absolute_uri(prefix(c) + rest)} for c, _ in settings.LANGUAGES]
        alternates.append({"hreflang": "x-default", "href": request.build_absolute_uri(prefix(settings.LANGUAGE_CODE) + rest)})
    organization = {
        "@context": "https://schema.org",
        "@type": "Organization",
        "name": site["name"],
        "url": request.build_absolute_uri("/"),
        "description": site["description"],
        "email": site["contact"]["email"],
        "telephone": site["contact"]["phone"],
        "address": site["contact"]["address"],
        "sameAs": [s["url"] for s in site["social"]],
    }
    return {
        "canonical": request.build_absolute_uri(request.path),
        "alternates": alternates,
        "og_locale": OG_LOCALES.get(code, code),
        "organization": json_ld(organization),
    }


def site(request):
    data = SimpleLazyObject(lambda: build_site(request))
    return {"site": data, "seo": SimpleLazyObject(lambda: build_seo(request, data))}
