@@meta when=auth@@
# Généré par tools/dsgen/vitrine (spec.py) : même site qu’Astro et Laravel.
"""Comptes du site avec l'authentification de Django (django.contrib.auth).

Pages servies par HomePage (RoutablePageMixin : /auth/sign-in/, /auth/sign-up/, /auth/dashboard/ dans chaque langue) ;
mêmes données, contrôles et messages qu'Astro (Better Auth) et Laravel (Fortify).
"""
import re

from django.conf import settings
from django.contrib.auth import authenticate, get_user_model, login, logout
from django.contrib.auth.tokens import default_token_generator
from django.core.mail import EmailMultiAlternatives
from django.http import HttpResponseRedirect
from django.template.response import TemplateResponse
from django.utils.encoding import force_bytes, force_str
from django.utils.http import urlsafe_base64_decode, urlsafe_base64_encode
from django.utils.translation import gettext

from layout.context_processors import AUTH_ROUTES, UI, localize
@@if smtp@@
from layout.site_mail import reset_password, verify_email
@@end@@

AUTH_FIELDS = {'sign_in': [('email', 'email', 'email'), ('password', 'password', 'current-password')], 'sign_up': [('name', 'text', 'name'), ('email', 'email', 'email'), ('password', 'password', 'new-password')], 'forgot': [('email', 'email', 'email')], 'reset': [('password', 'password', 'new-password'), ('password_confirm', 'password', 'new-password')], 'verify': [('email', 'email', 'email')]}
PASSWORD_MIN = 8
EMAIL = re.compile(r"^[^\s@]+@[^\s@]+\.[^\s@]+$")


def ui(key):
    return gettext(UI[key])


def _user_from_uid(uidb64):
    try:
        return get_user_model().objects.get(pk=force_str(urlsafe_base64_decode(uidb64)))
    except (TypeError, ValueError, OverflowError, get_user_model().DoesNotExist):
        return None


def _send_site_mail(to, payload):
    if not to:
        return
    msg = EmailMultiAlternatives(
        subject=payload["subject"],
        body=payload["text"],
        from_email=getattr(settings, "DEFAULT_FROM_EMAIL", None) or None,
        to=[to],
    )
    msg.attach_alternative(payload["html"], "text/html")
    msg.send()


def _site_name():
    return getattr(settings, "WAGTAIL_SITE_NAME", None) or "Site"


@@if smtp@@
def _send_verify(request, user):
    uid = urlsafe_base64_encode(force_bytes(user.pk))
    token = default_token_generator.make_token(user)
    url = request.build_absolute_uri(localize(f"{AUTH_ROUTES['verify']}/{uid}/{token}"))
    locale = (getattr(request, "LANGUAGE_CODE", None) or "fr").split("-")[0]
    _send_site_mail(user.email, verify_email(locale, _site_name(), user.first_name or user.email, url))


def _send_reset(request, email):
    user = get_user_model().objects.filter(username=email, is_active=True).first()
    if user is None:
        return
    uid = urlsafe_base64_encode(force_bytes(user.pk))
    token = default_token_generator.make_token(user)
    url = request.build_absolute_uri(localize(f"{AUTH_ROUTES['reset']}/{uid}/{token}"))
    locale = (getattr(request, "LANGUAGE_CODE", None) or "fr").split("-")[0]
    _send_site_mail(user.email, reset_password(locale, _site_name(), user.first_name or user.email, url))
@@end@@


def auth_page(kind, error=None, values=None, notice=None):
    """Connexion / inscription / mot de passe / vérification : le mot de passe n'est jamais ré-affiché."""
    values = values or {}
    other = "sign_in" if kind == "sign_up" else "sign_up"
    back = kind in ("forgot", "reset", "verify")
    return {
        "title": ui(kind),
        "lead": ui(kind + "_lead"),
        "submit": ui("verify_resend") if kind == "verify" else ui(kind + "_submit"),
        "error": error,
        "notice": notice,
        "token": values.get("token", ""),
        "action": localize(AUTH_ROUTES[kind]),
        "fields": [
            {"name": n, "type": t, "autocomplete": a, "id": f"auth-{n}", "label": ui(f"field_{n}"),
             "value": "" if t == "password" else values.get(n, "")}
            for n, t, a in AUTH_FIELDS[kind]
        ],
        "forgot_url": localize(AUTH_ROUTES["forgot"]) if kind == "sign_in" else "",
        "forgot_label": ui("forgot") if kind == "sign_in" else "",
        "alt_text": ui("have_account") if back else ui("no_account" if kind == "sign_in" else "have_account"),
        "alt_label": ui("sign_in") if back else ui(other),
        "alt_url": localize(AUTH_ROUTES["sign_in" if back else other]),
    }


def validate(kind, values):
    """Mêmes règles, dans le même ordre, qu'Astro et Laravel : libellé d'erreur ou None."""
    def v(k):
        return (values.get(k) or "").strip()

    if any(not v(n) for n, _, _ in AUTH_FIELDS[kind]):
        return ui("err_required")
    if kind != "reset" and not EMAIL.match(v("email")):
        return ui("invalid_email")
    if kind in ("sign_up", "reset") and len(values.get("password") or "") < PASSWORD_MIN:
        return ui("err_password")
    if kind == "reset" and (values.get("password") or "") != (values.get("password_confirm") or ""):
        return ui("err_password")
    return None


def render(request, template, page, error=None):
    return TemplateResponse(request, template, {"page": page}, status=422 if error else 200)


def done(request, route="account"):
    return HttpResponseRedirect(localize(AUTH_ROUTES[route]))


def sign_in(request):
    if request.user.is_authenticated:
        return done(request)
    error, values, notice = None, {}, None
    if request.GET.get("reset") == "1":
        notice = ui("reset_done")
    if request.method == "POST":
        values = request.POST
        error = validate("sign_in", values)
        if not error:
            email = values["email"].strip().lower()
            user = authenticate(request, username=email, password=values["password"])
            if user is not None:
                login(request, user)
                return done(request)
@@if smtp@@
            existing = get_user_model().objects.filter(username=email).first()
            if existing and existing.check_password(values["password"]) and not existing.is_active:
                error = ui("err_unverified")
            else:
                error = ui("err_credentials")
@@else@@
            error = ui("err_credentials")
@@end@@
    return render(request, "layout/auth.html", auth_page("sign_in", error, values, notice), error)


def sign_up(request):
    if request.user.is_authenticated:
        return done(request)
    error, values = None, {}
    if request.method == "POST":
        values = request.POST
        error = validate("sign_up", values)
        if not error:
            email = values["email"].strip().lower()
            users = get_user_model().objects
            if users.filter(username=email).exists() or users.filter(email=email).exists():
                error = ui("err_exists")
            else:
@@if smtp@@
                user = users.create_user(
                    username=email, email=email, password=values["password"], first_name=values["name"].strip()[:150],
                    is_active=False,
                )
                _send_verify(request, user)
                return done(request, "verify")
@@else@@
                user = users.create_user(
                    username=email, email=email, password=values["password"], first_name=values["name"].strip()[:150]
                )
                login(request, user, backend="django.contrib.auth.backends.ModelBackend")
                return done(request)
@@end@@
    return render(request, "layout/auth.html", auth_page("sign_up", error, values), error)


def forgot(request):
    if request.user.is_authenticated:
        return done(request)
    notice = None
    values = {}
    if request.method == "POST":
        values = request.POST
        error = validate("forgot", values)
        if error:
            return render(request, "layout/auth.html", auth_page("forgot", error, values), error)
@@if smtp@@
        _send_reset(request, values.get("email", "").strip().lower())
@@end@@
        notice = ui("forgot_sent")
    return render(request, "layout/auth.html", auth_page("forgot", None, values, notice))


def reset(request, uidb64=None, token=None):
    if request.user.is_authenticated:
        return done(request)
    uidb64 = uidb64 or request.POST.get("uidb64") or request.GET.get("uidb64")
    token = token or request.POST.get("token") or request.GET.get("token")
    error, values = None, {"token": token or "", "uidb64": uidb64 or ""}
    if request.method == "POST":
        values = request.POST
        error = validate("reset", values)
        if not error:
@@if smtp@@
            user = _user_from_uid(values.get("uidb64") or uidb64)
            if user is None or not default_token_generator.check_token(user, values.get("token") or token or ""):
                error = ui("err_generic")
            else:
                user.set_password(values["password"])
                user.save(update_fields=["password"])
                return HttpResponseRedirect(localize(AUTH_ROUTES["sign_in"]) + "?reset=1")
@@else@@
            error = ui("err_generic")
@@end@@
    page = auth_page("reset", error, values)
    if uidb64 and token:
        page["action"] = localize(AUTH_ROUTES["reset"] + "/" + uidb64 + "/" + token)
    else:
        page["action"] = localize(AUTH_ROUTES["reset"])
    return render(request, "layout/auth.html", page, error)


def verify(request, uidb64=None, token=None):
    notice = None
    error = None
    values = {}
@@if smtp@@
    uidb64 = uidb64 or request.GET.get("uidb64")
    token = token or request.GET.get("token")
    if uidb64 and token:
        user = _user_from_uid(uidb64)
        if user is not None and default_token_generator.check_token(user, token):
            if not user.is_active:
                user.is_active = True
                user.save(update_fields=["is_active"])
            login(request, user, backend="django.contrib.auth.backends.ModelBackend")
            notice = ui("verify_ok")
            return HttpResponseRedirect(localize(AUTH_ROUTES["verify"]) + "?ok=1")
        error = ui("err_generic")
    if request.GET.get("ok") == "1":
        notice = ui("verify_ok")
    if request.method == "POST":
        values = request.POST
        error = validate("verify", values)
        if not error:
            user = get_user_model().objects.filter(username=values["email"].strip().lower()).first()
            if user is not None and not user.is_active:
                _send_verify(request, user)
            notice = ui("verify_sent")
            error = None
@@end@@
    return render(request, "layout/auth.html", auth_page("verify", error, values, notice), error)


def account(request):
    """« Mon compte » ; son formulaire POST déconnecte."""
    if not request.user.is_authenticated:
        return HttpResponseRedirect(localize(AUTH_ROUTES["sign_in"]))
    if request.method == "POST":
        logout(request)
        return HttpResponseRedirect(localize("/"))
    user = request.user
    page = {
        "title": ui("account"),
        "lead": ui("account_lead"),
        "name": user.first_name or user.get_username(),
        "email": user.email,
        "logout_action": localize(AUTH_ROUTES["account"]),
    }
    return render(request, "layout/account.html", page)
