use std::time::Duration;
use time::PlainDateTime as DateTime;

const THOUSAND: u64 = 1_000_000_000;

// Returns a DateTime one billion seconds after start.
pub fn after(start: DateTime) -> DateTime {
    start + Duration::from_secs(THOUSAND)
}
