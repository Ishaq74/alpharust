@@meta when=lang_ar@@
<?php

// Généré par tools/dsgen/vitrine (spec.py) : même contenu qu’Astro et Wagtail.
// Textes du site en « ar » : lus par App\Support\SiteData via trans('site').

return [
    'name' => '@@title@@',
    'tagline' => 'مواقع ويب سريعة وسهلة الوصول ويسهل تطويرها.',
    'description' => 'وكالة ويب مستقلة: إنشاء المواقع، وإعادة التصميم، وإمكانية الوصول، والصيانة.',
    'cta' => [
        'label' => 'اطلبوا عرض سعر',
        'url' => '/contact',
    ],
    'contact' => [
        'email' => 'contact@exemple.fr',
        'phone' => '+33 1 23 45 67 89',
        'address' => '12 rue de la Paix, 75002 Paris',
        'hours' => 'من الاثنين إلى الجمعة، من 9:00 إلى 18:00',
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
            'label' => 'الرئيسية',
            'url' => '/',
        ],
        [
            'label' => 'الخدمات',
            'url' => '/services',
            'children' => 'services',
        ],
        [
            'label' => 'المدونة',
            'url' => '/blog',
        ],
        [
            'label' => 'من نحن',
            'url' => '/a-propos',
        ],
        [
            'label' => 'اتصل بنا',
            'url' => '/contact',
        ],
    ],
    'footer' => [
        [
            'title' => 'التنقل',
            'links' => [
                [
                    'label' => 'الرئيسية',
                    'url' => '/',
                ],
                [
                    'label' => 'المدونة',
                    'url' => '/blog',
                ],
                [
                    'label' => 'من نحن',
                    'url' => '/a-propos',
                ],
                [
                    'label' => 'اتصل بنا',
                    'url' => '/contact',
                ],
            ],
        ],
        [
            'title' => 'الخدمات',
            'links' => 'services',
        ],
        [
            'title' => 'معلومات',
            'links' => [
                [
                    'label' => 'الإشعار القانوني',
                    'url' => '/mentions-legales',
                ],
                [
                    'label' => 'سياسة الخصوصية',
                    'url' => '/confidentialite',
                ],
            ],
        ],
    ],
    'copyright' => 'جميع الحقوق محفوظة.',
    'pages' => [
        'home' => [
            'url' => '/',
            'title' => 'الرئيسية',
            'seo_title' => null,
            'description' => 'وكالة ويب مستقلة: إنشاء المواقع، وإعادة التصميم، وإمكانية الوصول، والصيانة.',
            'sections' => [
                [
                    'type' => 'hero',
                    'badge' => 'وكالة ويب مستقلة',
                    'title' => 'مواقع سريعة وسهلة الوصول ويسهل تطويرها',
                    'lead' => 'نصمم مواقع تُحمَّل في أقل من ثانية، وتحترم معايير RGAA، وتبقى سهلة التعديل، ونتولى صيانتها.',
                    'primary' => [
                        'label' => 'اطلبوا عرض سعر',
                        'url' => '/contact',
                    ],
                    'secondary' => [
                        'label' => 'اكتشفوا خدماتنا',
                        'url' => '/services',
                    ],
                ],
                [
                    'type' => 'stats',
                    'items' => [
                        [
                            'value' => '98/100',
                            'label' => 'متوسط نتيجة Lighthouse',
                        ],
                        [
                            'value' => 'AA',
                            'label' => 'مستوى RGAA المستهدف',
                        ],
                        [
                            'value' => '< 1 ث',
                            'label' => 'عرض المحتوى',
                        ],
                        [
                            'value' => '12 عامًا',
                            'label' => 'من الخبرة',
                        ],
                    ],
                ],
                [
                    'type' => 'features',
                    'title' => 'لماذا تختاروننا',
                    'lead' => 'أربعة التزامات في كل مشروع.',
                    'items' => [
                        [
                            'icon' => 'zap',
                            'title' => 'الأداء',
                            'text' => 'صفحات خفيفة، وصور محسّنة، ونتائج تُقاس عند كل تسليم.',
                        ],
                        [
                            'icon' => 'accessibility',
                            'title' => 'إمكانية الوصول',
                            'text' => 'تنقل بلوحة المفاتيح، وتباين مضبوط، وبنية دلالية متقنة.',
                        ],
                        [
                            'icon' => 'pencil',
                            'title' => 'الاستقلالية',
                            'text' => 'تعدّلون محتواكم دون الحاجة إلى الاتصال بنا.',
                        ],
                        [
                            'icon' => 'shield',
                            'title' => 'راحة البال',
                            'text' => 'التحديثات والنسخ الاحتياطية والمراقبة مشمولة.',
                        ],
                    ],
                ],
                [
                    'type' => 'services',
                    'title' => 'خدماتنا',
                    'lead' => 'من الإنشاء إلى الصيانة.',
                    'limit' => 3,
                    'link' => [
                        'label' => 'جميع الخدمات',
                        'url' => '/services',
                    ],
                ],
                [
                    'type' => 'testimonials',
                    'title' => 'يثقون بنا',
                    'items' => [
                        [
                            'quote' => 'موقعنا الجديد أسرع بمرتين، وارتفعت طلبات عروض الأسعار لدينا بنسبة 40%.',
                            'name' => 'Sophie Laurent',
                            'role' => 'مديرة، Atelier Laurent',
                            'initials' => 'SL',
                        ],
                        [
                            'quote' => 'تدقيق واضح لإمكانية الوصول، وتصحيحات سُلّمت خلال ثلاثة أسابيع.',
                            'name' => 'Marc Petit',
                            'role' => 'مسؤول التحول الرقمي، بلدية مونتروي',
                            'initials' => 'MP',
                        ],
                        [
                            'quote' => 'ننشر أخبارنا في خمس دقائق، دون مساعدة.',
                            'name' => 'Léa Moreau',
                            'role' => 'مسؤولة الاتصال، جمعية Horizon',
                            'initials' => 'LM',
                        ],
                    ],
                ],
                [
                    'type' => 'posts',
                    'title' => 'أحدث المقالات',
                    'lead' => 'نصائح وخبرات من الميدان.',
                    'limit' => 3,
                    'link' => [
                        'label' => 'المدونة كاملة',
                        'url' => '/blog',
                    ],
                ],
                [
                    'type' => 'faq',
                    'title' => 'الأسئلة الشائعة',
                    'items' => [
                        [
                            'question' => 'كم يستغرق إنشاء موقع؟',
                            'answer' => 'من أربعة إلى ثمانية أسابيع حسب عدد الصفحات والوظائف.',
                        ],
                        [
                            'question' => 'هل سأتمكن من تعديل موقعي بنفسي؟',
                            'answer' => 'نعم: يُسلَّم كل موقع مع لوحة إدارة ودورة تدريبية.',
                        ],
                        [
                            'question' => 'هل سيكون موقعي سهل الوصول؟',
                            'answer' => 'نستهدف المستوى AA من معايير RGAA ونسلّم بيانًا لإمكانية الوصول.',
                        ],
                        [
                            'question' => 'هل تقدمون خدمة الصيانة؟',
                            'answer' => 'نعم، باشتراك شهري يشمل التحديثات والنسخ الاحتياطية والتحسينات الصغيرة.',
                        ],
                    ],
                ],
                [
                    'type' => 'cta',
                    'title' => 'لديكم مشروع؟',
                    'text' => 'لنتحدث: نرد خلال 24 ساعة عمل.',
                    'action' => [
                        'label' => 'اطلبوا عرض سعر',
                        'url' => '/contact',
                    ],
                ],
            ],
        ],
        'about' => [
            'url' => '/a-propos',
            'title' => 'من نحن',
            'description' => 'من نحن، ومهمتنا، وقيمنا.',
            'sections' => [
                [
                    'type' => 'page_header',
                    'eyebrow' => 'من نحن',
                    'title' => 'فريق صغير بمعايير عالية',
                    'lead' => 'مطورون ومصممون وخبراء في إمكانية الوصول، يجمعهم الويب المستدام.',
                ],
                [
                    'type' => 'text',
                    'title' => 'مهمتنا',
                    'body' => '<p>نؤمن بأن الموقع الجيد <strong>سريع وسهل الوصول ومقتصد</strong>. سريع، لأن كل ثانية مهمة. سهل الوصول، لأن الويب للجميع. مقتصد، لأن أفضل شيفرة هي تلك التي لا نكتبها.</p>
<p>منذ عام 2014 نرافق الحرفيين والجمعيات والجماعات المحلية والشركات الصغيرة والمتوسطة، من ورشة العمل الأولى حتى الصيانة.</p>',
                ],
                [
                    'type' => 'features',
                    'title' => 'قيمنا',
                    'lead' => null,
                    'items' => [
                        [
                            'icon' => 'heart',
                            'title' => 'الشفافية',
                            'text' => 'عروض أسعار مفصلة، وشيفرة مفتوحة، ودون أي ارتباط إلزامي بمزوّد.',
                        ],
                        [
                            'icon' => 'leaf',
                            'title' => 'الاعتدال',
                            'text' => 'تبعيات أقل، وبيانات أقل، وطاقة أقل.',
                        ],
                        [
                            'icon' => 'users',
                            'title' => 'القرب',
                            'text' => 'محاور واحد يمكن التواصل معه مباشرة.',
                        ],
                    ],
                ],
                [
                    'type' => 'team',
                    'title' => 'الفريق',
                    'lead' => 'أربعة أشخاص، جميعهم في باريس.',
                    'items' => [
                        [
                            'name' => 'Camille Martin',
                            'role' => 'مؤسِّسة ومطوِّرة',
                            'initials' => 'CM',
                        ],
                        [
                            'name' => 'Inès Benali',
                            'role' => 'خبيرة في إمكانية الوصول',
                            'initials' => 'IB',
                        ],
                        [
                            'name' => 'Thomas Roux',
                            'role' => 'مصمم واجهات المستخدم',
                            'initials' => 'TR',
                        ],
                        [
                            'name' => 'Hugo Lefèvre',
                            'role' => 'مطوّر الواجهة الخلفية',
                            'initials' => 'HL',
                        ],
                    ],
                ],
                [
                    'type' => 'cta',
                    'title' => 'لنعمل معًا',
                    'text' => 'عرّفونا بمشروعكم، وسنعود إليكم سريعًا.',
                    'action' => [
                        'label' => 'تواصلوا معنا',
                        'url' => '/contact',
                    ],
                ],
            ],
        ],
        'services' => [
            'url' => '/services',
            'title' => 'الخدمات',
            'description' => 'إنشاء المواقع الإلكترونية، وإعادة تصميمها، وإمكانية الوصول، والصيانة.',
            'sections' => [
                [
                    'type' => 'page_header',
                    'eyebrow' => 'الخدمات',
                    'title' => 'ما نقدمه',
                    'lead' => 'أربعة عروض واضحة يمكن الجمع بينها حسب مشروعكم.',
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
                    'title' => 'تحتاجون إلى نصيحة؟',
                    'text' => 'نساعدكم على اختيار الصيغة المناسبة.',
                    'action' => [
                        'label' => 'اطلبوا عرض سعر',
                        'url' => '/contact',
                    ],
                ],
            ],
        ],
        'blog' => [
            'url' => '/blog',
            'title' => 'المدونة',
            'description' => 'نصائح وخبرات حول الويب السريع وسهل الوصول.',
            'sections' => [
                [
                    'type' => 'page_header',
                    'eyebrow' => 'المدونة',
                    'title' => 'مقالات ونصائح',
                    'lead' => 'الأداء، وإمكانية الوصول، والخيارات التقنية: ما نتعلمه في الميدان.',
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
            'title' => 'اتصل بنا',
            'description' => 'راسلونا: نرد خلال 24 ساعة عمل.',
            'sections' => [
                [
                    'type' => 'page_header',
                    'eyebrow' => 'اتصل بنا',
                    'title' => 'لنتحدث عن مشروعكم',
                    'lead' => 'املؤوا النموذج أو راسلونا مباشرة، ونرد خلال 24 ساعة عمل.',
                ],
                [
                    'type' => 'contact',
                    'title' => 'راسلونا',
                    'success' => 'شكرًا! تم إرسال رسالتكم بنجاح.',
                    'submit' => 'إرسال الرسالة',
                ],
            ],
        ],
        'legal' => [
            'url' => '/mentions-legales',
            'title' => 'الإشعار القانوني',
            'description' => 'الإشعار القانوني للموقع.',
            'sections' => [
                [
                    'type' => 'page_header',
                    'eyebrow' => null,
                    'title' => 'الإشعار القانوني',
                    'lead' => null,
                ],
                [
                    'type' => 'text',
                    'title' => null,
                    'body' => '<h2 id="الناشر">الناشر</h2>
<p>ينشر هذا الموقع <strong>@@title@@</strong>، 12 rue de la Paix, 75002 Paris. للتواصل: contact@exemple.fr.</p>
<h2 id="الاستضافة">الاستضافة</h2>
<p>يستضيف الموقع مزود الاستضافة الخاص بكم، وترد بياناته في عقد الخدمة.</p>
<h2 id="الملكية-الفكرية">الملكية الفكرية</h2>
<p>النصوص والصور والعناصر الرسومية في هذا الموقع محمية. يُمنع أي نسخ دون إذن.</p>',
                ],
            ],
        ],
        'privacy' => [
            'url' => '/confidentialite',
            'title' => 'سياسة الخصوصية',
            'description' => 'كيف نعالج بياناتكم الشخصية.',
            'sections' => [
                [
                    'type' => 'page_header',
                    'eyebrow' => null,
                    'title' => 'سياسة الخصوصية',
                    'lead' => null,
                ],
                [
                    'type' => 'text',
                    'title' => null,
                    'body' => '<h2 id="البيانات-المجمعة">البيانات المجمعة</h2>
<p>يجمع نموذج الاتصال اسمكم وبريدكم الإلكتروني ورسالتكم، وذلك فقط للرد عليكم.</p>
<h2 id="مدة-الاحتفاظ">مدة الاحتفاظ</h2>
<p>تُحفظ الرسائل اثني عشر شهرًا، ثم تُحذف.</p>
<h2 id="حقوقكم">حقوقكم</h2>
<p>يمكنكم طلب الاطلاع على بياناتكم أو تصحيحها أو حذفها بمراسلتنا على contact@exemple.fr.</p>',
                ],
            ],
        ],
    ],
    'contact_fields' => [
        [
            'name' => 'nom',
            'label' => 'الاسم',
            'type' => 'text',
            'autocomplete' => 'name',
            'required' => true,
        ],
        [
            'name' => 'email',
            'label' => 'البريد الإلكتروني',
            'type' => 'email',
            'autocomplete' => 'email',
            'required' => true,
        ],
        [
            'name' => 'sujet',
            'label' => 'الموضوع',
            'type' => 'text',
            'autocomplete' => 'off',
            'required' => false,
        ],
        [
            'name' => 'message',
            'label' => 'الرسالة',
            'type' => 'textarea',
            'autocomplete' => 'off',
            'required' => true,
        ],
    ],
    'ui' => [
        'skip' => 'الانتقال إلى المحتوى',
        'main_nav' => 'التنقل الرئيسي',
        'mobile_nav' => 'التنقل على الجوال',
        'theme' => 'تبديل المظهر',
        'open_menu' => 'فتح القائمة',
        'social' => 'شبكات التواصل الاجتماعي',
        'language' => 'اللغة',
        'contact' => 'اتصل بنا',
        'more' => 'اقرأ المزيد',
        'more_label' => 'اقرأ المزيد: ',
        'details' => 'بيانات الاتصال',
        'included' => 'ما تتضمنه الخدمة',
        'all_posts' => 'جميع المقالات',
        'services' => 'الخدمات',
        'blog' => 'المدونة',
        'home' => 'الرئيسية',
        'not_found' => 'الصفحة غير موجودة',
        'not_found_text' => 'الصفحة المطلوبة غير موجودة أو تم نقلها.',
        'back_home' => 'العودة إلى الرئيسية',
        'required' => 'هذا الحقل إلزامي.',
        'invalid_email' => 'عنوان البريد الإلكتروني غير صالح.',
        'sign_in' => 'تسجيل الدخول',
        'sign_in_lead' => 'ادخلوا إلى مساحة العملاء الخاصة بكم.',
        'sign_in_submit' => 'تسجيل الدخول',
        'sign_up' => 'إنشاء حساب',
        'sign_up_lead' => 'لن يستغرق الأمر سوى بضع ثوانٍ.',
        'sign_up_submit' => 'إنشاء حسابي',
        'account' => 'حسابي',
        'account_lead' => 'لقد سجّلتم الدخول.',
        'sign_out' => 'تسجيل الخروج',
        'field_name' => 'الاسم',
        'field_email' => 'البريد الإلكتروني',
        'field_password' => 'كلمة المرور',
        'no_account' => 'ليس لديكم حساب بعد؟',
        'have_account' => 'لديكم حساب بالفعل؟',
        'err_credentials' => 'البريد الإلكتروني أو كلمة المرور غير صحيحة.',
        'err_exists' => 'يوجد حساب مسجّل بهذا العنوان بالفعل.',
        'err_password' => 'يجب أن تتكوّن كلمة المرور من 8 أحرف على الأقل.',
        'err_required' => 'جميع الحقول إلزامية.',
        'err_generic' => 'حدث خطأ، يُرجى المحاولة مرة أخرى.',
        'forgot' => 'هل نسيت كلمة المرور؟',
        'forgot_lead' => 'أدخل بريدك الإلكتروني وسنرسل لك رابط إعادة التعيين.',
        'forgot_submit' => 'إرسال الرابط',
        'forgot_sent' => 'إذا كان هناك حساب بهذا العنوان، فقد أُرسلت رسالة للتو.',
        'reset' => 'كلمة مرور جديدة',
        'reset_lead' => 'اختر كلمة مرور من 8 أحرف على الأقل.',
        'reset_submit' => 'حفظ كلمة المرور',
        'reset_done' => 'تم تحديث كلمة المرور. يمكنك تسجيل الدخول.',
        'verify' => 'أكّد بريدك الإلكتروني',
        'verify_lead' => 'أرسلنا إليك رابط تأكيد. يُرجى التحقق من صندوق الوارد.',
        'verify_resend' => 'إعادة إرسال الرسالة',
        'verify_sent' => 'تم إرسال رابط تأكيد جديد.',
        'verify_ok' => 'تم تأكيد عنوان بريدك الإلكتروني.',
        'field_password_confirm' => 'تأكيد كلمة المرور',
        'err_unverified' => 'يُرجى تأكيد بريدك الإلكتروني قبل تسجيل الدخول.',
        'mail_subject' => 'رسالة جديدة من الموقع',
        'menu_main' => 'القائمة الرئيسية',
    ],
];
