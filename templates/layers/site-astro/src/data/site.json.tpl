@@meta mode=replace when=vitrine@@
{
  "default": "fr",
  "auth": {
    "routes": {
      "sign_in": "/auth/sign-in",
      "sign_up": "/auth/sign-up",
      "account": "/auth/dashboard",
      "forgot": "/auth/forgot",
      "reset": "/auth/reset",
      "verify": "/auth/verify"
    },
    "fields": {
      "sign_in": [
        {
          "name": "email",
          "type": "email",
          "autocomplete": "email"
        },
        {
          "name": "password",
          "type": "password",
          "autocomplete": "current-password"
        }
      ],
      "sign_up": [
        {
          "name": "name",
          "type": "text",
          "autocomplete": "name"
        },
        {
          "name": "email",
          "type": "email",
          "autocomplete": "email"
        },
        {
          "name": "password",
          "type": "password",
          "autocomplete": "new-password"
        }
      ],
      "forgot": [
        {
          "name": "email",
          "type": "email",
          "autocomplete": "email"
        }
      ],
      "reset": [
        {
          "name": "password",
          "type": "password",
          "autocomplete": "new-password"
        },
        {
          "name": "password_confirm",
          "type": "password",
          "autocomplete": "new-password"
        }
      ],
      "verify": [
        {
          "name": "email",
          "type": "email",
          "autocomplete": "email"
        }
      ]
    },
    "passwordMin": 8
  }
}
