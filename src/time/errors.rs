use thiserror::Error;

#[derive(Debug, Error)]
pub enum FromHmsError {
    // from all the research I did it seems leap-seconds are not even *thought about*
    // let alone spec-ed. There is this: https://developers.google.com/travel/transport/reference/partner-server/segment-key
    // which says they're not defined but /shrug.
    #[error("Leap-Seconds are not supported. Open an issue if you need this.")]
    LeapSecondsUnsupported,

    #[error("Seconds field was out of bound (expected 0..=60, found {0})")]
    SecondsOutOfBounds(u32),

    #[error("Minutes field was out of bound (expected 0..=59, found {0})")]
    MinutesOutOfBounds(u32),
}
