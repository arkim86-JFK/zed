use std::time::Instant;

use chrono::{DateTime, Utc};
use serde::{Serialize, ser::SerializeStruct};

#[doc(hidden)]
#[derive(Debug, Clone)]
pub struct TaskTiming {
    pub location: &'static core::panic::Location<'static>,
    pub start: Instant,
    pub end: Instant,
}

/// Serializable variant of [`TaskTiming`]
#[derive(Debug, Serialize)]
pub struct SerializedTaskTiming {
    /// Location of the timing
    #[serde(serialize_with = "serialize_location")]
    pub location: &'static core::panic::Location<'static>,
    /// Time at which the measurement was reported
    pub start: DateTime<Utc>,
    /// Duration of the measurement in nanoseconds
    pub duration: u128,
}

impl SerializedTaskTiming {
    /// Convert an array of [`TaskTiming`] into their serializable format
    pub fn convert(timings: &[TaskTiming]) -> Vec<SerializedTaskTiming> {
        let now = Utc::now();
        let instant_now = Instant::now();

        timings
            .iter()
            .map(|timing| {
                let start = now - instant_now.duration_since(timing.start);
                let duration = instant_now.duration_since(timing.end).as_nanos();
                SerializedTaskTiming {
                    location: timing.location,
                    start,
                    duration,
                }
            })
            .collect()
    }
}

fn serialize_location<S>(location: &core::panic::Location, serializer: S) -> Result<S::Ok, S::Error>
where
    S: serde::Serializer,
{
    let mut serialized = serializer.serialize_struct("Location", 3)?;
    serialized.serialize_field("file", location.file())?;
    serialized.serialize_field("line", &location.line())?;
    serialized.serialize_field("column", &location.column())?;

    serialized.end()
}
