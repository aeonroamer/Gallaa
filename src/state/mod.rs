#![cfg(feature = "ssr")]

use std::{env, process};

use axum::extract::FromRef;
use leptos::config::LeptosOptions;
use surrealdb::{
    engine::any::{connect, Any},
    Surreal,
};
use tracing_subscriber::{fmt, EnvFilter};

#[derive(Debug, Clone, FromRef)]
pub struct AppState {
    pub leptos_option: LeptosOptions,
    pub surreal: Surreal<Any>,
}

impl AppState {
    pub async fn init(ops: LeptosOptions) -> AppState {
        let url = Self::load_env("SURREAL_URL");
        let surreal = connect(url)
            .await
            .map_err(|err| {
                tracing::error!("{err}");
                process::exit(1)
            })
            .unwrap();

        Self {
            leptos_option: ops,
            surreal,
        }
    }

    pub fn load_env(key: &'static str) -> String {
        env::var(key)
            .map_err(|e| {
                tracing::error!("`{key}` Not Found: {e}");
                process::exit(1);
            })
            .unwrap()
    }

    /// Call this once at the start of `main()` to automatically start tracing.
    pub fn init_tracing() {
        let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));

        // try_init() safely ignores the call if tracing was already initialized
        let _ = fmt().with_env_filter(filter).with_target(true).try_init();
    }
}
