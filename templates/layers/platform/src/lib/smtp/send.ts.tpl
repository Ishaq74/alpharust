@@meta when=smtp@@
/** Envoi SMTP via Nodemailer (https://nodemailer.com/usage/) : un transporteur unique, auth optionnelle (Mailpit). */
import nodemailer from 'nodemailer';
import { getSmtpFrom, getSmtpTransport, smtpConfigured } from './env';

let transporter: nodemailer.Transporter | null = null;

function getTransporter(): nodemailer.Transporter {
  if (transporter) return transporter;
  const cfg = getSmtpTransport();
  transporter = nodemailer.createTransport({
    host: cfg.host,
    port: cfg.port,
    secure: cfg.secure,
    connectionTimeout: 10_000,
    socketTimeout: 10_000,
    ...(cfg.user ? { auth: { user: cfg.user, pass: cfg.pass } } : {}),
  });
  return transporter;
}

export async function sendEmail(payload: { to: string; subject: string; html: string; text: string }): Promise<void> {
  if (!smtpConfigured()) {
    console.warn('[smtp] SMTP_HOST absent : e-mail non envoyé —', payload.subject);
    return;
  }
  const from = getSmtpFrom();
  const safeName = from.name.replace(/[^\p{L}\p{N} .'-]/gu, '') || 'Site';
  if (/[\r\n]/.test(payload.subject)) throw new Error('sujet d\'e-mail invalide');
  await getTransporter().sendMail({
    from: `"${safeName}" <${from.email}>`,
    to: payload.to,
    subject: payload.subject,
    html: payload.html,
    text: payload.text,
  });
}
