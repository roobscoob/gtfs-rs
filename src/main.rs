use crate::utils::poller::{Poller, config::PollerConfig};

pub mod global;
pub mod realtime;
pub mod time;
pub mod utils;

fn main() {
    Poller::new(PollerConfig::at("https://google.com/"));
}
