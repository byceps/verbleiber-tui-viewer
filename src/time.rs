/*
 * Copyright 2026 Jochen Kupperschmidt
 * License: MIT
 */

use jiff::{SignedDuration, Timestamp, Unit};

pub(crate) fn format_time_ago(timestamp: Timestamp, now: Timestamp) -> String {
    let duration = timestamp.duration_until(now);
    let rounded = round_duration(duration);
    format!("{:#}", rounded)
}

fn round_duration(duration: SignedDuration) -> SignedDuration {
    let unit = get_round_unit(duration);
    duration.round(unit).unwrap()
}

const ONE_MINUTE_IN_SECONDS: i64 = 60;
const ONE_HOUR_IN_SECONDS: i64 = 60 * ONE_MINUTE_IN_SECONDS;

fn get_round_unit(duration: SignedDuration) -> Unit {
    match duration.as_secs() {
        secs if secs >= 3 * ONE_HOUR_IN_SECONDS => Unit::Hour,
        secs if secs >= ONE_MINUTE_IN_SECONDS => Unit::Minute,
        _ => Unit::Second,
    }
}
