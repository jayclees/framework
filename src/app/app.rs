use crate::action::Response;
use crate::env::Env;
use crate::helper::is_local;
use crate::http::error::HttpError;
use crate::http::request::HttpRequest;
use crate::routing::router::Router;
use crate::support::logger::Logger;
use http_body_util::Full;
use hyper::body::{Bytes, Incoming};
use hyper::{Request, Response as HyperResponse, StatusCode};
use reqwest::{Client, Error as ReqwestError};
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

    pub async fn template(&self, view: &str, data: Option<Value>) -> Result<String, ReqwestError> {
        let result = Client::builder()
            .build()?
            .post(format!(
                "http://{}",
                env::var("VIEW_URL")
                    .expect("VIEW_URL env not found.")
                    .to_socket_addrs()
                    .unwrap()
                    .next()
                    .unwrap()
                    .to_string()
            ))
            .header("Accept", "text/html")
            .json(&{
                let data = data.unwrap_or_else(|| json!({}));
                json!({
                    "view": view,
                    "data": data,
                })
            })
            .send()
            .await;
        match result {
            Ok(response) => Ok(response.text().await?),
            Err(error) => Err(error),
        }
    }

    pub fn db(&self) -> Option<&DatabaseConnection> {
        self.db.as_ref()
    }

    pub async fn dispatch(
        &self,
        request: Request<Incoming>,
    ) -> Option<Result<Response, HttpError>> {
        let result = &self.router.resolve(&request);
        match result {
            Ok(route) => match route {
                Some((route, reconciled)) => {
                    // todo this is the spot to implement the bus pattern
                    match route
                        .action()
                        .handle(&self, HttpRequest::new(request, reconciled.take()))
                        .await
                    {
                        Ok(result) => {
                            route.action().log().await;
                            Some(Ok(result))
                        }
                        Err(e) => Some(Err(e)),
                    }
                }
                None => Some(Err(HttpError::new(404, "Page not found".to_string()))),
            },
            Err(error) => {
                // todo figure out why the error param is passed by reference
                Some(Err(error.clone()))
            }
        }
    }

    pub(crate) async fn error(&self, error: &HttpError, json: bool) -> HyperResponse<Full<Bytes>> {
        let msg = if is_local() {
            error.message()
        } else {
            self.error_message(error.code())
        };
        if json {
            Response::json(json!({"code": error.code(), "message": msg})).consume()
        } else {
            let result = self
                .template(
                    "errors/default.view",
                    Some(json!({
                        "code": error.code(),
                        "message": msg,
                    })),
                )
                .await;
            match result {
                Ok(html) => Response::html(html).status(error.code_enum()).consume(),
                Err(err) => {
                    // todo send errors only if app is in local mode
                    Response::text(format!(
                        "Error sending request to view server.\nStatus: {}\nMessage: {err}",
                        match err.status() {
                            Some(status) => status.to_string(),
                            None => "(unknown)".to_owned(),
                        }
                    ))
                    .status(StatusCode::INTERNAL_SERVER_ERROR)
                    .consume()
                }
            }
        }
    }

    fn error_message(&self, code: u16) -> String {
        let string = format!("Unknown error ({}).", code);
        match code {
            400 => "Bad request",
            401 => "Forbidden",
            402 => "Payment required",
            403 => "Unauthorized",
            404 => "Not found",
            405 => "Method not allowed",
            409 => "Conflict",
            410 => "Gone",
            411 => "Length required",
            412 => "Precondition failed",
            413 => "Content too large",
            414 => "URI too long",
            415 => "Unsupported media type",
            416 => "Range not satisfiable",
            417 => "Expectation failed",
            418 => "I'm a teapot",
            421 => "Misdirected request",
            422 => "Unprocessable content",
            423 => "Locked",
            424 => "Failed dependency",
            425 => "Too early",
            426 => "Upgrade required",
            428 => "Precondition required",
            429 => "Too many requests",
            431 => "Request header fields too large",
            451 => "Unavailable for legal reasons",
            400..=499 => "Client error",
            500 => "Server error",
            501 => "Not implemented",
            502 => "Bad gateway",
            503 => "Service unavailable",
            504 => "Gateway timeout",
            505 => "HTTP version not supported",
            506 => "Variant also negotiates",
            507 => "Insufficient storage",
            508 => "Loop detected",
            510 => "Not extended",
            511 => "Network authentication required",
            500..=599 => "Something went wrong",
            _ => string.as_str(),
        }
        .to_owned()
    }
}
