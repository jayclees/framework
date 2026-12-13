use http_body_util::Full;
use hyper::body::Bytes;
use hyper::header::{HeaderValue, IntoHeaderName};
use hyper::{HeaderMap, Response as HyperResponse, StatusCode};
use serde_json::Value;

#[derive(Debug)]
pub struct Response {
    inner: Option<HyperResponse<Full<Bytes>>>,
}

impl Response {
    pub fn consume(&mut self) -> HyperResponse<Full<Bytes>> {
        self.inner.take().unwrap()
    }

    pub fn text(html: String) -> Response {
        let mut response = Response {
            inner: Some(hyper(html)),
        };
        response
            .inner
            .as_mut()
            .unwrap()
            .headers_mut()
            .insert("Content-Type", HeaderValue::from_static("text/plain"));
        response
    }

    pub fn html(html: String) -> Response {
        let mut response = Response {
            inner: Some(hyper(html)),
        };
        response
            .inner
            .as_mut()
            .unwrap()
            .headers_mut()
            .insert("Content-Type", HeaderValue::from_static("text/html"));
        response
    }

    pub fn json(json: Value) -> Response {
        let mut response = Response {
            inner: Some(hyper(json.to_string())),
        };
        response
            .inner
            .as_mut()
            .unwrap()
            .headers_mut()
            .insert("Content-Type", HeaderValue::from_static("application/json"));
        response
    }

    pub fn headers(&self) -> &HeaderMap<HeaderValue> {
        self.inner.as_ref().unwrap().headers()
    }

    pub fn headers_mut(&mut self) -> &HeaderMap<HeaderValue> {
        self.inner.as_mut().unwrap().headers_mut()
    }

    pub fn status(mut self, status: StatusCode) -> Response {
        *self.inner.as_mut().unwrap().status_mut() = status;
        self
    }

    pub fn header<K: IntoHeaderName, T>(mut self, key: K, value: &str) -> Response {
        self.inner.as_mut().unwrap().headers_mut().insert(
            key,
            match HeaderValue::from_str(value) {
                Ok(val) => val,
                Err(err) => panic!("{err}"),
            },
        );
        self
    }
}

pub fn hyper(html: String) -> HyperResponse<Full<Bytes>> {
    HyperResponse::new(Full::new(Bytes::from(html)))
}
