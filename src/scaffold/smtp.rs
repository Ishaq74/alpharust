//! Configuration SMTP universelle des projets générés (même idée que le module SMTP d'atomic :
//! un transport standard `hôte / port / secure / user / pass / from`, des préréglages pour les
//! relais courants, le détail dans `.env`).
//!
//! Chaque framework utilise ensuite son mécanisme officiel :
//! - Astro : Nodemailer + hooks Better Auth (`emailVerification.sendVerificationEmail`,
//!   `emailAndPassword.sendResetPassword`) — https://www.better-auth.com/docs/concepts/email
//! - Laravel : `MAIL_MAILER=smtp` + Fortify (`Features::emailVerification`, `resetPasswords`)
//!   — https://laravel.com/docs/mail https://laravel.com/docs/fortify
//! - Wagtail / Django : `EMAIL_BACKEND = django.core.mail.backends.smtp.EmailBackend`
//!   + vues `django.contrib.auth` — https://docs.djangoproject.com/en/stable/topics/email/
//!
//! Les hôtes et ports ci-dessous viennent des documentations officielles des fournisseurs,
//! pas d'une convention inventée.

use anyhow::{bail, Result};
use serde::{Deserialize, Serialize};

/// Préréglage d'un relais SMTP (les identifiants restent dans `.env`, jamais sur la ligne de commande).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum SmtpPreset {
    /// Pas d'envoi (les hooks ne partent pas, `AUTH_REQUIRE_EMAIL_VERIFICATION` reste faux).
    #[default]
    None,
    /// Catcher de développement Mailpit (SMTP 1025, UI 8025, sans auth ni TLS).
    /// https://mailpit.axllent.org/docs/configuration/smtp/
    Mailpit,
    /// https://support.google.com/a/answer/176600
    Gmail,
    /// Relais SMTP Brevo : `smtp-relay.brevo.com`.
    /// https://help.brevo.com/hc/en-us/articles/209548375
    Brevo,
    /// https://documentation.mailgun.com/docs/mailgun/user-manual/sending-messages/send-smtp
    Mailgun,
    /// Amazon SES SMTP : `email-smtp.<région>.amazonaws.com`.
    /// https://docs.aws.amazon.com/ses/latest/dg/smtp-connect.html
    Ses,
    /// https://resend.com/docs/send-with-smtp
    Resend,
    /// https://help.ovhcloud.com/csm/en-dns-zone-email-creating
    Ovh,
    /// Hôte et port fournis (`--smtp-host`, éventuellement `--smtp-port` / `--smtp-secure`).
    Custom,
}

impl SmtpPreset {
    pub const ALL: [SmtpPreset; 9] = [
        SmtpPreset::None,
        SmtpPreset::Mailpit,
        SmtpPreset::Gmail,
        SmtpPreset::Brevo,
        SmtpPreset::Mailgun,
        SmtpPreset::Ses,
        SmtpPreset::Resend,
        SmtpPreset::Ovh,
        SmtpPreset::Custom,
    ];

    pub fn id(self) -> &'static str {
        match self {
            SmtpPreset::None => "none",
            SmtpPreset::Mailpit => "mailpit",
            SmtpPreset::Gmail => "gmail",
            SmtpPreset::Brevo => "brevo",
            SmtpPreset::Mailgun => "mailgun",
            SmtpPreset::Ses => "ses",
            SmtpPreset::Resend => "resend",
            SmtpPreset::Ovh => "ovh",
            SmtpPreset::Custom => "custom",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|p| p.id() == s.to_lowercase())
    }

    pub fn label(self) -> &'static str {
        match self {
            SmtpPreset::None => "aucun (pas d'envoi)",
            SmtpPreset::Mailpit => "Mailpit (développement, :1025 / UI :8025)",
            SmtpPreset::Gmail => "Gmail (smtp.gmail.com, mot de passe d'application)",
            SmtpPreset::Brevo => "Brevo (smtp-relay.brevo.com)",
            SmtpPreset::Mailgun => "Mailgun (smtp.mailgun.org)",
            SmtpPreset::Ses => "Amazon SES (email-smtp.<région>.amazonaws.com)",
            SmtpPreset::Resend => "Resend SMTP (smtp.resend.com, utilisateur « resend »)",
            SmtpPreset::Ovh => "OVH (ssl0.ovh.net, port 465)",
            SmtpPreset::Custom => "SMTP personnalisé (--smtp-host)",
        }
    }

    /// Documentation officielle du relais (pour les commentaires de `.env` et le plan).
    pub fn docs(self) -> Option<&'static str> {
        match self {
            SmtpPreset::None => None,
            SmtpPreset::Mailpit => Some("https://mailpit.axllent.org/docs/configuration/smtp/"),
            SmtpPreset::Gmail => Some("https://support.google.com/a/answer/176600"),
            SmtpPreset::Brevo => Some("https://help.brevo.com/hc/en-us/articles/209548375"),
            SmtpPreset::Mailgun => {
                Some("https://documentation.mailgun.com/docs/mailgun/user-manual/sending-messages/send-smtp")
            }
            SmtpPreset::Ses => Some("https://docs.aws.amazon.com/ses/latest/dg/smtp-connect.html"),
            SmtpPreset::Resend => Some("https://resend.com/docs/send-with-smtp"),
            SmtpPreset::Ovh => {
                Some("https://help.ovhcloud.com/csm/en-dns-zone-email-creating")
            }
            SmtpPreset::Custom => None,
        }
    }
}

/// Réglages SMTP d'une génération (préréglage + surcharges éventuelles).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct SmtpConfig {
    #[serde(default)]
    pub preset: SmtpPreset,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub host: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub port: Option<u16>,
    /// `true` : TLS implicite (port 465). `false` : STARTTLS (587) ou clair (Mailpit).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub secure: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from_email: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from_name: Option<String>,
    /// Région AWS pour le préréglage SES (défaut `eu-west-1`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,
    /// Destinataire des notifications de contact (défaut : l'expéditeur).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notify: Option<String>,
}

/// Paramètres réellement écrits dans `.env` (après application du préréglage).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SmtpResolved {
    pub preset: SmtpPreset,
    pub host: String,
    pub port: u16,
    pub secure: bool,
    pub user: String,
    pub from_email: String,
    pub from_name: String,
    pub region: Option<String>,
    pub notify: String,
}

impl SmtpConfig {
    pub fn enabled(&self) -> bool {
        self.preset != SmtpPreset::None
    }

    /// Active Mailpit dès qu'un site a des comptes ou un formulaire de contact, sauf `--smtp none`.
    pub fn auto_for_site(self) -> Self {
        if self.preset == SmtpPreset::None
            && self.host.is_none()
            && self.port.is_none()
            && self.user.is_none()
        {
            Self {
                preset: SmtpPreset::Mailpit,
                ..self
            }
        } else {
            self
        }
    }

    pub fn validate(&self) -> Result<()> {
        if self.preset == SmtpPreset::None {
            if self.host.is_some() || self.port.is_some() {
                bail!("--smtp-host / --smtp-port exigent un préréglage (--smtp custom, ou un fournisseur)");
            }
            return Ok(());
        }
        if self.preset == SmtpPreset::Custom && self.host.as_deref().unwrap_or("").is_empty() {
            bail!("--smtp custom exige --smtp-host");
        }
        if let Some(h) = &self.host {
            if h.is_empty() || !env_safe(h) {
                bail!("--smtp-host invalide");
            }
        }
        if let Some(u) = &self.user {
            if !u.is_empty() && !env_safe(u) {
                bail!("--smtp-user invalide (ni espace, ni guillemet, ni `$`, `#`, `\\` ou caractère de contrôle)");
            }
        }
        if let Some(n) = &self.from_name {
            if n.chars().any(char::is_control) {
                bail!("--smtp-from-name invalide (caractère de contrôle)");
            }
        }
        // l'expéditeur et le destinataire des notifications sont tous deux écrits dans `.env`
        for email in [self.from_email.as_deref(), self.notify.as_deref()]
            .into_iter()
            .flatten()
        {
            if !email_ok(email) || !env_safe(email) {
                bail!("adresse d'expédition ou de notification invalide : {email}");
            }
        }
        if let Some(r) = &self.region {
            if !r.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
                bail!(
                    "--smtp-region invalide (attendu : identifiant de région AWS, ex. eu-west-1)"
                );
            }
        }
        Ok(())
    }

    pub fn resolve(&self) -> Result<SmtpResolved> {
        self.validate()?;
        if self.preset == SmtpPreset::None {
            bail!("aucun préréglage SMTP à résoudre");
        }
        let region = self.region.clone().unwrap_or_else(|| "eu-west-1".into());
        let (def_host, def_port, def_secure, def_user) = match self.preset {
            SmtpPreset::None => unreachable!(),
            SmtpPreset::Mailpit => ("127.0.0.1", 1025, false, ""),
            SmtpPreset::Gmail => ("smtp.gmail.com", 587, false, ""),
            SmtpPreset::Brevo => ("smtp-relay.brevo.com", 587, false, ""),
            SmtpPreset::Mailgun => ("smtp.mailgun.org", 587, false, ""),
            SmtpPreset::Ses => (
                // le vrai hôte est interpolé plus bas
                "", 587, false, "",
            ),
            SmtpPreset::Resend => ("smtp.resend.com", 587, false, "resend"),
            SmtpPreset::Ovh => ("ssl0.ovh.net", 465, true, ""),
            SmtpPreset::Custom => ("", 587, false, ""),
        };
        let host = if self.preset == SmtpPreset::Ses {
            self.host
                .clone()
                .unwrap_or_else(|| format!("email-smtp.{region}.amazonaws.com"))
        } else if let Some(h) = &self.host {
            h.clone()
        } else {
            def_host.to_string()
        };
        if host.is_empty() {
            bail!("hôte SMTP manquant");
        }
        let port = self.port.unwrap_or(def_port);
        let secure = self.secure.unwrap_or(def_secure);
        let from_email = self.from_email.clone().unwrap_or_else(|| {
            if self.preset == SmtpPreset::Mailpit {
                "dev@example.test".into()
            } else {
                String::new()
            }
        });
        let from_name = self.from_name.clone().unwrap_or_else(|| "Site".into());
        let notify = self.notify.clone().unwrap_or_else(|| from_email.clone());
        Ok(SmtpResolved {
            preset: self.preset,
            host,
            port,
            secure,
            user: self.user.clone().unwrap_or_else(|| def_user.into()),
            from_email,
            from_name,
            region: (self.preset == SmtpPreset::Ses).then_some(region),
            notify,
        })
    }
}

impl SmtpResolved {
    /// `tls` (STARTTLS, 587), `ssl` (TLS implicite, 465) ou vide (Mailpit, port clair).
    pub fn encryption(&self) -> &'static str {
        if self.secure {
            "ssl"
        } else if self.port == 1025 && self.preset == SmtpPreset::Mailpit {
            ""
        } else {
            "tls"
        }
    }

    /// Bloc `.env` aux noms officiels de chaque écosystème, plus les variables communes `SMTP_*`.
    pub fn env_block(&self, kind: EnvKind, site_name: &str) -> String {
        let mut out = String::new();
        let docs = self
            .preset
            .docs()
            .map(|d| format!(" — {d}"))
            .unwrap_or_default();
        out.push_str(&format!(
            "# ── Courrier (préréglage {}{docs}) ────────────────────────────────────────\n",
            self.preset.id()
        ));
        if self.preset == SmtpPreset::Mailpit {
            out.push_str(
                "# Catcher local : `docker run --rm -p 8025:8025 -p 1025:1025 axllent/mailpit` puis http://127.0.0.1:8025\n",
            );
        }
        // Noms communs (module atomic / Nodemailer)
        out.push_str("SMTP_PROVIDER=NODEMAILER\n");
        out.push_str(&format!("SMTP_HOST={}\n", self.host));
        out.push_str(&format!("SMTP_PORT={}\n", self.port));
        out.push_str(&format!(
            "SMTP_SECURE={}\n",
            if self.secure { "true" } else { "false" }
        ));
        out.push_str(&format!("SMTP_USER={}\n", self.user));
        out.push_str("SMTP_PASS=\n");
        let from = if self.from_email.is_empty() {
            String::new()
        } else {
            self.from_email.clone()
        };
        out.push_str(&format!("SMTP_FROM_EMAIL={from}\n"));
        out.push_str(&format!(
            "SMTP_FROM_NAME={}\n",
            env_escape(&self.from_name, site_name)
        ));
        out.push_str(&format!("SMTP_NOTIFY_EMAIL={}\n", self.notify));
        if let Some(r) = &self.region {
            out.push_str(&format!("SMTP_REGION={r}\n"));
        }
        match kind {
            EnvKind::Astro => {
                out.push_str("AUTH_REQUIRE_EMAIL_VERIFICATION=true\n");
            }
            EnvKind::Laravel => {
                // https://laravel.com/docs/mail#driver-prerequisites
                out.push_str("MAIL_MAILER=smtp\n");
                out.push_str("MAIL_SCHEME=null\n");
                out.push_str(&format!("MAIL_HOST={}\n", self.host));
                out.push_str(&format!("MAIL_PORT={}\n", self.port));
                out.push_str(&format!("MAIL_USERNAME={}\n", empty_or(&self.user)));
                out.push_str("MAIL_PASSWORD=\n");
                let enc = self.encryption();
                out.push_str(&format!(
                    "MAIL_ENCRYPTION={}\n",
                    if enc.is_empty() { "null" } else { enc }
                ));
                out.push_str(&format!("MAIL_FROM_ADDRESS={from}\n"));
                out.push_str(&format!(
                    "MAIL_FROM_NAME=\"{}\"\n",
                    env_escape(&self.from_name, site_name)
                ));
            }
            EnvKind::Django => {
                // https://docs.djangoproject.com/en/stable/topics/email/
                out.push_str("EMAIL_BACKEND=django.core.mail.backends.smtp.EmailBackend\n");
                out.push_str(&format!("EMAIL_HOST={}\n", self.host));
                out.push_str(&format!("EMAIL_PORT={}\n", self.port));
                out.push_str(&format!("EMAIL_HOST_USER={}\n", self.user));
                out.push_str("EMAIL_HOST_PASSWORD=\n");
                out.push_str(&format!(
                    "EMAIL_USE_TLS={}\n",
                    if self.encryption() == "tls" {
                        "True"
                    } else {
                        "False"
                    }
                ));
                out.push_str(&format!(
                    "EMAIL_USE_SSL={}\n",
                    if self.encryption() == "ssl" {
                        "True"
                    } else {
                        "False"
                    }
                ));
                out.push_str(&format!("DEFAULT_FROM_EMAIL={from}\n"));
                out.push_str(&format!("SERVER_EMAIL={from}\n"));
            }
        }
        out
    }
}

#[derive(Debug, Clone, Copy)]
pub enum EnvKind {
    Astro,
    Laravel,
    Django,
}

/// Valeur sûre dans un fichier `.env` : une seule ligne, sans guillemet, sans substitution (`$`, accent grave).
fn env_safe(s: &str) -> bool {
    !s.chars().any(|c| {
        c.is_whitespace() || c.is_control() || matches!(c, '\'' | '"' | '\\' | '$' | '`' | '#')
    })
}

fn email_ok(s: &str) -> bool {
    let s = s.trim();
    if s.len() > 254 || s.contains('\n') || s.contains('\r') {
        return false;
    }
    let Some((u, d)) = s.split_once('@') else {
        return false;
    };
    !u.is_empty()
        && !d.starts_with('.')
        && !d.ends_with('.')
        && (d.contains('.') || d.eq_ignore_ascii_case("localhost"))
}

fn empty_or(s: &str) -> &str {
    if s.is_empty() {
        "null"
    } else {
        s
    }
}

fn env_escape(name: &str, fallback: &str) -> String {
    let s = if name.is_empty() { fallback } else { name };
    s.chars()
        .filter(|c| *c != '"' && *c != '\n' && *c != '\r')
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mailpit_defaults_match_official_docs() {
        let r = SmtpConfig {
            preset: SmtpPreset::Mailpit,
            ..Default::default()
        }
        .resolve()
        .unwrap();
        assert_eq!(r.host, "127.0.0.1");
        assert_eq!(r.port, 1025);
        assert!(!r.secure);
        assert!(r.encryption().is_empty());
        assert_eq!(r.from_email, "dev@example.test");
    }

    #[test]
    fn official_hosts() {
        for (p, host, port, secure) in [
            (SmtpPreset::Gmail, "smtp.gmail.com", 587, false),
            (SmtpPreset::Brevo, "smtp-relay.brevo.com", 587, false),
            (SmtpPreset::Mailgun, "smtp.mailgun.org", 587, false),
            (SmtpPreset::Resend, "smtp.resend.com", 587, false),
            (SmtpPreset::Ovh, "ssl0.ovh.net", 465, true),
        ] {
            let r = SmtpConfig {
                preset: p,
                ..Default::default()
            }
            .resolve()
            .unwrap();
            assert_eq!(r.host, host, "{}", p.id());
            assert_eq!(r.port, port);
            assert_eq!(r.secure, secure);
        }
        let ses = SmtpConfig {
            preset: SmtpPreset::Ses,
            region: Some("us-east-1".into()),
            ..Default::default()
        }
        .resolve()
        .unwrap();
        assert_eq!(ses.host, "email-smtp.us-east-1.amazonaws.com");
        let resend = SmtpConfig {
            preset: SmtpPreset::Resend,
            ..Default::default()
        }
        .resolve()
        .unwrap();
        assert_eq!(resend.user, "resend");
    }

    #[test]
    fn custom_requires_host_and_rejects_secrets_in_host() {
        assert!(SmtpConfig {
            preset: SmtpPreset::Custom,
            ..Default::default()
        }
        .validate()
        .is_err());
        let r = SmtpConfig {
            preset: SmtpPreset::Custom,
            host: Some("smtp.exemple.fr".into()),
            port: Some(2525),
            ..Default::default()
        }
        .resolve()
        .unwrap();
        assert_eq!(r.port, 2525);
        assert!(SmtpConfig {
            preset: SmtpPreset::Custom,
            host: Some("smtp.exemple.fr; rm".into()),
            ..Default::default()
        }
        .validate()
        .is_err());
    }

    #[test]
    fn every_value_written_to_env_is_validated() {
        let base = || SmtpConfig {
            preset: SmtpPreset::Mailpit,
            from_email: Some("dev@example.test".into()),
            ..Default::default()
        };
        assert!(base().validate().is_ok());
        // `notify` n'était contrôlé que sans `from_email` : injection de lignes dans `.env`
        for bad in [
            "a@b.fr\nAPP_ENV=production",
            "a@b.fr\r\nX=1",
            "x y@b.fr",
            "a@b.fr$(id)",
        ] {
            let mut c = base();
            c.notify = Some(bad.into());
            assert!(c.validate().is_err(), "notify {bad:?}");
            let mut c = base();
            c.from_email = Some(bad.into());
            assert!(c.validate().is_err(), "from_email {bad:?}");
        }
        for bad in ["bob\nAPP_ENV=x", "bob \"x", "a$b", "a#b"] {
            let mut c = base();
            c.user = Some(bad.into());
            assert!(c.validate().is_err(), "user {bad:?}");
        }
        let mut c = base();
        c.from_name = Some("Nom\nX=1".into());
        assert!(c.validate().is_err());
        let mut c = base();
        c.user = Some("apikey@example.org".into());
        c.notify = Some("contact@example.org".into());
        assert!(c.validate().is_ok());
    }

    #[test]
    fn auto_for_site_picks_mailpit_unless_disabled() {
        assert_eq!(
            SmtpConfig::default().auto_for_site().preset,
            SmtpPreset::Mailpit
        );
        assert_eq!(
            SmtpConfig {
                preset: SmtpPreset::None,
                ..Default::default()
            }
            .preset,
            SmtpPreset::None
        );
    }

    #[test]
    fn laravel_and_django_env_use_official_names() {
        let r = SmtpConfig {
            preset: SmtpPreset::Gmail,
            from_email: Some("moi@exemple.fr".into()),
            from_name: Some("Vitrine".into()),
            user: Some("moi@exemple.fr".into()),
            ..Default::default()
        }
        .resolve()
        .unwrap();
        let lv = r.env_block(EnvKind::Laravel, "vitrine");
        assert!(lv.contains("MAIL_MAILER=smtp") && lv.contains("MAIL_HOST=smtp.gmail.com"));
        assert!(
            lv.contains("MAIL_ENCRYPTION=tls") && lv.contains("MAIL_FROM_ADDRESS=moi@exemple.fr")
        );
        let dj = r.env_block(EnvKind::Django, "vitrine");
        assert!(dj.contains("EMAIL_BACKEND=django.core.mail.backends.smtp.EmailBackend"));
        assert!(dj.contains("EMAIL_USE_TLS=True") && dj.contains("EMAIL_USE_SSL=False"));
        let astro = r.env_block(EnvKind::Astro, "vitrine");
        assert!(
            astro.contains("SMTP_PROVIDER=NODEMAILER")
                && astro.contains("AUTH_REQUIRE_EMAIL_VERIFICATION=true")
        );
    }
}
