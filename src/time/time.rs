use chrono::{Duration, NaiveDate, NaiveDateTime, NaiveTime};

use crate::time::errors::FromHmsError;

pub struct ServiceTime {
    // cannot be larger than 933_555
    since_service_midnight: Duration,
}

impl ServiceTime {
    const SECS_PER_DAY: i64 = 60 * 60 * 24;

    pub fn from_hms(hours: u8, minutes: u8, seconds: u8) -> Result<Self, FromHmsError> {
        match (hours, minutes, seconds) {
            (_, _, 60) => Err(FromHmsError::LeapSecondsUnsupported),
            (_, _, s @ 61..) => Err(FromHmsError::SecondsOutOfBounds(s)),
            (_, m @ 60.., _) => Err(FromHmsError::MinutesOutOfBounds(m)),
            (h, m, s) => Ok(ServiceTime {
                since_service_midnight: Duration::seconds(
                    (h as i64 * 3600) + (m as i64 * 60) + s as i64,
                ),
            }),
        }
    }

    pub fn overflow_days(&self) -> u64 {
        self.since_service_midnight
            .num_seconds()
            .div_euclid(Self::SECS_PER_DAY) as u64
    }

    fn seconds_within_day(&self) -> u32 {
        self.since_service_midnight
            .num_seconds()
            .rem_euclid(Self::SECS_PER_DAY) as u32
    }

    pub fn time(&self) -> NaiveTime {
        let s = self.seconds_within_day();
        let h = s / 3600;
        let m = (s % 3600) / 60;
        let sec = s % 60;
        NaiveTime::from_hms_opt(h as u32, m as u32, sec as u32).expect("valid mod-24 time")
    }

    pub fn datetime_relative_to(&self, naive_date: NaiveDate) -> NaiveDateTime {
        naive_date.and_hms_opt(0, 0, 0).unwrap() + self.since_service_midnight
    }

    pub fn hours(&self) -> u8 {
        (self.seconds_within_day() / 3600) as u8
    }

    pub fn minutes(&self) -> u8 {
        ((self.seconds_within_day() % 3600) / 60) as u8
    }

    pub fn seconds(&self) -> u8 {
        self.sec
    }
}
