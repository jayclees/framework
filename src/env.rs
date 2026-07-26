use serde::Serialize;
use std::env;
use std::fmt::{format, Debug};
use crate::cli::Parsed;

#[derive(Debug, Serialize)]
pub struct Env {
    env: AppEnv,
    debug: bool,
    vite_url: Option<String>
}

impl Env {
    pub(crate) fn init(cli_args: Parsed) -> Env {
        dotenvy::dotenv().expect("Failed to load .env");

        Env {
            env: env::var("APP_ENV").expect("APP_ENV not set").into(),
            debug: Self::parse_bool("APP_DEBUG"),
            vite_url: env::var("VITE_URL").map_or(Some(cli_args.vite_url()), |url| Some(url)),
        }
    }

    pub fn env(&self) -> &AppEnv {
        &self.env
    }

    pub fn debug(&self) -> bool {
        self.debug
    }

    pub fn vite_url(&self) -> Option<String> {
        self.vite_url.clone()
    }

    fn parse_bool(handle: &str) -> bool {
        let var = env::var(handle)
            .expect(format!("{handle} not set in .env file").as_str())
            .to_ascii_lowercase();
        match var.as_str() {
            "true" => true,
            "false" => false,
            _ => panic!("Invalid boolean value for {handle}"),
        }
    }
}

#[derive(Debug, Serialize, PartialEq)]
pub enum AppEnv {
    Local,
    Production,
    Other(String),
}

impl From<String> for AppEnv {
    fn from(value: String) -> Self {
        match value.to_ascii_lowercase().as_str() {
            "local" => AppEnv::Local,
            "production" => AppEnv::Production,
            _ => AppEnv::Other(value),
        }
    }
}
