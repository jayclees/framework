use super::app::{App, AppState};
use crate::cli::Parsed;
use crate::database::db;
use crate::env::Env;
use crate::routing::router::Router;
use crate::support::logger::Logger;
use crate::template::Template;
use std::any::Any;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::net::{TcpListener, ToSocketAddrs};

pub struct Builder<A: 'static + ToSocketAddrs> {
    env: Arc<Env>,
    router: Option<Router>,
    listen_addr: Option<A>,
    template: Option<bool>,
    db: Option<bool>,
    state: Option<AppState>,
}

impl<A: 'static + ToSocketAddrs> Builder<A> {
    pub fn new(root: PathBuf, cli_args: Parsed) -> Builder<A> {
        Builder {
            env: Arc::new(Env::init(root, cli_args)),
            router: None,
            listen_addr: None,
            template: None,
            db: Some(false),
            state: None,
        }
    }

    /// Set router
    pub fn router(&mut self, router: Router) -> &mut Builder<A> {
        self.router = Some(router);
        self
    }

    /// Set address to bind to
    pub fn listen(&mut self, addr: A) -> &mut Builder<A> {
        self.listen_addr = Some(addr);
        self
    }

    /// Enable templates
    pub fn template(&mut self) -> &mut Builder<A> {
        self.template = Some(true);
        self
    }

    /// Enable database
    pub fn db(&mut self) -> &mut Builder<A> {
        self.db = Some(true);
        self
    }

    /// Set app state
    pub fn state<S: Any + Send + Sync>(&mut self, state: Box<S>) -> &mut Builder<A> {
        self.state = Some(state);
        self
    }

    pub async fn build(&mut self) -> App {
        let env = self.env.clone();
        let root = env.root();
        let db = if let Some(enabled) = self.db
            && enabled
        {
            Some(db(env.clone()).await.unwrap())
        } else {
            None
        };
        let reloader = if let Some(enabled) = self.template
            && enabled
        {
            Some(Template::new(env.clone()))
        } else {
            None
        };

        App::init(
            env,
            Arc::new(self.router.take().unwrap()),
            TcpListener::bind(self.listen_addr.take().unwrap())
                .await
                .unwrap(),
            reloader,
            db,
            Logger::new(root),
            self.state.take(),
            // todo allow user defined args for `cargo run -- --custom=args`
        )
    }
}
