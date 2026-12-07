use http_body_util::Full;
use hyper::body::Bytes;
use hyper::header::HeaderValue;
use serde_json::Value;
use hyper::Response as HyperResponse;

pub struct Response {
    inner: Option<HyperResponse<Full<Bytes>>>,
}

impl Response {
    pub fn consume(&mut self) -> HyperResponse<Full<Bytes>> {
        self.inner.take().unwrap()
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
}

fn hyper(html: String) -> HyperResponse<Full<Bytes>> {
    HyperResponse::new(Full::new(Bytes::from(html)))
}
