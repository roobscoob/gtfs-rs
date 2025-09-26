pub mod config;

use std::sync::Arc;

use reqwest::{
    StatusCode,
    header::{ETAG, HeaderValue, IF_MODIFIED_SINCE, IF_NONE_MATCH, LAST_MODIFIED},
};

use crate::utils::{
    ext::{OptUpdateExt, ReqOptionExt},
    poller::config::PollerConfig,
};

pub struct Poller {
    config: PollerConfig,
    url: Arc<str>,
    etag: Option<HeaderValue>,
    lm: Option<HeaderValue>,
}

impl Poller {
    pub fn new(config: PollerConfig) -> reqwest::Result<Self> {
        Ok(Self {
            url: config.url().clone(),
            etag: None,
            lm: None,
            config,
        })
    }

    pub async fn fetch(&mut self) -> reqwest::Result<Option<reqwest::Response>> {
        let resp = self
            .config
            .client()
            .get(&*self.url)
            .header_opt(IF_NONE_MATCH, self.etag.as_ref())
            .header_opt(IF_MODIFIED_SINCE, self.lm.as_ref())
            .send()
            .await?;

        if resp.status() == StatusCode::NOT_MODIFIED {
            return Ok(None);
        }

        self.etag.update(resp.headers().get(ETAG).cloned());
        self.lm.update(resp.headers().get(LAST_MODIFIED).cloned());

        Ok(Some(resp))
    }
}
