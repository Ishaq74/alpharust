@@meta mode=replace when=vitrine&auth&lang_ar@@
---
// Généré par tools/dsgen/vitrine (spec.py) : même site que Laravel et Wagtail.
import { Alert, AlertTitle } from '@atoms/alert';
import { Button } from '@atoms/button';
import { Card, CardContent, CardFooter, CardHeader } from '@atoms/card';
import { Input } from '@atoms/input';
import { Label } from '@atoms/label';
import BaseLayout from '@layouts/BaseLayout.astro';
import { AUTH_ROUTES, type AuthState, authPage, getSite, href, uiText, validateAuth } from '@lib/site';
import { resendVerification } from '@lib/site-auth';

// Formulaire traité côté serveur (Better Auth) ; Astro vérifie l'origine des POST (security.checkOrigin).
export const prerender = false;
const locale = 'ar';

let state: AuthState = {};
if (Astro.url.searchParams.get('ok') === '1') state = { notice: uiText('verify_ok', locale) };
if (Astro.url.searchParams.get('sent') === '1') state = { notice: uiText('verify_sent', locale) };
if (Astro.request.method === 'POST') {
  const form = await Astro.request.formData();
  const values = Object.fromEntries([...form.entries()].map(([k, v]) => [k, String(v)]));
  
  let error = validateAuth('verify', values, locale);
  let notice: string | null = null;
  if (!error) {
    const result = await resendVerification(Astro, values, href(AUTH_ROUTES.verify, locale));
    if (result.response) return result.response;
    if (result.notice) notice = uiText(result.notice, locale);
    else error = uiText(result.error ?? 'err_generic', locale);
  }
  state = { error, notice, values };
  if (error) Astro.response.status = 422;
}
const page = authPage('verify', state, locale);
const site = await getSite(Astro.url.pathname, Astro.locals.user);
---

<BaseLayout title={page.title} bleed>
<section class="site-section site-auth">
  <div class="site-container site-container--narrow">
    <Card class="site-card site-auth__card">
      <CardHeader>
        <h1 class="site-auth__title">
          {page.title}
        </h1>
        <p class="site-lead">
          {page.lead}
        </p>
      </CardHeader>
      <CardContent>
        {page.error && (
          <Fragment>
            <Alert variant="error" class="site-form__notice">
              <AlertTitle>
                {page.error}
              </AlertTitle>
            </Alert>
          </Fragment>
        )}
        {page.notice && (
          <Fragment>
            <Alert variant="success" class="site-form__notice">
              <AlertTitle>
                {page.notice}
              </AlertTitle>
            </Alert>
          </Fragment>
        )}
        <form class="site-form" method="post" action={page.action}>
          {page.token && (
            <Fragment>
              <input type="hidden" name="token" value={page.token} />
            </Fragment>
          )}
          <input type="hidden" name="locale" value={site.locale} />
          {(page.fields ?? []).map((field: any) => (
            <Fragment>
              <div class="site-field">
                <Label for={field.id}>
                  {field.label}
                </Label>
                <Input id={field.id} name={field.name} type={field.type} autocomplete={field.autocomplete} value={field.value} required />
              </div>
            </Fragment>
          ))}
          <Button type="submit" variant="primary" class="site-block">
            {page.submit}
          </Button>
          {page.forgot_url && (
            <Fragment>
              <p class="site-auth__forgot">
                <a href={page.forgot_url}>
                  {page.forgot_label}
                </a>
              </p>
            </Fragment>
          )}
        </form>
      </CardContent>
      <CardFooter class="site-auth__alt">
        <span>
          {page.alt_text}
        </span>
        <a href={page.alt_url}>
          {page.alt_label}
        </a>
      </CardFooter>
    </Card>
  </div>
</section>
</BaseLayout>
