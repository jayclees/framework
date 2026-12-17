use hyper::StatusCode;
use std::any::Any;
use std::fmt::Formatter;

pub enum ErrorKind {
    Http(StatusCode, Option<String>),
    Reqwest(reqwest::Error),
    View { template: String, error: String },
    Internal(Box<dyn Any + Send + Sync>)
}

impl ErrorKind {
    pub fn http(status: StatusCode, msg: Option<String>) -> Self {
        Self::Http(status, msg)
    }

    pub fn reqwest(error: reqwest::Error) -> Self {
        Self::Reqwest(error)
    }

    pub fn view(error: String, template: String) -> Self {
        Self::View { error, template }
    }

    pub fn panic(error: Box<dyn Any + Send + Sync>) -> Self {
        Self::Internal(error)
    }

    pub fn status(&self) -> Option<StatusCode> {
        match self {
            ErrorKind::Http(status, _) => Some(status.clone()),
            ErrorKind::Reqwest(err) => err.status(),
            ErrorKind::View { .. } => None,
            ErrorKind::Internal(_) => Some(StatusCode::INTERNAL_SERVER_ERROR),
        }
    }

    pub fn msg(&self) -> String {
        match self {
            ErrorKind::Http(status, msg) => msg.clone().unwrap_or(status.to_string()),
            ErrorKind::Reqwest(err) => err.to_string(),
            ErrorKind::View { template, error } => {
                format!(r#"View error. Template: "{template}". Message: {error}"#)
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
            ErrorKind::Http(status, msg) => {}
            ErrorKind::Reqwest(err) => {}
            ErrorKind::View { .. } => {}
            ErrorKind::Internal(err) => {}
        }
        write!(f, "{}", self.msg())
    }
}

impl std::error::Error for ErrorKind {}

impl From<Box<dyn Any + Send>> for ErrorKind {
    fn from(value: Box<dyn Any + Send>) -> Self {
        todo!()
    }
}

// impl Into<ErrorKind> for Box<dyn Any + Send> {
//     fn into(self) -> ErrorKind {
//         todo!()
//     }
// }

// #[derive(Debug, Clone, Serialize)]
// pub struct Error {
//     inner: Box<Kind>,
//     code: u16,
//     message: String,
// }
//
// impl Error {
//     pub fn new(code: u16, message: String, data: Option<Value>) -> Error {
//         if StatusCode::from_u16(code).is_err() {
//             panic!("Fatal error. Invalid http status code: {code}.")
//         }
//
//         Error { code, message }
//     }
//
//     pub fn code(&self) -> u16 {
//         self.code
//     }
//
//     pub fn code_enum(&self) -> StatusCode {
//         match StatusCode::from_u16(self.code) {
//             Ok(status_code) => status_code,
//             Err(_) => unreachable!(),
//         }
//     }
//
//     pub fn message(&self) -> String {
//         self.message.clone()
//     }
// }
//
// impl fmt::Display for Error {
//     fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
//         write!(f, "Http error [{}]: {}", self.code, self.message)
//     }
// }
//
// impl std::error::Error for Error {}
//
// #[derive(Debug, Clone, Serialize)]
// enum Kind {
//
// }
