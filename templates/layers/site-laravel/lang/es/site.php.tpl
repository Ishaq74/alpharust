@@meta when=lang_es@@
<?php

// Généré par tools/dsgen/vitrine (spec.py) : même contenu qu’Astro et Wagtail.
// Textes du site en « es » : lus par App\Support\SiteData via trans('site').

return [
    'name' => '@@title@@',
    'tagline' => 'Sitios web rápidos, accesibles y fáciles de hacer evolucionar.',
    'description' => 'Agencia web independiente: creación de sitios, rediseño, accesibilidad y mantenimiento.',
    'cta' => [
        'label' => 'Solicitar un presupuesto',
        'url' => '/contact',
    ],
    'contact' => [
        'email' => 'contact@exemple.fr',
        'phone' => '+33 1 23 45 67 89',
        'address' => '12 rue de la Paix, 75002 París',
        'hours' => 'De lunes a viernes, de 9:00 a 18:00',
    ],
    'social' => [
        [
            'label' => 'GitHub',
            'url' => 'https://github.com/', // alpharust-ignore: no-hardcoded-urls
            'icon' => 'github',
        ],
        [
            'label' => 'LinkedIn',
            'url' => 'https://www.linkedin.com/', // alpharust-ignore: no-hardcoded-urls
            'icon' => 'linkedin',
        ],
        [
            'label' => 'Mastodon',
            'url' => 'https://mastodon.social/', // alpharust-ignore: no-hardcoded-urls
            'icon' => 'mastodon',
        ],
    ],
    'nav' => [
        [
            'label' => 'Inicio',
            'url' => '/',
        ],
        [
            'label' => 'Servicios',
            'url' => '/services',
            'children' => 'services',
        ],
        [
            'label' => 'Blog',
            'url' => '/blog',
        ],
        [
            'label' => 'Quiénes somos',
            'url' => '/a-propos',
        ],
        [
            'label' => 'Contacto',
            'url' => '/contact',
        ],
    ],
    'footer' => [
        [
            'title' => 'Navegación',
            'links' => [
                [
                    'label' => 'Inicio',
                    'url' => '/',
                ],
                [
                    'label' => 'Blog',
                    'url' => '/blog',
                ],
                [
                    'label' => 'Quiénes somos',
                    'url' => '/a-propos',
                ],
                [
                    'label' => 'Contacto',
                    'url' => '/contact',
                ],
            ],
        ],
        [
            'title' => 'Servicios',
            'links' => 'services',
        ],
        [
            'title' => 'Información',
            'links' => [
                [
                    'label' => 'Aviso legal',
                    'url' => '/mentions-legales',
                ],
                [
                    'label' => 'Política de privacidad',
                    'url' => '/confidentialite',
                ],
            ],
        ],
    ],
    'copyright' => 'Todos los derechos reservados.',
    'pages' => [
        'home' => [
            'url' => '/',
            'title' => 'Inicio',
            'seo_title' => null,
            'description' => 'Agencia web independiente: creación de sitios, rediseño, accesibilidad y mantenimiento.',
            'sections' => [
                [
                    'type' => 'hero',
                    'badge' => 'Agencia web independiente',
                    'title' => 'Sitios rápidos, accesibles y fáciles de hacer evolucionar',
                    'lead' => 'Diseñamos y mantenemos sitios que cargan en menos de un segundo, cumplen el RGAA y siguen siendo fáciles de modificar.',
                    'primary' => [
                        'label' => 'Solicitar un presupuesto',
                        'url' => '/contact',
                    ],
                    'secondary' => [
                        'label' => 'Ver nuestros servicios',
                        'url' => '/services',
                    ],
                ],
                [
                    'type' => 'stats',
                    'items' => [
                        [
                            'value' => '98/100',
                            'label' => 'Puntuación media en Lighthouse',
                        ],
                        [
                            'value' => 'AA',
                            'label' => 'Nivel RGAA objetivo',
                        ],
                        [
                            'value' => '< 1 s',
                            'label' => 'Visualización del contenido',
                        ],
                        [
                            'value' => '12 años',
                            'label' => 'De experiencia',
                        ],
                    ],
                ],
                [
                    'type' => 'features',
                    'title' => 'Por qué elegirnos',
                    'lead' => 'Cuatro compromisos en cada proyecto.',
                    'items' => [
                        [
                            'icon' => 'zap',
                            'title' => 'Rendimiento',
                            'text' => 'Páginas ligeras, imágenes optimizadas y puntuaciones medidas en cada entrega.',
                        ],
                        [
                            'icon' => 'accessibility',
                            'title' => 'Accesibilidad',
                            'text' => 'Navegación con teclado, contrastes controlados y una semántica cuidada.',
                        ],
                        [
                            'icon' => 'pencil',
                            'title' => 'Autonomía',
                            'text' => 'Usted modifica sus contenidos sin tener que llamarnos.',
                        ],
                        [
                            'icon' => 'shield',
                            'title' => 'Tranquilidad',
                            'text' => 'Actualizaciones, copias de seguridad y supervisión incluidas.',
                        ],
                    ],
                ],
                [
                    'type' => 'services',
                    'title' => 'Nuestros servicios',
                    'lead' => 'De la creación al mantenimiento.',
                    'limit' => 3,
                    'link' => [
                        'label' => 'Todos los servicios',
                        'url' => '/services',
                    ],
                ],
                [
                    'type' => 'testimonials',
                    'title' => 'Confían en nosotros',
                    'items' => [
                        [
                            'quote' => 'Nuestro nuevo sitio es el doble de rápido y nuestras solicitudes de presupuesto han aumentado un 40 %.',
                            'name' => 'Sophie Laurent',
                            'role' => 'Directora, Atelier Laurent',
                            'initials' => 'SL',
                        ],
                        [
                            'quote' => 'Una auditoría de accesibilidad clara y correcciones entregadas en tres semanas.',
                            'name' => 'Marc Petit',
                            'role' => 'Responsable digital, Ayuntamiento de Montreuil',
                            'initials' => 'MP',
                        ],
                        [
                            'quote' => 'Publicamos nuestras noticias en cinco minutos, sin ayuda.',
                            'name' => 'Léa Moreau',
                            'role' => 'Responsable de comunicación, Asociación Horizon',
                            'initials' => 'LM',
                        ],
                    ],
                ],
                [
                    'type' => 'posts',
                    'title' => 'Últimos artículos',
                    'lead' => 'Consejos y experiencias.',
                    'limit' => 3,
                    'link' => [
                        'label' => 'Todo el blog',
                        'url' => '/blog',
                    ],
                ],
                [
                    'type' => 'faq',
                    'title' => 'Preguntas frecuentes',
                    'items' => [
                        [
                            'question' => '¿Cuánto tiempo se tarda en crear un sitio?',
                            'answer' => 'Entre cuatro y ocho semanas, según el número de páginas y de funcionalidades.',
                        ],
                        [
                            'question' => '¿Podré modificar mi sitio yo mismo?',
                            'answer' => 'Sí: cada sitio se entrega con un panel de administración y una formación.',
                        ],
                        [
                            'question' => '¿Será accesible mi sitio?',
                            'answer' => 'Apuntamos al nivel AA del RGAA y entregamos una declaración de accesibilidad.',
                        ],
                        [
                            'question' => '¿Ofrecen mantenimiento?',
                            'answer' => 'Sí, con una cuota mensual que incluye actualizaciones, copias de seguridad y pequeñas mejoras.',
                        ],
                    ],
                ],
                [
                    'type' => 'cta',
                    'title' => '¿Tiene un proyecto en mente?',
                    'text' => 'Hablemos: respuesta en 24 horas laborables.',
                    'action' => [
                        'label' => 'Solicitar un presupuesto',
                        'url' => '/contact',
                    ],
                ],
            ],
        ],
        'about' => [
            'url' => '/a-propos',
            'title' => 'Quiénes somos',
            'description' => 'Quiénes somos, nuestra misión y nuestros valores.',
            'sections' => [
                [
                    'type' => 'page_header',
                    'eyebrow' => 'Quiénes somos',
                    'title' => 'Un equipo pequeño, con grandes exigencias',
                    'lead' => 'Desarrolladores, diseñadores y expertos en accesibilidad unidos en torno a una web sostenible.',
                ],
                [
                    'type' => 'text',
                    'title' => 'Nuestra misión',
                    'body' => '<p>Creemos que un buen sitio es <strong>rápido, accesible y sobrio</strong>. Rápido, porque cada segundo cuenta. Accesible, porque la web es para todo el mundo. Sobrio, porque el mejor código es el que no se escribe.</p>
<p>Desde 2014 acompañamos a artesanos, asociaciones, administraciones locales y pymes, desde el primer taller hasta el mantenimiento.</p>',
                ],
                [
                    'type' => 'features',
                    'title' => 'Nuestros valores',
                    'lead' => null,
                    'items' => [
                        [
                            'icon' => 'heart',
                            'title' => 'Transparencia',
                            'text' => 'Presupuestos detallados, código abierto y ninguna dependencia de proveedor.',
                        ],
                        [
                            'icon' => 'leaf',
                            'title' => 'Sobriedad',
                            'text' => 'Menos dependencias, menos datos, menos energía.',
                        ],
                        [
                            'icon' => 'users',
                            'title' => 'Cercanía',
                            'text' => 'Un único interlocutor, con contacto directo.',
                        ],
                    ],
                ],
                [
                    'type' => 'team',
                    'title' => 'El equipo',
                    'lead' => 'Cuatro personas, todas en París.',
                    'items' => [
                        [
                            'name' => 'Camille Martin',
                            'role' => 'Fundadora, desarrolladora',
                            'initials' => 'CM',
                        ],
                        [
                            'name' => 'Inès Benali',
                            'role' => 'Experta en accesibilidad',
                            'initials' => 'IB',
                        ],
                        [
                            'name' => 'Thomas Roux',
                            'role' => 'Diseñador UI',
                            'initials' => 'TR',
                        ],
                        [
                            'name' => 'Hugo Lefèvre',
                            'role' => 'Desarrollador back-end',
                            'initials' => 'HL',
                        ],
                    ],
                ],
                [
                    'type' => 'cta',
                    'title' => 'Trabajemos juntos',
                    'text' => 'Cuéntenos su proyecto y le responderemos rápidamente.',
                    'action' => [
                        'label' => 'Contactar',
                        'url' => '/contact',
                    ],
                ],
            ],
        ],
        'services' => [
            'url' => '/services',
            'title' => 'Servicios',
            'description' => 'Creación, rediseño, accesibilidad y mantenimiento de sitios web.',
            'sections' => [
                [
                    'type' => 'page_header',
                    'eyebrow' => 'Servicios',
                    'title' => 'Lo que hacemos',
                    'lead' => 'Cuatro ofertas claras, combinables según su proyecto.',
                ],
                [
                    'type' => 'services',
                    'title' => null,
                    'lead' => null,
                    'limit' => 0,
                    'link' => null,
                ],
                [
                    'type' => 'cta',
                    'title' => '¿Necesita consejo?',
                    'text' => 'Le ayudamos a elegir la fórmula adecuada.',
                    'action' => [
                        'label' => 'Solicitar un presupuesto',
                        'url' => '/contact',
                    ],
                ],
            ],
        ],
        'blog' => [
            'url' => '/blog',
            'title' => 'Blog',
            'description' => 'Consejos y experiencias sobre una web rápida y accesible.',
            'sections' => [
                [
                    'type' => 'page_header',
                    'eyebrow' => 'Blog',
                    'title' => 'Artículos y consejos',
                    'lead' => 'Rendimiento, accesibilidad, decisiones técnicas: lo que aprendemos sobre el terreno.',
                ],
                [
                    'type' => 'posts',
                    'title' => null,
                    'lead' => null,
                    'limit' => 0,
                    'link' => null,
                ],
            ],
        ],
        'contact' => [
            'url' => '/contact',
            'title' => 'Contacto',
            'description' => 'Escríbanos: respuesta en 24 horas laborables.',
            'sections' => [
                [
                    'type' => 'page_header',
                    'eyebrow' => 'Contacto',
                    'title' => 'Hablemos de su proyecto',
                    'lead' => 'Rellene el formulario o escríbanos directamente; respondemos en 24 horas laborables.',
                ],
                [
                    'type' => 'contact',
                    'title' => 'Escríbanos',
                    'success' => '¡Gracias! Su mensaje se ha enviado correctamente.',
                    'submit' => 'Enviar el mensaje',
                ],
            ],
        ],
        'legal' => [
            'url' => '/mentions-legales',
            'title' => 'Aviso legal',
            'description' => 'Aviso legal del sitio.',
            'sections' => [
                [
                    'type' => 'page_header',
                    'eyebrow' => null,
                    'title' => 'Aviso legal',
                    'lead' => null,
                ],
                [
                    'type' => 'text',
                    'title' => null,
                    'body' => '<h2 id="editor">Editor</h2>
<p>Este sitio lo edita <strong>@@title@@</strong>, 12 rue de la Paix, 75002 París. Contacto: contact@exemple.fr.</p>
<h2 id="alojamiento">Alojamiento</h2>
<p>El sitio está alojado por su proveedor de alojamiento; sus datos figuran en el contrato de servicio.</p>
<h2 id="propiedad-intelectual">Propiedad intelectual</h2>
<p>Los textos, imágenes y elementos gráficos de este sitio están protegidos. Queda prohibida cualquier reproducción sin autorización.</p>',
                ],
            ],
        ],
        'privacy' => [
            'url' => '/confidentialite',
            'title' => 'Política de privacidad',
            'description' => 'Cómo tratamos sus datos personales.',
            'sections' => [
                [
                    'type' => 'page_header',
                    'eyebrow' => null,
                    'title' => 'Política de privacidad',
                    'lead' => null,
                ],
                [
                    'type' => 'text',
                    'title' => null,
                    'body' => '<h2 id="datos-recogidos">Datos recogidos</h2>
<p>El formulario de contacto recoge su nombre, su dirección de correo electrónico y su mensaje, únicamente para responderle.</p>
<h2 id="plazo-de-conservación">Plazo de conservación</h2>
<p>Los mensajes se conservan durante doce meses y después se eliminan.</p>
<h2 id="sus-derechos">Sus derechos</h2>
<p>Puede solicitar el acceso, la rectificación o la supresión de sus datos escribiendo a contact@exemple.fr.</p>',
                ],
            ],
        ],
    ],
    'contact_fields' => [
        [
            'name' => 'nom',
            'label' => 'Nombre',
            'type' => 'text',
            'autocomplete' => 'name',
            'required' => true,
        ],
        [
            'name' => 'email',
            'label' => 'Correo electrónico',
            'type' => 'email',
            'autocomplete' => 'email',
            'required' => true,
        ],
        [
            'name' => 'sujet',
            'label' => 'Asunto',
            'type' => 'text',
            'autocomplete' => 'off',
            'required' => false,
        ],
        [
            'name' => 'message',
            'label' => 'Mensaje',
            'type' => 'textarea',
            'autocomplete' => 'off',
            'required' => true,
        ],
    ],
    'ui' => [
        'skip' => 'Ir al contenido',
        'main_nav' => 'Navegación principal',
        'mobile_nav' => 'Navegación móvil',
        'theme' => 'Cambiar tema',
        'open_menu' => 'Abrir el menú',
        'social' => 'Redes sociales',
        'language' => 'Idioma',
        'contact' => 'Contacto',
        'more' => 'Más información',
        'more_label' => 'Más información: ',
        'details' => 'Datos de contacto',
        'included' => 'Qué incluye',
        'all_posts' => 'Todos los artículos',
        'services' => 'Servicios',
        'blog' => 'Blog',
        'home' => 'Inicio',
        'not_found' => 'Página no encontrada',
        'not_found_text' => 'La página solicitada no existe o se ha movido.',
        'back_home' => 'Volver al inicio',
        'required' => 'Este campo es obligatorio.',
        'invalid_email' => 'Dirección de correo electrónico no válida.',
        'sign_in' => 'Iniciar sesión',
        'sign_in_lead' => 'Acceda a su área de cliente.',
        'sign_in_submit' => 'Iniciar sesión',
        'sign_up' => 'Crear una cuenta',
        'sign_up_lead' => 'Solo le llevará unos segundos.',
        'sign_up_submit' => 'Crear mi cuenta',
        'account' => 'Mi cuenta',
        'account_lead' => 'Ha iniciado sesión.',
        'sign_out' => 'Cerrar sesión',
        'field_name' => 'Nombre',
        'field_email' => 'Correo electrónico',
        'field_password' => 'Contraseña',
        'no_account' => '¿Aún no tiene cuenta?',
        'have_account' => '¿Ya tiene cuenta?',
        'err_credentials' => 'Correo electrónico o contraseña incorrectos.',
        'err_exists' => 'Ya existe una cuenta con esta dirección.',
        'err_password' => 'La contraseña debe tener al menos 8 caracteres.',
        'err_required' => 'Todos los campos son obligatorios.',
        'err_generic' => 'Se ha producido un error; inténtelo de nuevo.',
        'forgot' => '¿Has olvidado tu contraseña?',
        'forgot_lead' => 'Indica tu correo y te enviaremos un enlace de restablecimiento.',
        'forgot_submit' => 'Enviar el enlace',
        'forgot_sent' => 'Si existe una cuenta con esta dirección, acabamos de enviar un correo.',
        'reset' => 'Nueva contraseña',
        'reset_lead' => 'Elige una contraseña de al menos 8 caracteres.',
        'reset_submit' => 'Guardar la contraseña',
        'reset_done' => 'Tu contraseña se ha actualizado. Ya puedes iniciar sesión.',
        'verify' => 'Verifica tu correo',
        'verify_lead' => 'Te hemos enviado un enlace de confirmación. Revisa tu bandeja de entrada.',
        'verify_resend' => 'Reenviar el correo',
        'verify_sent' => 'Se ha enviado un nuevo enlace de confirmación.',
        'verify_ok' => 'Tu dirección de correo está confirmada.',
        'field_password_confirm' => 'Confirmar la contraseña',
        'err_unverified' => 'Confirma tu correo antes de iniciar sesión.',
        'mail_subject' => 'Nuevo mensaje desde el sitio web',
        'menu_main' => 'Principal',
    ],
];
