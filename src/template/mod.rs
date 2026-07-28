pub(crate) mod vite;

use crate::env::Env;
use crate::helper::is_production;
use minijinja::{context, path_loader, Environment, ErrorKind};
use serde::Serialize;
use std::collections::HashMap;
use std::fs::OpenOptions;
use std::io::Read;
use std::sync::Arc;
use tokio::sync::Mutex;
use vite::ViteManifestChunk;

pub struct Template {
    inner: Environment<'static>,
    env: Arc<Env>,
    vite_manifest: Mutex<Option<HashMap<String, ViteManifestChunk>>>,
}

impl Template {
    pub(crate) fn new(env: Arc<Env>) -> Template {
        let vite_manifest = Mutex::new(Self::load_vite_manifest());
        let mut inner = Environment::new();
        let template_path = env.root().join("resource/template");
        inner.set_loader(path_loader(&template_path));

        Template {
            inner,
            env,
            vite_manifest,
        }
    }

    pub fn render<S: Serialize>(
        &self,
        name: &str,
        context: Option<S>,
        env: &Env,
    ) -> Result<String, minijinja::Error>
    where
        minijinja::Value: From<S>,
    {
        let value = if context.is_some() {
            context! {
                env => env,
                vite_manifest => Self::load_vite_manifest(),
                ..context.unwrap()
            }
        } else {
            context! {
                env => env,
                vite_manifest => Self::load_vite_manifest(),
            }
        };

        self.inner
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
