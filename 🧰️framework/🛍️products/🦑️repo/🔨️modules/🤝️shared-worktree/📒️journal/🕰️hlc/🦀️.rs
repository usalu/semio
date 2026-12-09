//! 🕰️ The hybrid logical clock of the journal: issue, fold in, render, parse and compare.
//! @see ../🧬️schema/🔣️.json `Hlc`

use super::{policy, Error};

/// ⏰️ A clock value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Clock { pub ms: u64, pub counter: u64 }

/// 🔬️ A parsed hlc.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hlc { pub ms: u64, pub counter: u64, pub origin: String }

/// 🆔️ Whether the text is a lowercase ASCII origin id of at most 40 characters.
pub fn is_origin(text: &str) -> bool {
    let bytes = text.as_bytes();
    !bytes.is_empty() && bytes.len() <= 40 && (bytes[0].is_ascii_digit() || bytes[0].is_ascii_lowercase()) && bytes.iter().all(|byte| byte.is_ascii_digit() || byte.is_ascii_lowercase() || *byte == b'-')
}

/// 🆔️ Admits only a valid origin id.
pub fn require_origin(text: &str) -> Result<&str, Error> { if is_origin(text) { Ok(text) } else { Err(Error::Refused("origin id", text.to_owned())) } }

/// 🔡️ Whether the text is an hlc: 13 digits, 6 digits, an origin id.
pub fn is_hlc(text: &str) -> bool {
    let bytes = text.as_bytes();
    text.is_ascii() && bytes.len() >= 22 && bytes[13] == b'-' && bytes[20] == b'-' && bytes[..13].iter().chain(&bytes[14..20]).all(u8::is_ascii_digit) && is_origin(&text[21..])
}

/// 🔬️ Splits an hlc into its milliseconds, counter and origin.
pub fn parse_hlc(text: &str) -> Result<Hlc, Error> {
    if !is_hlc(text) { return Err(Error::Refused("hlc", text.to_owned())); }
    Ok(Hlc { ms: text[..13].parse().map_err(|_| Error::Refused("hlc", text.to_owned()))?, counter: text[14..20].parse().map_err(|_| Error::Refused("hlc", text.to_owned()))?, origin: text[21..].to_owned() })
}

/// 🖨️ Renders a clock value as the fixed-width hlc that sorts like the total order.
pub fn format_hlc(clock: Clock, origin: &str) -> Result<String, Error> {
    require_origin(origin)?;
    if clock.ms > policy("maximumMilliseconds") || clock.counter > policy("maximumCounter") { return Err(Error::Clock("out of range".into())); }
    Ok(format!("{:013}-{:06}-{origin}", clock.ms, clock.counter))
}

/// ⏰️ Issues the next clock value of a local event: `max(wall, last.ms)`, counter + 1 when the millisecond did not advance.
pub fn tick(last: Clock, wall: u64) -> Result<Clock, Error> {
    let ms = wall.max(last.ms);
    let counter = if ms > last.ms { 0 } else { last.counter + 1 };
    if ms > policy("maximumMilliseconds") || counter > policy("maximumCounter") { return Err(Error::Clock("exhausted".into())); }
    Ok(Clock { ms, counter })
}

/// 🔀️ Folds a received hlc into the clock and refuses one more than `futureMilliseconds` ahead of the wall clock.
pub fn merge(last: Clock, received: &str, wall: u64) -> Result<Clock, Error> {
    let seen = parse_hlc(received)?;
    if seen.ms > wall + policy("futureMilliseconds") { return Err(Error::Clock(format!("{} ms ahead of the wall clock: {received}", seen.ms - wall))); }
    Ok(if seen.ms > last.ms || (seen.ms == last.ms && seen.counter > last.counter) { Clock { ms: seen.ms, counter: seen.counter } } else { last })
}

/// 🏆️ Whether a candidate beats the current state of a path: the greater hlc wins, equal never.
pub fn wins(candidate: &str, current: Option<&str>) -> bool { current.is_none_or(|current| candidate > current) }
