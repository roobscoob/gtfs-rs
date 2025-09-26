pub struct RealtimeEntityCache {}

impl RealtimeEntityCache {
    pub fn empty() -> Self {
        Self {}
    }

    pub fn build(events: impl Iterator<Item = super::build::FeedEntity>) -> Self {}
}
