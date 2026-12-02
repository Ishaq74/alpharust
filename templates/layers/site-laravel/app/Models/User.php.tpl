@@meta when=auth@@
<?php

namespace App\Models;

@@if smtp@@
use Illuminate\Contracts\Auth\MustVerifyEmail;
@@end@@
use Illuminate\Database\Eloquent\Factories\HasFactory;
use Illuminate\Foundation\Auth\User as Authenticatable;
use Illuminate\Notifications\Notifiable;

/** Compte du site (modèle officiel Laravel, avec vérification d'e-mail si un transport SMTP est configuré). */
class User extends Authenticatable@@if smtp@@ implements MustVerifyEmail@@end@@
{
    /** @use HasFactory<\Database\Factories\UserFactory> */
    use HasFactory, Notifiable;

    protected $fillable = [
        'name',
        'email',
        'password',
    ];

    protected $hidden = [
        'password',
        'remember_token',
    ];

    protected function casts(): array
    {
        return [
            'email_verified_at' => 'datetime',
            'password' => 'hashed',
        ];
    }
}
