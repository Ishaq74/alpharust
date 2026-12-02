<?php

namespace App\Support;

use App\Models\Post;
use App\Models\Service;
use Illuminate\Support\Facades\App;

/**
 * Données normalisées du site : mêmes clés que src/lib/site.ts (Astro) et layout/context_processors.py (Wagtail),
 * si bien que les vues Blade produisent le même balisage.
 */
final class SiteData
{
    /** Langue d'une adresse : `/en/…` -> en, sinon la langue par défaut (config/site.php). */
    public static function localeOf(string $path): string
    {
        $first = explode('/', trim($path, '/'))[0];

        return $first !== config('site.locale') && array_key_exists($first, config('site.locales')) ? $first : config('site.locale');
    }

    /** Adresse interne au format Laravel (sans barre finale), préfixée par la langue hors langue par défaut. */
    public static function href(string $url, ?string $locale = null): string
    {
        if (preg_match('/^[a-z]+:/', $url)) {
            return $url;
        }
        $locale ??= App::getLocale();
        $prefix = $locale === config('site.locale') ? '' : '/'.$locale;
        $path = $url === '/' ? '' : '/'.trim($url, '/');

        return ($prefix.$path) ?: '/';
    }

    /** Adresse sans préfixe de langue (`/en/blog` -> `/blog`). */
    public static function unprefixed(string $path): string
    {
        $path = '/'.trim($path, '/');
        $locale = self::localeOf($path);

        return $locale === config('site.locale') ? $path : (substr($path, strlen($locale) + 1) ?: '/');
    }

    /** 'page' (page exacte), 'true' (rubrique) ou null — même règle que les autres frameworks. */
    public static function current(string $url, string $path): ?string
    {
        $u = $url === '/' ? '/' : '/'.trim($url, '/');
        $p = '/'.trim($path, '/');
        if ($p === $u) {
            return 'page';
        }

        return $u !== self::href('/') && str_starts_with($p.'/', $u.'/') ? 'true' : null;
    }

    /** @var array<string, array{body: string, width: int, height: int}>|null */
    private static ?array $icons = null;

    /**
     * Icône du site par son nom logique (resources/data/icons.json, partagé avec Astro et Wagtail).
     *
     * @return array{body: string, width: int, height: int}|null
     */
    public static function icon(string $name): ?array
    {
        self::$icons ??= json_decode((string) file_get_contents(resource_path('data/icons.json')), true)['icons'];

        return self::$icons[$name] ?? null;
    }

    /**
     * Référencement commun (Astro : seo() de src/lib/site.ts ; Wagtail : layout/context_processors.py) :
     * alternatives hreflang (+ x-default), og:locale et JSON-LD schema.org (Organization, BlogPosting sur un article).
     *
     * @param  array<string, mixed>|null  $article
     * @return array{alternates: list<array{hreflang: string, href: string}>, og_locale: string, json_ld: list<string>}
     */
    public function seo(string $path, ?array $article = null): array
    {
        $s = trans('site');
        $locale = App::getLocale();
        $rest = self::unprefixed('/'.ltrim($path, '/'));
        $locales = array_keys(config('site.locales'));
        $alternates = [];
        if (count($locales) > 1) {
            foreach ($locales as $code) {
                $alternates[] = ['hreflang' => $code, 'href' => url(self::href($rest, $code))];
            }
            $alternates[] = ['hreflang' => 'x-default', 'href' => url(self::href($rest, config('site.locale')))];
        }
        $graph = [[
            '@context' => 'https://schema.org',
            '@type' => 'Organization',
            'name' => $s['name'],
            'url' => url('/'),
            'description' => $s['description'],
            'email' => $s['contact']['email'],
            'telephone' => $s['contact']['phone'],
            'address' => $s['contact']['address'],
            'sameAs' => array_column($s['social'], 'url'),
        ]];
        if ($article) {
            $graph[] = [
                '@context' => 'https://schema.org',
                '@type' => 'BlogPosting',
                'headline' => $article['title'],
                'description' => $article['excerpt'],
                'datePublished' => $article['date_iso'],
                'author' => ['@type' => 'Person', 'name' => $article['author']],
                'inLanguage' => $locale,
                'mainEntityOfPage' => url()->current(),
                'publisher' => ['@type' => 'Organization', 'name' => $s['name']],
            ];
        }

        return [
            'alternates' => $alternates,
            'og_locale' => config("site.locales.{$locale}.og", $locale),
            'json_ld' => array_map(
                fn (array $g) => json_encode($g, JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_HEX_TAG),
                $graph
            ),
        ];
    }

    /**
     * Plan du site (/sitemap.xml) : pages, services et articles de chaque langue, avec leurs alternatives.
     *
     * @return list<array{loc: string, alternates: list<array{hreflang: string, href: string}>}>
     */
    public function sitemap(): array
    {
        $default = config('site.locale');
        $locales = array_keys(config('site.locales'));
        $paths = array_values(array_map(fn (array $p) => $p['url'], trans('site.pages', [], $default)));
        foreach (Service::query()->where('locale', $default)->orderBy('position')->pluck('slug') as $slug) {
            $paths[] = '/services/'.$slug;
        }
        foreach (Post::query()->where('locale', $default)->orderByDesc('published_at')->pluck('slug') as $slug) {
            $paths[] = '/blog/'.$slug;
        }
        $entries = [];
        foreach (array_unique($paths) as $p) {
            $alternates = count($locales) > 1
                ? array_map(fn (string $c) => ['hreflang' => $c, 'href' => url(self::href($p, $c))], $locales)
                : [];
            foreach ($locales as $code) {
                $entries[] = ['loc' => url(self::href($p, $code)), 'alternates' => $alternates];
            }
        }

        return $entries;
    }

    /** @return list<array<string, mixed>> */
    public function services(): array
    {
        return Service::query()->where('locale', App::getLocale())->orderBy('position')->get()->map(fn (Service $s) => $s->toCard())->all();
    }

    /** @return list<array<string, mixed>> */
    public function posts(): array
    {
        return Post::query()->where('locale', App::getLocale())->orderByDesc('published_at')->get()->map(fn (Post $p) => $p->toCard())->all();
    }

    /** @return array<string, mixed> */
    public function site(string $path): array
    {
        $s = trans('site');
        $locale = App::getLocale();
        $rest = self::unprefixed($path);
        $services = array_map(fn (array $x) => [
            'label' => $x['title'], 'url' => $x['url'], 'current' => self::current($x['url'], $path),
        ], $this->services());
        $links = fn ($v) => $v === 'services' ? $services : array_map(
            fn (array $l) => ['label' => $l['label'], 'url' => self::href($l['url'])], $v
        );

        return [
            'locale' => $locale,
            'dir' => config("site.locales.{$locale}.dir", 'ltr'),
            'multilingual' => count(config('site.locales')) > 1,
            'sheet_side' => config("site.locales.{$locale}.dir") === 'rtl' ? 'left' : 'right',
            'languages' => array_map(fn (string $code, array $l) => [
                'code' => $code,
                'label' => $l['label'],
                'name' => $l['name'],
                'flag' => 'flag-'.$code,
                'url' => self::href($rest, $code),
                'current' => $code === $locale ? 'page' : null,
            ], array_keys(config('site.locales')), config('site.locales')),
            'ui' => $s['ui'],
            'name' => $s['name'],
            'initial' => mb_strtoupper(mb_substr($s['name'], 0, 1)),
            'tagline' => $s['tagline'],
            'description' => $s['description'],
            'home_url' => self::href('/'),
            'cta' => ['label' => $s['cta']['label'], 'url' => self::href($s['cta']['url'])],
            'nav' => array_map(fn (array $i) => [
                'label' => $i['label'],
                'url' => self::href($i['url']),
                'current' => self::current(self::href($i['url']), $path),
                'children' => isset($i['children']) ? $links($i['children']) : null,
            ], $s['nav']),
            'footer' => array_map(fn (array $c) => ['title' => $c['title'], 'links' => $links($c['links'])], $s['footer']),
            'social' => $s['social'],
            'contact' => $s['contact'] + [
                'email_url' => 'mailto:'.$s['contact']['email'],
                'phone_url' => 'tel:'.preg_replace('/\s+/', '', $s['contact']['phone']),
            ],
            'year' => (int) date('Y'),
            'copyright' => $s['copyright'],
            'copyright_line' => '© '.date('Y').' '.$s['name'].' · '.$s['copyright'],
@@if auth@@
            'account' => auth()->check()
                ? ['url' => self::href(config('site.auth.routes.account')), 'label' => $s['ui']['account']]
                : ['url' => self::href(config('site.auth.routes.sign_in')), 'label' => $s['ui']['sign_in']],
@@else@@
            'account' => null,
@@end@@
        ];
    }
@@if auth@@

    /**
     * Pages connexion / inscription (mêmes données qu'Astro et Wagtail) ; le mot de passe n'est jamais ré-affiché.
     *
     * @param  array<string, mixed>  $values
     * @return array<string, mixed>
     */
    public static function authPage(string $kind, ?string $error = null, array $values = [], ?string $notice = null): array
    {
        $ui = trans('site.ui');
        $other = $kind === 'sign_up' ? 'sign_in' : 'sign_up';
        $back = in_array($kind, ['forgot', 'reset', 'verify'], true);
        $fields = config('site.auth.fields.'.$kind);
        if ($kind === 'reset') {
            // Fortify attend `password_confirmation` et l'e-mail (https://laravel.com/docs/fortify#resetting-the-password).
            $fields = array_map(function (array $f) {
                if ($f['name'] === 'password_confirm') {
                    $f['name'] = 'password_confirmation';
                }
                return $f;
            }, $fields);
            $hasEmail = (bool) array_filter($fields, fn (array $f) => $f['name'] === 'email');
            if (! $hasEmail) {
                array_unshift($fields, ['name' => 'email', 'type' => 'email', 'autocomplete' => 'email']);
            }
        }

        return [
            'title' => $ui[$kind],
            'lead' => $ui[$kind.'_lead'],
            'submit' => $kind === 'verify' ? $ui['verify_resend'] : $ui[$kind.'_submit'],
            'error' => $error,
            'notice' => $notice,
            'token' => (string) ($values['token'] ?? ''),
            // Formulaire envoyé aux routes POST de Fortify (config/fortify.php : paths).
            'action' => url(config('site.auth.routes.'.$kind)),
            'fields' => array_map(fn (array $f) => $f + [
                'id' => 'auth-'.$f['name'],
                'label' => $ui['field_'.($f['name'] === 'password_confirmation' ? 'password_confirm' : $f['name'])],
                'value' => $f['type'] === 'password' ? '' : (string) ($values[$f['name']] ?? ''),
            ], $fields),
            'forgot_url' => $kind === 'sign_in' ? self::href(config('site.auth.routes.forgot')) : '',
            'forgot_label' => $kind === 'sign_in' ? $ui['forgot'] : '',
            'alt_text' => $back ? $ui['have_account'] : $ui[$kind === 'sign_in' ? 'no_account' : 'have_account'],
            'alt_label' => $back ? $ui['sign_in'] : $ui[$other],
            'alt_url' => self::href(config('site.auth.routes.'.($back ? 'sign_in' : $other))),
        ];
    }

    /** @return array<string, mixed> */
    public static function accountPage(\App\Models\User $user): array
    {
        return [
            'title' => trans('site.ui.account'),
            'lead' => trans('site.ui.account_lead'),
            'name' => $user->name,
            'email' => $user->email,
            'logout_action' => url('/auth/sign-out'),
        ];
    }
@@end@@

    /**
     * Sections d'une page avec listes et formulaire résolus.
     *
     * @param  array{sent?: bool, values?: array<string, mixed>, errors?: array<string, string>}  $state
     * @return array<string, mixed>
     */
    public function page(string $key, array $state = []): array
    {
        $page = trans("site.pages.$key");
        $fix = fn (?array $a) => $a ? ['label' => $a['label'], 'url' => self::href($a['url'])] : null;
        $page['sections'] = array_map(function (array $s) use ($page, $state, $fix) {
            $s['link'] = $fix($s['link'] ?? null);

            return match ($s['type']) {
                'services' => $s + ['items' => array_slice($this->services(), 0, $s['limit'] ?: null)],
                'posts' => $s + ['items' => array_slice($this->posts(), 0, $s['limit'] ?: null)],
                'hero' => array_merge($s, ['primary' => $fix($s['primary']), 'secondary' => $fix($s['secondary'] ?? null)]),
                'cta' => array_merge($s, ['action' => $fix($s['action'])]),
                'contact' => $s + [
                    'action' => self::href($page['url']),
                    'sent' => (bool) ($state['sent'] ?? false),
                    'fields' => array_map(function (array $f) use ($state) {
                        $error = $state['errors'][$f['name']] ?? null;
                        $id = 'contact-'.$f['name'];

                        return $f + [
                            'id' => $id,
                            'textarea' => $f['type'] === 'textarea',
                            'value' => (string) ($state['values'][$f['name']] ?? ''),
                            'error' => $error,
                            'invalid' => $error ? 'true' : null,
                            'error_id' => $error ? $id.'-error' : null,
                        ];
                    }, trans('site.contact_fields')),
                ],
                default => $s,
            };
        }, $page['sections']);

        return $page;
    }

    /** @return list<array{label: string, url: string}> */
    public static function crumbs(string $label, string $url): array
    {
        return [['label' => trans('site.ui.home'), 'url' => self::href('/')], ['label' => $label, 'url' => self::href($url)]];
    }
}
