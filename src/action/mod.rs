pub mod helper;
pub mod response;

pub use crate::action::response::Response;
use crate::app::App;
use crate::http::error::HttpError;
use crate::http::request::HttpRequest;
use async_trait::async_trait;
use std::fmt::Debug;

#[async_trait]
pub trait Action: Send + Sync + Debug {
    async fn handle(&self, app: &App, request: HttpRequest) -> Result<Response, HttpError>;
    async fn log(&self) -> () {
        // Do nothing by default
    }
}
