"""Modèles d'e-mails transactionnels partagés (vérification, mot de passe, contact).

Source unique, comme le module SMTP d'atomic : un layout HTML compatible clients de messagerie
(tableaux, styles en ligne, dir RTL), traductions fr/en/es/ar, versions texte. Chaque écrivain
de framework (Astro / Laravel / Wagtail) rend le même contenu avec son mécanisme officiel.
"""
from __future__ import annotations

from .i18n import CODES

# Textes des e-mails : calqués sur atomic (verify / reset / contact), {site} à la place du nom de marque.
MAIL = {
    "fr": {
        "fallback": "Si le bouton ne fonctionne pas, copiez ce lien dans votre navigateur :",
        "footer": "Cet e-mail a été envoyé automatiquement par {site}. Merci de ne pas y répondre.",
        "verify_subject": "Confirmez votre adresse e-mail",
        "verify_heading": "Confirmez votre e-mail",
        "verify_greeting": "Bonjour {name},",
        "verify_body": "Merci d'avoir créé votre compte. Confirmez votre adresse e-mail en cliquant sur le bouton ci-dessous.",
        "verify_button": "Vérifier mon e-mail",
        "verify_ignore": "Si vous n'avez pas créé de compte sur {site}, ignorez simplement cet e-mail.",
        "reset_subject": "Réinitialisez votre mot de passe",
        "reset_heading": "Réinitialisation du mot de passe",
        "reset_greeting": "Bonjour {name},",
        "reset_body": "Nous avons reçu une demande de réinitialisation de votre mot de passe. Cliquez sur le bouton ci-dessous pour en choisir un nouveau.",
        "reset_button": "Réinitialiser le mot de passe",
        "reset_expiry": "Ce lien expirera dans 1 heure.",
        "reset_ignore": "Si vous n'avez pas demandé cette réinitialisation, ignorez cet e-mail. Votre mot de passe restera inchangé.",
        "contact_subject": "Nouveau message de contact",
        "contact_heading": "Nouveau message depuis le formulaire de contact",
        "contact_footer": "Ce message a été envoyé via le formulaire de contact du site.",
        "field_name": "Nom",
        "field_email": "E-mail",
        "field_message": "Message",
    },
    "en": {
        "fallback": "If the button doesn't work, copy and paste this link into your browser:",
        "footer": "This email was sent automatically by {site}. Please do not reply.",
        "verify_subject": "Verify your email address",
        "verify_heading": "Verify your email",
        "verify_greeting": "Hi {name},",
        "verify_body": "Thanks for creating your account. Please verify your email address by clicking the button below.",
        "verify_button": "Verify my email",
        "verify_ignore": "If you didn't create an account on {site}, you can safely ignore this email.",
        "reset_subject": "Reset your password",
        "reset_heading": "Password reset",
        "reset_greeting": "Hi {name},",
        "reset_body": "We received a request to reset your password. Click the button below to choose a new one.",
        "reset_button": "Reset password",
        "reset_expiry": "This link will expire in 1 hour.",
        "reset_ignore": "If you didn't request this reset, please ignore this email. Your password will remain unchanged.",
        "contact_subject": "New contact message",
        "contact_heading": "New message from the contact form",
        "contact_footer": "This message was sent via the website contact form.",
        "field_name": "Name",
        "field_email": "Email",
        "field_message": "Message",
    },
    "es": {
        "fallback": "Si el botón no funciona, copia este enlace en tu navegador:",
        "footer": "Este correo lo ha enviado automáticamente {site}. Por favor, no respondas.",
        "verify_subject": "Confirma tu dirección de correo",
        "verify_heading": "Confirma tu correo",
        "verify_greeting": "Hola {name},",
        "verify_body": "Gracias por crear tu cuenta. Confirma tu dirección de correo haciendo clic en el botón.",
        "verify_button": "Verificar mi correo",
        "verify_ignore": "Si no has creado una cuenta en {site}, puedes ignorar este correo.",
        "reset_subject": "Restablece tu contraseña",
        "reset_heading": "Restablecimiento de contraseña",
        "reset_greeting": "Hola {name},",
        "reset_body": "Hemos recibido una solicitud para restablecer tu contraseña. Haz clic en el botón para elegir una nueva.",
        "reset_button": "Restablecer la contraseña",
        "reset_expiry": "Este enlace caducará en 1 hora.",
        "reset_ignore": "Si no has solicitado este restablecimiento, ignora este correo. Tu contraseña no cambiará.",
        "contact_subject": "Nuevo mensaje de contacto",
        "contact_heading": "Nuevo mensaje del formulario de contacto",
        "contact_footer": "Este mensaje se envió a través del formulario de contacto del sitio.",
        "field_name": "Nombre",
        "field_email": "Correo",
        "field_message": "Mensaje",
    },
    "ar": {
        "fallback": "إذا لم يعمل الزر، انسخ هذا الرابط إلى متصفحك:",
        "footer": "أُرسل هذا البريد تلقائيًا من {site}. يُرجى عدم الرد عليه.",
        "verify_subject": "أكّد عنوان بريدك الإلكتروني",
        "verify_heading": "تأكيد البريد الإلكتروني",
        "verify_greeting": "مرحبًا {name}،",
        "verify_body": "شكرًا لإنشاء حسابك. يُرجى تأكيد بريدك الإلكتروني بالنقر على الزر أدناه.",
        "verify_button": "تأكيد بريدي الإلكتروني",
        "verify_ignore": "إذا لم تُنشئ حسابًا على {site}، يمكنك تجاهل هذه الرسالة.",
        "reset_subject": "إعادة تعيين كلمة المرور",
        "reset_heading": "إعادة تعيين كلمة المرور",
        "reset_greeting": "مرحبًا {name}،",
        "reset_body": "تلقّينا طلبًا لإعادة تعيين كلمة المرور. انقر على الزر أدناه لاختيار كلمة مرور جديدة.",
        "reset_button": "إعادة تعيين كلمة المرور",
        "reset_expiry": "تنتهي صلاحية هذا الرابط خلال ساعة واحدة.",
        "reset_ignore": "إذا لم تطلب إعادة التعيين، تجاهل هذه الرسالة. ستبقى كلمة المرور دون تغيير.",
        "contact_subject": "رسالة اتصال جديدة",
        "contact_heading": "رسالة جديدة من نموذج الاتصال",
        "contact_footer": "أُرسلت هذه الرسالة عبر نموذج الاتصال في الموقع.",
        "field_name": "الاسم",
        "field_email": "البريد الإلكتروني",
        "field_message": "الرسالة",
    },
}


def _check():
    keys = set(MAIL["fr"])
    for code, d in MAIL.items():
        missing = keys - set(d)
        extra = set(d) - keys
        if missing or extra:
            raise SystemExit(f"email.MAIL[{code}] clés en trop ou manquantes : {missing or extra}")
    for loc in CODES:
        if loc not in MAIL:
            raise SystemExit(f"pas de textes d'e-mail pour la langue {loc}")


_check()

import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))


def _repo_root():
    return os.path.abspath(os.path.join(HERE, '..', '..', '..'))


def write_all():
    """Écrit les modules d'e-mail des 3 frameworks (appelé par gen_ds / vitrine.write)."""
    root = _repo_root()
    layers = os.path.join(root, 'templates', 'layers')
    _write_astro(os.path.join(layers, 'platform', 'src', 'lib', 'smtp'))
    # Laravel / Wagtail : ajoutés progressivement ; les chaînes MAIL restent la source unique.


def _write_astro(out):
    os.makedirs(out, exist_ok=True)
    strings = json.dumps(MAIL, ensure_ascii=False, indent=2)
    # Le JSON est une expression TS valide (clés entre quotes).
    body = """@@meta when=smtp@@
/** Textes des e-mails transactionnels (fr, en, es, ar) — générés depuis tools/dsgen/vitrine/email.py. */
export type MailLocale = 'fr' | 'en' | 'es' | 'ar';

export const MAIL = %s as const;

export function mailStrings(locale: string): (typeof MAIL)['fr'] {
  return MAIL[(locale in MAIL ? locale : 'fr') as MailLocale];
}

function esc(s: string): string {
  return s
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/\"/g, '&quot;')
    .replace(/'/g, '&#39;');
}

function fill(tpl: string, vars: Record<string, string>): string {
  return tpl.replace(/\\{(\\w+)\\}/g, (_, k) => vars[k] ?? '');
}

const RTL = new Set(['ar']);

export function renderLayout(opts: {
  locale: string;
  site: string;
  heading: string;
  greeting: string;
  body: string;
  buttonText?: string;
  buttonUrl?: string;
  extra?: string;
  footnote: string;
}): { subject?: string; html: string; text: string } {
  const t = mailStrings(opts.locale);
  const dir = RTL.has(opts.locale) ? 'rtl' : 'ltr';
  const align = dir === 'rtl' ? 'right' : 'left';
  const h = esc(opts.heading);
  const g = esc(opts.greeting);
  const b = esc(opts.body);
  const btn = esc(opts.buttonText ?? '');
  const url = esc(opts.buttonUrl ?? '');
  const fn = esc(opts.footnote);
  const ex = opts.extra ? esc(opts.extra) : '';
  const fallback = esc(t.fallback);
  const footer = esc(fill(t.footer, { site: opts.site }));
  const button = url && btn ? `
          <table role="presentation" cellpadding="0" cellspacing="0" width="100%%" style="margin:0 0 28px">
            <tr><td align="center">
              <a href="${url}" style="display:inline-block;padding:14px 36px;background-color:#4f46e5;color:#ffffff;font-size:15px;font-weight:600;font-family:-apple-system,BlinkMacSystemFont,'Segoe UI',Roboto,sans-serif;text-decoration:none;border-radius:8px;line-height:1;text-align:center">${btn}</a>
            </td></tr>
          </table>
          <table role="presentation" cellpadding="0" cellspacing="0" width="100%%" style="background-color:#f8fafc;border-radius:8px;margin:0 0 20px">
            <tr><td style="padding:16px">
              <p style="margin:0 0 6px;font-size:12px;color:#64748b;font-family:-apple-system,BlinkMacSystemFont,'Segoe UI',Roboto,sans-serif;text-align:${align}">${fallback}</p>
              <p style="margin:0;font-size:12px;color:#4f46e5;font-family:-apple-system,BlinkMacSystemFont,'Segoe UI',Roboto,sans-serif;word-break:break-all;text-align:${align}">${url}</p>
            </td></tr>
          </table>` : '';
  const html = `<!DOCTYPE html>
<html lang="${esc(opts.locale)}" dir="${dir}">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width,initial-scale=1">
  <title>${h}</title>
</head>
<body style="margin:0;padding:0;background-color:#f8fafc">
  <table role="presentation" width="100%%" cellpadding="0" cellspacing="0" style="background-color:#f8fafc">
    <tr><td style="padding:40px 16px" align="center">
      <table role="presentation" width="100%%" cellpadding="0" cellspacing="0" style="max-width:520px;background-color:#ffffff;border-radius:16px;border:1px solid #e2e8f0;overflow:hidden">
        <tr><td style="height:4px;background-color:#4f46e5" aria-hidden="true"></td></tr>
        <tr><td style="padding:32px 40px 0;text-align:center;font-size:20px;font-weight:700;color:#0f172a;font-family:-apple-system,BlinkMacSystemFont,'Segoe UI',Roboto,sans-serif">${esc(opts.site)}</td></tr>
        <tr><td style="padding:32px 40px">
          <h1 style="margin:0 0 20px;font-size:24px;font-weight:700;color:#0f172a;font-family:-apple-system,BlinkMacSystemFont,'Segoe UI',Roboto,sans-serif;text-align:${align}">${h}</h1>
          <p style="margin:0 0 8px;font-size:15px;font-weight:600;color:#0f172a;font-family:-apple-system,BlinkMacSystemFont,'Segoe UI',Roboto,sans-serif;text-align:${align}">${g}</p>
          <p style="margin:0 0 28px;font-size:15px;color:#475569;font-family:-apple-system,BlinkMacSystemFont,'Segoe UI',Roboto,sans-serif;text-align:${align};line-height:1.6">${b}</p>
          ${button}
          ${ex ? `<p style="margin:0 0 20px;font-size:13px;color:#94a3b8;font-family:-apple-system,BlinkMacSystemFont,'Segoe UI',Roboto,sans-serif;text-align:center">${ex}</p>` : ''}
          <hr style="border:none;border-top:1px solid #e2e8f0;margin:0 0 20px">
          <p style="margin:0;font-size:13px;color:#94a3b8;font-family:-apple-system,BlinkMacSystemFont,'Segoe UI',Roboto,sans-serif;text-align:${align}">${fn}</p>
        </td></tr>
        <tr><td style="padding:0 40px 28px;text-align:center;font-size:11px;color:#94a3b8;font-family:-apple-system,BlinkMacSystemFont,'Segoe UI',Roboto,sans-serif">${footer}</td></tr>
      </table>
    </td></tr>
  </table>
</body>
</html>`;
  const lines = [opts.greeting, '', opts.body];
  if (opts.buttonUrl) lines.push('', `→ ${opts.buttonUrl}`);
  if (opts.extra) lines.push('', opts.extra);
  lines.push('', '---', opts.footnote);
  return { html, text: lines.join('\\n') };
}

export function verifyEmail(opts: { locale: string; site: string; userName: string; url: string }) {
  const t = mailStrings(opts.locale);
  const vars = { name: opts.userName, site: opts.site };
  const rendered = renderLayout({
    locale: opts.locale,
    site: opts.site,
    heading: t.verify_heading,
    greeting: fill(t.verify_greeting, vars),
    body: t.verify_body,
    buttonText: t.verify_button,
    buttonUrl: opts.url,
    footnote: fill(t.verify_ignore, vars),
  });
  return { subject: `${t.verify_subject} — ${opts.site}`, ...rendered };
}

export function resetPassword(opts: { locale: string; site: string; userName: string; url: string }) {
  const t = mailStrings(opts.locale);
  const vars = { name: opts.userName, site: opts.site };
  const rendered = renderLayout({
    locale: opts.locale,
    site: opts.site,
    heading: t.reset_heading,
    greeting: fill(t.reset_greeting, vars),
    body: t.reset_body,
    buttonText: t.reset_button,
    buttonUrl: opts.url,
    extra: t.reset_expiry,
    footnote: fill(t.reset_ignore, vars),
  });
  return { subject: `${t.reset_subject} — ${opts.site}`, ...rendered };
}

export function contactNotice(opts: { locale: string; site: string; fields: Record<string, string> }) {
  const t = mailStrings(opts.locale);
  const parts = Object.entries(opts.fields)
    .filter(([, v]) => v)
    .map(([k, v]) => `${k}: ${v}`);
  const rendered = renderLayout({
    locale: opts.locale,
    site: opts.site,
    heading: t.contact_heading,
    greeting: opts.site,
    body: parts.join('\\n\\n'),
    footnote: t.contact_footer,
  });
  return { subject: `${t.contact_subject} — ${opts.site}`, ...rendered };
}
""" % strings
    # Fix accidental double-escaped percent from SQL-like tables: we used %% in the template string
    # because of %s interpolation. After interpolation, %% becomes %. Good.
    path = os.path.join(out, 'templates.ts.tpl')
    with open(path, 'w', encoding='utf-8') as f:
        f.write(body)
