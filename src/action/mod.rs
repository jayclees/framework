pub mod helper;

use crate::app::App;
use crate::http::error::ErrorKind;
use crate::http::request::HttpRequest;
use crate::http::response::Response;
use async_trait::async_trait;
use std::fmt::Debug;

#[async_trait]
pub trait Action: Send + Sync + Debug {
    async fn handle(&self, app: &App, request: HttpRequest) -> Result<Response, ErrorKind>;
    async fn log(&self) -> () {
        // Do nothing by default
    }
}
