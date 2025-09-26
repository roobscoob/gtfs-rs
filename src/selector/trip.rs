use crate::global::identifiers::{RouteId, TripId};

#[cfg(feature = "realtime_experimental")]
use crate::global::direction::Direction;

pub enum TripSelector {
    ByTripId(TripId),
    ByTripIdTime(TripId, ServiceTime),
    ByTripIdDateTime(TripId, chrono::NaiveDateTime),
    ByComposite {
        route: RouteId,
        start: chrono::NaiveDateTime,

        #[cfg(feature = "realtime_experimental")]
        direction: Option<Direction>,
    },
}
