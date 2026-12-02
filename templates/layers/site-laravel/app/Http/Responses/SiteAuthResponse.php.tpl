@@meta when=auth@@
<?php

namespace App\Http\Responses;

use App\Support\SiteData;
use Illuminate\Http\RedirectResponse;
use Laravel\Fortify\Contracts\LoginResponse;
use Laravel\Fortify\Contracts\LogoutResponse;
use Laravel\Fortify\Contracts\RegisterResponse;

/** Réponses de Fortify : « Mon compte » après connexion ou inscription, l'accueil après déconnexion, dans la langue du formulaire. */
class SiteAuthResponse implements LoginResponse, LogoutResponse, RegisterResponse
{
    public function toResponse($request): RedirectResponse
    {
        $locale = (string) $request->input('locale');
        $locale = array_key_exists($locale, config('site.locales')) ? $locale : config('site.locale');
        $to = '/';
        if (! $request->routeIs('logout')) {
@@if smtp@@
            $user = $request->user();
            $to = ($user && method_exists($user, 'hasVerifiedEmail') && ! $user->hasVerifiedEmail())
                ? config('site.auth.routes.verify')
                : config('site.auth.routes.account');
@@else@@
            $to = config('site.auth.routes.account');
@@end@@
        }

        return redirect(SiteData::href($to, $locale));
    }
}
