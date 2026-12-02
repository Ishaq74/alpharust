@@meta when=auth@@
<?php

namespace App\Http\Controllers;

use App\Models\User;
use App\Support\SiteData;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Illuminate\View\View;

/** Pages de compte du site ; les formulaires sont traités par Fortify (config/fortify.php). */
class AccountController extends Controller
{
    public function signIn(Request $request): View|RedirectResponse
    {
        if ($request->user()) {
            return redirect(SiteData::href(config('site.auth.routes.account')));
        }
        // Erreur de Fortify (champ manquant, identifiants refusés) -> libellé du site, comme Astro et Wagtail.
        $bag = $request->session()->get('errors')?->getBag('default');
        $error = null;
        if ($bag && $bag->any()) {
            $email = trim((string) $request->old('email'));
            $error = trans(match (true) {
                $email === '' || $bag->has('password') => 'site.ui.err_required',
                ! filter_var($email, FILTER_VALIDATE_EMAIL) => 'site.ui.invalid_email',
                default => 'site.ui.err_credentials',
            });
        }

        $notice = null;
        if ($request->session()->get('status')) {
            $notice = trans('site.ui.forgot_sent');
        }
        if ($request->query('reset') === '1') {
            $notice = trans('site.ui.reset_done');
        }

        return view('site.auth', ['page' => SiteData::authPage('sign_in', $error, $request->old(), $notice)]);
    }

    public function signUp(Request $request): View|RedirectResponse
    {
        if ($request->user()) {
            return redirect(SiteData::href(config('site.auth.routes.account')));
        }
        $bag = $request->session()->get('errors')?->getBag('default');

        $key = $bag?->first();

        return view('site.auth', ['page' => SiteData::authPage('sign_up', $key ? trans($key) : null, $request->old())]);
    }

    public function show(Request $request): View|RedirectResponse
    {
        $user = $request->user();
        if (! $user instanceof User) {
            return redirect(SiteData::href(config('site.auth.routes.sign_in')));
        }

@@if smtp@@
        if (method_exists($user, 'hasVerifiedEmail') && ! $user->hasVerifiedEmail()) {
            return redirect(SiteData::href(config('site.auth.routes.verify')));
        }
@@end@@

        return view('site.account', ['page' => SiteData::accountPage($user)]);
    }

    public function forgot(Request $request): View|RedirectResponse
    {
        if ($request->user()) {
            return redirect(SiteData::href(config('site.auth.routes.account')));
        }
        $notice = $request->session()->get('status') ? trans('site.ui.forgot_sent') : null;

        return view('site.auth', ['page' => SiteData::authPage('forgot', null, $request->old(), $notice)]);
    }

    public function reset(Request $request, ?string $token = null): View|RedirectResponse
    {
        if ($request->user()) {
            return redirect(SiteData::href(config('site.auth.routes.account')));
        }
        $values = $request->old() + ['token' => $token ?? $request->query('token', '')];
        $bag = $request->session()->get('errors')?->getBag('default');
        $error = $bag && $bag->any() ? trans('site.ui.err_generic') : null;

        return view('site.auth', ['page' => SiteData::authPage('reset', $error, $values)]);
    }

    public function verify(Request $request): View|RedirectResponse
    {
        $notice = null;
        if ($request->session()->get('status') || $request->query('sent') === '1') {
            $notice = trans('site.ui.verify_sent');
        }
        if ($request->query('ok') === '1' || ($request->user() && method_exists($request->user(), 'hasVerifiedEmail') && $request->user()->hasVerifiedEmail())) {
            $notice = trans('site.ui.verify_ok');
        }

        return view('site.auth', ['page' => SiteData::authPage('verify', null, $request->old(), $notice)]);
    }
}
