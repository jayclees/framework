use hyper::StatusCode;
use serde::{Deserialize, Serialize};
use std::any::Any;
use std::fmt::Formatter;

pub enum ErrorKind {
    Http(StatusCode, Option<String>),
    Reqwest(reqwest::Error),
    ViewServer {
        template: String,
        error: ViewErrorMessage,
    },
    Internal(Box<dyn Any + Send + Sync>),
}

impl ErrorKind {
    pub fn http(status: StatusCode, msg: Option<String>) -> Self {
        Self::Http(status, msg)
    }

    pub fn view(template: String, error: ViewErrorMessage) -> Self {
        Self::ViewServer { template, error }
    }

    pub fn panic(error: Box<dyn Any + Send + Sync>) -> Self {
        Self::Internal(error)
    }

    pub fn status(&self) -> Option<StatusCode> {
        match self {
            ErrorKind::Http(status, _) => Some(status.clone()),
            ErrorKind::Reqwest(err) => err.status(),
            ErrorKind::ViewServer { .. } => None,
            ErrorKind::Internal(_) => Some(StatusCode::INTERNAL_SERVER_ERROR),
        }
    }

    pub fn msg(&self) -> String {
        match self {
            ErrorKind::Http(status, msg) => msg.clone().unwrap_or(status.to_string()),
            ErrorKind::Reqwest(err) => err.to_string(),
            ErrorKind::ViewServer { template, error } => {
                format!(
                    r#"ErrorKind::ViewServer: Template: "{template}". Message: {}"#,
                    serde_json::to_string_pretty(error)
                        .unwrap_or("<failed deserializing message>".to_owned())
                )
            }
            ErrorKind::Internal(err) => {
                if let Some(string) = err.as_ref().downcast_ref::<String>() {
                    string.clone()
                } else if let Some(str) = err.as_ref().downcast_ref::<&str>() {
                    str.to_string()
                } else {
                    "Unknown error.".to_owned()
                }
            }
        }
    }
}

impl std::fmt::Display for ErrorKind {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.msg())
    }
}

impl std::fmt::Debug for ErrorKind {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            ErrorKind::Http(_, _) => write!(f, "ErrorKind::Http: {}", self.msg()),
            ErrorKind::Reqwest(err) => {
                write!(f, "ErrorKind::Reqwest: ")?;
                std::fmt::Debug::fmt(&err, f)
            }
            ErrorKind::ViewServer { .. } => write!(f, "ErrorKind::ViewServer: {}", self.msg()),
            ErrorKind::Internal(err) => std::fmt::Debug::fmt(&err, f),
        }
    }
}

impl std::error::Error for ErrorKind {}

impl From<Box<dyn Any + Send + Sync>> for ErrorKind {
    fn from(error: Box<dyn Any + Send + Sync>) -> Self {
        ErrorKind::Internal(error)
    }
}

impl From<reqwest::Error> for ErrorKind {
    fn from(error: reqwest::Error) -> Self {
        ErrorKind::Reqwest(error)
    }
}

impl From<std::io::Error> for ErrorKind {
    fn from(error: std::io::Error) -> Self {
        ErrorKind::Internal(Box::new(error))
    }
}

impl From<hyper::header::ToStrError> for ErrorKind {
    fn from(error: hyper::header::ToStrError) -> Self {
        ErrorKind::Internal(Box::new(error))
    }
}

#[derive(Serialize, Deserialize)]
pub struct ViewErrorMessage {
    status: u16,
    message: String,
}
