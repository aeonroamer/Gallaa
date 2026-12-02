//! Galla: login page.

use leptos::prelude::*;

#[server]
pub async fn login(email: String, password: String) -> Result<(), ServerFnError> {
    let email = email.trim().to_lowercase();
    if email.is_empty() || password.is_empty() {
        return Err(ServerFnError::new("Enter your email and password."));
    }

    // TODO:
    // 1. SELECT id, password_hash FROM user WHERE email = $email
    // 2. crypto::argon2::compare(password_hash, $password)
    //    -> if no user or no match: return the same error for both:
    //       Err(ServerFnError::new("Email or password is wrong."))
    // 3. Make a random 32-byte token (base64url)
    // 4. Transaction: DELETE session WHERE user = $user; CREATE session ...
    // 5. Set cookie: HttpOnly; Secure; SameSite=Strict; Path=/
    // 6. Write an audit row: action 'login'

    leptos_axum::redirect("/today");
    Ok(())
}

#[component]
pub fn LoginPage() -> impl IntoView {
    let login = ServerAction::<Login>::new();
    let is_pending = login.pending();

    let error = move || {
        login.value().get().and_then(|r| r.err()).map(|e| {
            let msg = match e {
                ServerFnError::ServerError(m) => m,
                other => other.to_string(),
            };
            view! { <p class="login__error" role="alert">{msg}</p> }
        })
    };

    view! {
        <main class="login">
            <a class="login__brand" href="/">"Galla"</a>

            <div class="login__well">
                <h1 class="login__title">"Log in"</h1>

                <ActionForm action=login>
                    <div class="login__form">
                        <label class="field">
                            <span class="field__label">"Email"</span>
                            <input
                                class="field__input"
                                name="email"
                                type="email"
                                autocomplete="email"
                                required=true
                                autofocus=true
                            />
                        </label>

                        <label class="field">
                            <span class="field__label">"Password"</span>
                            <input
                                class="field__input"
                                name="password"
                                type="password"
                                autocomplete="current-password"
                                required=true
                            />
                        </label>

                        {error}

                        <button
                            type="submit"
                            class="login__submit"
                            aria-busy=move || login.pending().get().to_string()
                        >
                            "Log in"
                        </button>
                    </div>
                </ActionForm>
            </div>

            <p class="login__note">
                "Logging in here logs out any other device that's using Galla."
            </p>
        </main>
    }
}
