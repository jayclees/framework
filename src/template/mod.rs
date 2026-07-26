pub(crate) mod vite;

use crate::env::Env;
use minijinja::{context, path_loader, Environment, ErrorKind};
use minijinja_autoreload::AutoReloader;
use std::collections::HashMap;
use std::env;
use std::fs::OpenOptions;
use std::io::Read;
use std::path::PathBuf;
use serde::Serialize;
use tokio::sync::Mutex;
use vite::ViteManifestChunk;
use crate::app::App;
use crate::helper::is_production;

pub struct Reloader {
    pub(crate) inner: AutoReloader,
    vite_manifest: Mutex<Option<HashMap<String, ViteManifestChunk>>>,
}

impl Reloader {
    pub(crate) fn new(root: PathBuf) -> Reloader {
        Reloader {
            // The closure is invoked every time the environment is outdated to recreate it.
            inner: AutoReloader::new(move |notifier| {
                // If DISABLE_AUTORELOAD is set, then the path tracking is disabled.
                let disable_autoreload = env::var("DISABLE_AUTORELOAD").as_deref() == Ok("1");
                // If FAST_AUTORELOAD is set, then fast reloading is enabled.
                let fast_autoreload = env::var("FAST_AUTORELOAD").as_deref() == Ok("1");
                let template_path = root.join("resource/template");
                let mut env = Environment::new();
                env.set_loader(path_loader(&template_path));

                if fast_autoreload {
                    notifier.set_fast_reload(true);
                }

                // if watch_path is never called, no fs watcher is created
                if !disable_autoreload {
                    notifier.watch_path(&template_path, true);
                }

                Ok(env)
            }),
            vite_manifest: Mutex::new(Self::load_vite_manifest()),
        }
    }

    pub fn render<S: Serialize>(&self, name: &str, context: S, env: &Env) -> Result<String, minijinja::Error>
    where
        minijinja::Value: From<S> {
        let value = context! {
            env => env,
            vite_manifest => Self::load_vite_manifest(),
            ..context
        };
        self.inner
            .acquire_env()
            .expect("Failed to resolve minijinja environment")
            .get_template(name)?
            .render(value)
    }

    fn load_vite_manifest() -> Option<HashMap<String, ViteManifestChunk>> {
        let exists = std::fs::exists("public/dist/.vite/manifest.json");
        if !(exists.is_ok() && exists.unwrap()) {
            if is_production() {
                panic!("Failed to load vite manifest.")
            }

            return None;
        }
        let mut file = OpenOptions::new()
            .read(true)
            .open("public/dist/.vite/manifest.json")
            .unwrap();
        let mut string = String::new();
        file.read_to_string(&mut string).unwrap();
        Some(serde_json::from_str(string.as_ref()).unwrap())
    }
}

fn vite(
    path: String,
    vite_url: Option<String>,
    vite_manifest: Option<HashMap<String, ViteManifestChunk>>,
) -> Result<String, minijinja::Error> {
    // todo:
    // Cache vite manifest. Probably in AppState with last loaded at. Then
    // check if the file was modified after, and reload if so. Maybe
    // refactor into ViteManifestChunk method or vite.rs helper fn.

    // if local, return http://vite_url:vite_port/path
    if vite_manifest.is_none() {
        return Ok("".to_owned());
    }

    let map = vite_manifest.unwrap();
    let manifest_chunk = map.get(path.as_str());

    match manifest_chunk {
        Some(chunk) => {
            if let Some(vite_url) = vite_url {
                let url = format!("//{}/public/dist/{}", vite_url, chunk.file);
                Ok(url)
            } else {
                Ok(format!("/public/dist/{}", chunk.file))
            }
        }
        None => Err(minijinja::Error::new(
            ErrorKind::InvalidOperation,
            "Vite: Failed to load asset.",
        )),
    }
}
