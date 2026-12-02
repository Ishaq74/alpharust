@@meta mode=replace when=vitrine@@
// Généré par tools/dsgen/vitrine (spec.py) : même site que Laravel et Wagtail.
// Messages du formulaire de contact : enregistrés comme Laravel (table contact_messages) et Wagtail
// (soumissions du formulaire). Avec --db : table Drizzle `contact_message` ; sinon : data/contact-messages.jsonl
// (une ligne JSON par message, fichier local ignoré par Git).
@@if db@@
import { getDrizzle } from '@database/drizzle';
import { contactMessage } from '@database/schemas';
@@else@@
import { appendFile, mkdir } from 'node:fs/promises';
import { join } from 'node:path';
@@end@@

export async function saveContactMessage(data: Record<string, string>): Promise<void> {
@@if db@@
  await getDrizzle().insert(contactMessage).values({ data: JSON.stringify(data) });
@@else@@
  const dir = join(process.cwd(), 'data');
  await mkdir(dir, { recursive: true });
  const line = JSON.stringify({ data, created_at: new Date().toISOString() });
  await appendFile(join(dir, 'contact-messages.jsonl'), `${line}\n`, 'utf8');
@@end@@
@@if smtp@@
  const { getNotifyEmail, smtpConfigured } = await import('@lib/smtp/env');
  const { contactNotice } = await import('@lib/smtp/templates');
  const { sendEmail } = await import('@lib/smtp/send');
  const to = getNotifyEmail();
  if (smtpConfigured() && to) {
    const locale = data.locale || data.lang || 'fr';
    const site = process.env.SMTP_FROM_NAME || 'Site';
    const fields: Record<string, string> = {};
    for (const [k, v] of Object.entries(data)) {
      if (k !== 'locale' && k !== 'lang' && v) fields[k] = v;
    }
    const mail = contactNotice({ locale, site, fields });
    void sendEmail({ to, ...mail }).catch((err) => console.error('[smtp] contact', err));
  }
@@end@@
}
