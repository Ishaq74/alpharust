@@meta when=smtp@@
/** Réglages SMTP lus dans `.env` (mêmes noms que le module d'atomic : SMTP_HOST, SMTP_PORT, SMTP_SECURE, SMTP_USER, SMTP_PASS, SMTP_FROM_*). */

export interface SmtpFrom {
  email: string;
  name: string;
}

export interface SmtpTransport {
  host: string;
  port: number;
  secure: boolean;
  user: string;
  pass: string;
}

const EMAIL = /^[^\s@]+@(?:localhost|[^\s@]+\.[^\s@]+)$/;

export function getSmtpFrom(): SmtpFrom {
  const email = (process.env.SMTP_FROM_EMAIL ?? '').trim();
  if (!EMAIL.test(email) || /[\r\n]/.test(email)) {
    throw new Error('SMTP_FROM_EMAIL manquant ou invalide');
  }
  return { email, name: (process.env.SMTP_FROM_NAME ?? 'Site').trim() || 'Site' };
}

export function getSmtpTransport(): SmtpTransport {
  const host = (process.env.SMTP_HOST ?? '').trim();
  if (!host) throw new Error('SMTP_HOST manquant');
  const port = Number.parseInt(process.env.SMTP_PORT ?? '587', 10);
  if (!Number.isFinite(port) || port < 1 || port > 65535) {
    throw new Error(`SMTP_PORT invalide : ${process.env.SMTP_PORT}`);
  }
  return {
    host,
    port,
    secure: process.env.SMTP_SECURE === 'true',
    user: (process.env.SMTP_USER ?? '').trim(),
    pass: (process.env.SMTP_PASS ?? '').trim(),
  };
}

export function getNotifyEmail(): string {
  const v = (process.env.SMTP_NOTIFY_EMAIL ?? process.env.SMTP_FROM_EMAIL ?? '').trim();
  if (!EMAIL.test(v) || /[\r\n]/.test(v)) return '';
  return v;
}

export function smtpConfigured(): boolean {
  return Boolean((process.env.SMTP_HOST ?? '').trim());
}
