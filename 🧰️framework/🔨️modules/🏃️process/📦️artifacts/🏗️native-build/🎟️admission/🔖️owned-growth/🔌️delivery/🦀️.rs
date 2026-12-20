//! 🔌 Reads one compiler launch selection from the owning parent's private input pipe.

use super::Capability;
use std::io::{IsTerminal, Read};
use std::time::Duration;

pub(crate) const ARGUMENT: &str = "--semio-owned-compiler-v1";
const MARKER: &str = "semio-owned-compiler-v1";
const MAXIMUM_BYTES: usize = 192;
const DEADLINE_MILLISECONDS: u64 = 5000;

fn decimal(value: &str) -> Option<u64> {
    let count = value.parse::<u64>().ok()?;
    (count != 0 && count.to_string() == value).then_some(count)
}

pub(super) fn decode(input: impl Read, pid: u32) -> Option<Capability> {
    let mut bytes = Vec::new();
    input.take((MAXIMUM_BYTES + 1) as u64).read_to_end(&mut bytes).ok()?;
    if bytes.len() > MAXIMUM_BYTES { return None; }
    let body = std::str::from_utf8(&bytes).ok()?.strip_suffix('\n')?;
    let mut fields = body.split('\t');
    if fields.next()? != MARKER || decimal(fields.next()?)? != u64::from(pid) { return None; }
    let attempt = decimal(fields.next()?)?;
    let source = fields.next()?.to_owned();
    let input = fields.next()?.to_owned();
    fields.next().is_none().then_some(())?;
    Capability::verified(attempt, source, input)
}

pub(crate) fn read_child_input() -> Option<Capability> {
    if std::io::stdin().is_terminal() { return None; }
    let (send, receive) = std::sync::mpsc::sync_channel(1);
    std::thread::Builder::new().name("owned-compiler-delivery".into()).spawn(move || {
        let _ = send.send(decode(std::io::stdin().lock(), std::process::id()));
    }).ok()?;
    receive.recv_timeout(Duration::from_millis(DEADLINE_MILLISECONDS)).ok().flatten()
}

#[cfg(test)]
mod tests {
    #[test]
    fn original_delivery_accepts_only_the_closed_bound_frame() {
        for row in include_str!("🔣️cases.tsv").lines() {
            let fields: Vec<_> = row.split('|').collect();
            assert_eq!(fields.len(), 4);
            let pid = fields[1].parse().unwrap();
            let frame = fields[3].replace("\\t", "\t").replace("\\n", "\n");
            assert_eq!(super::decode(frame.as_bytes(), pid).is_some(), fields[2] == "1", "{}", fields[0]);
        }
    }
}
