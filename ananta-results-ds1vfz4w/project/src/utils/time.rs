use std::time::{SystemTime, UNIX_EPOCH};

pub(crate) fn to_unix_timestamp(time: Option<SystemTime>) -> Option<u64> {
    match time {
        Some(t) => match t.duration_since(UNIX_EPOCH) {
            Ok(duration) => Some(duration.as_secs()),
            Err(err) => {
                eprintln!("Error: {}", err);
                None
            }
        },
        None => None,
    }
}
