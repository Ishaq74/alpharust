@@meta when=auth@@
import { betterAuth } from 'better-auth';
import { createAuthMiddleware } from 'better-auth/api';
import { drizzleAdapter } from 'better-auth/adapters/drizzle';
@@if plugin_username|plugin_admin|plugin_organization@@
import {
@@if plugin_username@@
  username,
@@end@@
@@if plugin_admin@@
  admin,
@@end@@
@@if plugin_organization@@
  organization,
@@end@@
} from 'better-auth/plugins';
@@end@@
import { getLazyDrizzle, schema } from '@database/drizzle';
import { logAuditEvent, extractIp, type AuditAction } from '@lib/audit';
@@if smtp@@
import { sendEmail } from '@lib/smtp/send';
import { resetPassword, verifyEmail } from '@lib/smtp/templates';
@@end@@


/** Chemins Better Auth journalisés → action d'audit. */
const AUDITED: Record<string, { action: AuditAction; resource: string }> = {
  '/sign-in/email': { action: 'SIGN_IN', resource: 'session' },
  '/sign-up/email': { action: 'SIGN_UP', resource: 'user' },
  '/sign-out': { action: 'SIGN_OUT', resource: 'session' },
  '/change-password': { action: 'PASSWORD_CHANGE', resource: 'user' },
  '/update-user': { action: 'USER_UPDATE', resource: 'user' },
  '/delete-user': { action: 'USER_DELETE', resource: 'user' },
@@if plugin_admin@@
  '/admin/ban-user': { action: 'USER_BAN', resource: 'user' },
  '/admin/unban-user': { action: 'USER_UNBAN', resource: 'user' },
  '/admin/set-role': { action: 'USER_ROLE_CHANGE', resource: 'user' },
  '/admin/impersonate-user': { action: 'IMPERSONATION_START', resource: 'session' },
  '/admin/stop-impersonating': { action: 'IMPERSONATION_STOP', resource: 'session' },
  '/admin/remove-user': { action: 'USER_DELETE', resource: 'user' },
@@end@@
@@if plugin_organization@@
  '/organization/create': { action: 'ORG_CREATE', resource: 'organization' },
  '/organization/update': { action: 'ORG_UPDATE', resource: 'organization' },
  '/organization/delete': { action: 'ORG_DELETE', resource: 'organization' },
  '/organization/invite-member': { action: 'ORG_INVITATION_SEND', resource: 'invitation' },
  '/organization/accept-invitation': { action: 'ORG_INVITATION_ACCEPT', resource: 'invitation' },
  '/organization/reject-invitation': { action: 'ORG_INVITATION_REJECT', resource: 'invitation' },
  '/organization/cancel-invitation': { action: 'ORG_INVITATION_CANCEL', resource: 'invitation' },
  '/organization/remove-member': { action: 'ORG_MEMBER_REMOVE', resource: 'member' },
  '/organization/update-member-role': { action: 'ORG_MEMBER_ROLE_CHANGE', resource: 'member' },
@@end@@
};

/** Champs sans donnée personnelle conservés dans les métadonnées d'audit. */
const SAFE_FIELDS = new Set(['userId', 'organizationId', 'memberId', 'invitationId', 'role', 'slug']);

export const auth = betterAuth({
  database: drizzleAdapter(getLazyDrizzle(), { provider: '@@dialect@@', schema }),
  baseURL: process.env.BETTER_AUTH_URL,
  secret: process.env.BETTER_AUTH_SECRET,
  rateLimit: {
    enabled: true,
    window: 60,
    max: 100,
    customRules: {
      '/sign-in/email': { window: 10, max: 5 },
      '/sign-up/email': { window: 60, max: 3 },
      '/change-password': { window: 60, max: 5 },
@@if plugin_organization@@
      '/organization/create': { window: 60, max: 5 },
@@end@@
    },
  },
  emailAndPassword: {
    enabled: true,
    minPasswordLength: 8,
    // AUTH_REQUIRE_EMAIL_VERIFICATION : true dès qu'un transport SMTP est configuré (Mailpit inclus).
    requireEmailVerification: process.env.AUTH_REQUIRE_EMAIL_VERIFICATION === 'true',
@@if smtp@@
    sendResetPassword: async ({ user, url }) => {
      const locale = (user as { locale?: string }).locale || process.env.DEFAULT_LOCALE || 'fr';
      const mail = resetPassword({ locale, site: process.env.SMTP_FROM_NAME || 'Site', url, userName: user.name || user.email });
      // Ne pas await : Better Auth le déconseille pour ne pas bloquer la requête.
      void sendEmail({ to: user.email, ...mail }).catch((err) => console.error('[smtp] reset', err));
    },
@@end@@
  },
@@if smtp@@
  emailVerification: {
    sendOnSignUp: true,
    autoSignInAfterVerification: true,
    sendVerificationEmail: async ({ user, url }) => {
      const locale = (user as { locale?: string }).locale || process.env.DEFAULT_LOCALE || 'fr';
      const mail = verifyEmail({ locale, site: process.env.SMTP_FROM_NAME || 'Site', url, userName: user.name || user.email });
      void sendEmail({ to: user.email, ...mail }).catch((err) => console.error('[smtp] verify', err));
    },
  },
@@end@@
@@if plugin_admin@@
  databaseHooks: {
    user: {
      create: {
        // L'adresse ADMIN_EMAIL reçoit le rôle admin à l'inscription.
        before: async (user) => {
          const adminEmail = process.env.ADMIN_EMAIL?.trim().toLowerCase();
          if (adminEmail && user.email.toLowerCase() === adminEmail) {
            return { data: { ...user, role: 'admin' } };
          }
          return { data: user };
        },
      },
    },
  },
@@end@@
  hooks: {
    after: createAuthMiddleware(async (ctx) => {
      const mapping = AUDITED[ctx.path];
      if (!mapping) return;

      const returned = ctx.context.returned;
      const failed =
        returned instanceof Error ||
        (!!returned && typeof returned === 'object' && 'status' in returned && Number((returned as { status: number }).status) >= 400);
      const ip = ctx.headers ? extractIp(ctx.headers) : null;
      const userAgent = ctx.headers?.get('user-agent') ?? null;

      if (failed) {
        if (['/sign-in/email', '/sign-up/email', '/change-password'].includes(ctx.path)) {
          ctx.context.runInBackground(
            logAuditEvent({
              action: `${mapping.action}_FAILED` as AuditAction,
              resource: mapping.resource,
              metadata: { path: ctx.path },
              ipAddress: ip,
              userAgent,
            }),
          );
        }
        return;
      }

      const metadata: Record<string, string> = {};
      if (ctx.body && typeof ctx.body === 'object') {
        for (const [key, value] of Object.entries(ctx.body as Record<string, unknown>)) {
          if (SAFE_FIELDS.has(key) && typeof value === 'string' && value.length <= 255) metadata[key] = value;
        }
      }
      ctx.context.runInBackground(
        logAuditEvent({
          userId: ctx.context.newSession?.user?.id ?? ctx.context.session?.user?.id ?? null,
          action: mapping.action,
          resource: mapping.resource,
          metadata: Object.keys(metadata).length > 0 ? metadata : null,
          ipAddress: ip,
          userAgent,
        }),
      );
    }),
  },
@@if plugin_username|plugin_admin|plugin_organization@@
  plugins: [
@@if plugin_username@@
    username(),
@@end@@
@@if plugin_admin@@
    admin(),
@@end@@
@@if plugin_organization@@
    organization({
      // Sans service d'e-mail, l'invitation est seulement journalisée (à remplacer par votre envoi).
      async sendInvitationEmail(data) {
@@if smtp@@
        const { contactNotice } = await import('@lib/smtp/templates');
        // Invitation : on réutilise la mise en page courrier (lien dans le champ url).
        const mail = contactNotice({
          locale: process.env.DEFAULT_LOCALE || 'fr',
          site: data.organization.name,
          fields: { email: data.email, invitation: data.id },
        });
        void sendEmail({ to: data.email, ...mail }).catch((err) => console.error('[smtp] invite', err));
@@else@@
        console.info(`[auth] Invitation ${data.id} pour ${data.email} dans ${data.organization.name}`);
@@end@@
      },
    }),
@@end@@
  ],
@@end@@
});
