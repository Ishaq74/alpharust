<?php

// Généré par tools/dsgen/vitrine (spec.py) : même contenu qu’Astro et Wagtail.
// Langues du site (localisation officielle de Laravel, doc « localization ») : celles choisies à la génération
// (--langs). dir : sens d'écriture (rtl pour l'arabe) ; date : format Carbon translatedFormat des articles.
// Le contenu (navigation, pied de page, pages, libellés) est dans lang/<langue>/site.php ; les services et
// les articles sont en base, une ligne par langue (modèles Service et Post), semés depuis database/data/site/<langue>.php.

return [
    'locale' => 'fr',
    'locales' => [
        'fr' => [
            'name' => 'Français',
            'label' => 'FR',
            'dir' => 'ltr',
            'date' => 'j F Y',
            'og' => 'fr_FR',
        ],
@@if lang_en@@
        'en' => [
            'name' => 'English',
            'label' => 'EN',
            'dir' => 'ltr',
            'date' => 'F j, Y',
            'og' => 'en_US',
        ],
@@end@@
@@if lang_es@@
        'es' => [
            'name' => 'Español',
            'label' => 'ES',
            'dir' => 'ltr',
            'date' => 'j \\d\\e F \\d\\e Y',
            'og' => 'es_ES',
        ],
@@end@@
@@if lang_ar@@
        'ar' => [
            'name' => 'العربية',
            'label' => 'AR',
            'dir' => 'rtl',
            'date' => 'j F Y',
            'og' => 'ar_AR',
        ],
@@end@@
    ],
    'auth' => [
        'routes' => [
            'sign_in' => '/auth/sign-in',
            'sign_up' => '/auth/sign-up',
            'account' => '/auth/dashboard',
            'forgot' => '/auth/forgot',
            'reset' => '/auth/reset',
            'verify' => '/auth/verify',
        ],
        'fields' => [
            'sign_in' => [
                [
                    'name' => 'email',
                    'type' => 'email',
                    'autocomplete' => 'email',
                ],
                [
                    'name' => 'password',
                    'type' => 'password',
                    'autocomplete' => 'current-password',
                ],
            ],
            'sign_up' => [
                [
                    'name' => 'name',
                    'type' => 'text',
                    'autocomplete' => 'name',
                ],
                [
                    'name' => 'email',
                    'type' => 'email',
                    'autocomplete' => 'email',
                ],
                [
                    'name' => 'password',
                    'type' => 'password',
                    'autocomplete' => 'new-password',
                ],
            ],
            'forgot' => [
                [
                    'name' => 'email',
                    'type' => 'email',
                    'autocomplete' => 'email',
                ],
            ],
            'reset' => [
                [
                    'name' => 'password',
                    'type' => 'password',
                    'autocomplete' => 'new-password',
                ],
                [
                    'name' => 'password_confirm',
                    'type' => 'password',
                    'autocomplete' => 'new-password',
                ],
            ],
            'verify' => [
                [
                    'name' => 'email',
                    'type' => 'email',
                    'autocomplete' => 'email',
                ],
            ],
        ],
        'password_min' => 8,
    ],
];
