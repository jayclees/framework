use crate::env::Env;
use crate::http::error::ErrorKind;
use crate::http::request::HttpRequest;
use crate::http::response::Response;
use crate::routing::router::Router;
use crate::support::logger::Logger;
use http_body_util::Full;
use hyper::body::{Bytes, Incoming};
use hyper::{Request, Response as HyperResponse, StatusCode};
use reqwest::Client;
use sea_orm::DatabaseConnection;
use serde_json::{Value, json};
use std::any::Any;
use std::env;
use std::net::ToSocketAddrs;
use std::sync::Arc;
use tokio::net::TcpListener;

pub(crate) type AppState = Box<dyn Any + Send + Sync>;

pub struct App {
    env: Arc<Env>,
    router: Arc<Router>,
    listener: TcpListener,
    // template: Option<Template>,
    db: Option<DatabaseConnection>,
    logger: Logger,
    state: Option<AppState>,
}

impl App {
    pub fn init(
        env: Arc<Env>,
        router: Arc<Router>,
        listener: TcpListener,
        // template: Option<Template>,
        db: Option<DatabaseConnection>,
        logger: Logger,
        state: Option<AppState>,
    ) -> App {
        App {
            env,
            router,
            listener,
            // template,
            db,
            logger,
            state,
        }
    }

    pub fn listener(&self) -> &TcpListener {
        &self.listener
    }

    pub fn state<A: Any>(&self) -> &A {
        &self
            .state
            .as_ref()
            .expect("App state not set.")
            .downcast_ref::<A>()
            .unwrap()
    }

    pub async fn template(&self, view: &str, data: Option<Value>) -> Result<String, ErrorKind> {
        let result = Client::builder()
            .build()
            .unwrap()
            .post(format!(
                "http://{}",
                env::var("VIEW_URL")
                    .expect("VIEW_URL env not found.")
                    .to_socket_addrs()
                    .unwrap()
                    .next()
                    .unwrap()
            ))
            .header("Accept", "text/html")
            .json(&json!({
                "view": view,
                "data": data.unwrap_or_else(|| json!({})),
            }))
            .send()
            .await;
        dbg!(view, &result);

        match result {
            Ok(response) => {
                if response.status().as_u16() >= 400 {
                    return Err(ErrorKind::view(
                        view.to_owned(),
                        response.text().await.unwrap(),
                    ));
                }

                Ok(response.text().await.unwrap())
            }
            Err(error) => Err(ErrorKind::view(view.to_owned(), error.to_string())),
        }
    }

    pub fn db(&self) -> Option<&DatabaseConnection> {
        self.db.as_ref()
    }

    pub async fn dispatch(&self, request: Request<Incoming>) -> Result<Response, ErrorKind> {
        let route = &self.router.resolve(&request)?;
        match route {
            Some((route, reconciled)) => {
                // todo this is the spot to implement the bus pattern
                let result = route
                    .action()
                    .handle(self, HttpRequest::new(request, reconciled.take()))
                    .await?;
                route.action().log().await;
                Ok(result)
            }
            None => Err(ErrorKind::http(
                StatusCode::NOT_FOUND,
                Some("Route not found".to_owned()),
            )),
        }
    }

    pub(crate) async fn render_error(
        &self,
        error: ErrorKind,
        json: bool,
    ) -> HyperResponse<Full<Bytes>> {
        let status = error.status().unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
        if json {
            return Response::json(json!({
                "code": status.as_u16(),
                "message": error.msg()}
            ))
            .consume();
        }

        let result = self
            .template(
                "errors/default.view",
                Some(json!({
                    "code": status.as_u16(),
                    "message": error.msg(),
                })),
            )
            .await;

        match result {
            Ok(html) => Response::html(html).status(status).consume(),
            Err(err) => {
                // todo send errors only if app is in local mode
                Response::text(format!(
                    "Error sending request to view server.\nStatus: {}\nMessage: {err}",
                    status
                ))
                .status(StatusCode::INTERNAL_SERVER_ERROR)
                .consume()
            }
        }
    }
}
