use reqwest::header::{HeaderName, HeaderValue};

pub trait ReqOptionExt {
    fn header_opt<K, V>(self, key: K, val: Option<V>) -> Self
    where
        K: Into<HeaderName>,
        V: Into<HeaderValue>;
}

impl ReqOptionExt for reqwest::RequestBuilder {
    fn header_opt<K, V>(self, key: K, val: Option<V>) -> Self
    where
        K: Into<HeaderName>,
        V: Into<HeaderValue>,
    {
        if let Some(v) = val {
            self.header(key, v)
        } else {
            self
        }
    }
}

pub trait OptUpdateExt {
    fn update(&mut self, other: Self);
}

impl<T> OptUpdateExt for Option<T> {
    fn update(&mut self, other: Option<T>) {
        if other.is_some() {
            *self = other;
        }
    }
}
