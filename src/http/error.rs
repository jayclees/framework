use hyper::StatusCode;
use serde::Serialize;
use std::fmt;
use hyper::http::status::InvalidStatusCode;

#[derive(Debug, Clone, Serialize)]
pub struct HttpError {
    code: u16,
    message: String,
}

impl HttpError {
    pub fn new(code: u16, message: String) -> HttpError {
        if StatusCode::from_u16(code).is_err() {
            panic!("Fatal error. Invalid http status code: {code}.")
        }

        HttpError { code, message }
    }

    pub fn code(&self) -> u16 {
        self.code
    }

    pub fn code_enum(&self) -> StatusCode {
        match StatusCode::from_u16(self.code) {
            Ok(status_code) => status_code,
            Err(_) => unreachable!(),
        }
    }

    pub fn message(&self) -> String {
        self.message.clone()
    }
}

impl fmt::Display for HttpError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Http error [{}]: {}", self.code, self.message)
    }
}

impl std::error::Error for HttpError {}
