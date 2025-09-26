use std::{sync::Arc, time::Duration};

use reqwest::Client;

use crate::utils::poller::Poller;

#[derive(Clone)]
pub struct PollerConfig {
    url: Arc<str>,
    client: Arc<Client>,
    poll_interval: Duration,
}

impl PollerConfig {
    pub fn at(url: impl AsRef<str>) -> PollerConfig {
        PollerConfig {
            url: Arc::from(url.as_ref()),
            client: Arc::new(Client::default()),
            poll_interval: Duration::from_secs(5),
        }
    }

    pub fn url(&self) -> &Arc<str> {
        &self.url
    }

    pub fn with_client(mut self, client: Client) -> Self {
        self.client = Arc::from(client);
        self
    }

    pub fn client(&self) -> &Client {
        &self.client
    }

    pub fn with_poll_interval(mut self, duration: Duration) -> Self {
        self.poll_interval = duration;
        self
    }

    pub fn poll_interval(&self) -> Duration {
        self.poll_interval
    }

    pub fn build(self) -> reqwest::Result<Poller> {
        Poller::new(self)
    }
}
