use self::{alert::Alert, trip_update::TripUpdate, vehicle_position::VehiclePosition};

#[cfg(feature = "realtime_experimental")]
use self::{shape::Shape, stop::Stop, trip_modifications::TripModifications};

pub mod alert;
pub mod shape;
pub mod stop;
pub mod trip_modifications;
pub mod trip_update;
pub mod vehicle_position;

pub enum RealtimeEntity {
    TripUpdate(TripUpdate),
    VehiclePosition(VehiclePosition),
    Alert(Alert),

    #[cfg(feature = "realtime_experimental")]
    Shape(Shape),

    #[cfg(feature = "realtime_experimental")]
    Stop(Stop),

    #[cfg(feature = "realtime_experimental")]
    TripModifications(TripModifications),
}
