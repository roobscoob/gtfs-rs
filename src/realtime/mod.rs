pub mod entity;
pub mod entity_cache;
pub mod selector;

use crate::{realtime::entity_cache::RealtimeEntityCache, utils::poller::Poller};

mod build {
    include!(concat!(env!("OUT_DIR"), "/transit_realtime.rs"));
}

pub struct RealtimeFeed {
    poller: Poller,
    entities: RealtimeEntityCache,
}
