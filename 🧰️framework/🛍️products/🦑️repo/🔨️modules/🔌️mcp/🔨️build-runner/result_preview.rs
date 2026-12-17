use serde_json::Value;
use std::io::{self, Write};

#[derive(Default)]
struct ByteCount(usize);

impl Write for ByteCount {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0 += bytes.len();
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

pub(super) fn compact_bytes(value: &Value) -> usize {
    let mut count = ByteCount::default();
    serde_json::to_writer(&mut count, value).expect("serializing a JSON value to a byte counter");
    count.0
}

struct Preview {
    bytes: Vec<u8>,
    limit: usize,
}

impl Write for Preview {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let count = bytes.len().min(self.limit - self.bytes.len());
        self.bytes.extend_from_slice(&bytes[..count]);
        if count < bytes.len() {
            return Err(io::ErrorKind::WriteZero.into());
        }
        Ok(count)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

pub(super) fn pretty_prefix(value: &Value, limit: usize) -> String {
    if limit == 0 { return String::new(); }
    let mut output = Preview { bytes: Vec::new(), limit };
    let _ = serde_json::to_writer_pretty(&mut output, value);
    if let Err(error) = std::str::from_utf8(&output.bytes) {
        output.bytes.truncate(error.valid_up_to());
    }
    String::from_utf8(output.bytes).expect("preview ends on a UTF-8 boundary")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preview_keeps_exact_json_byte_counts_and_utf8_prefixes() {
        let cases: Vec<Value> = serde_json::from_str(include_str!("result-preview.json")).unwrap();
        for case in cases {
            let value = &case["data"];
            let limit = case["maxBytes"].as_u64().unwrap() as usize;
            assert_eq!(compact_bytes(value), case["compactBytes"].as_u64().unwrap() as usize);
            assert_eq!(pretty_prefix(value, limit), case["preview"].as_str().unwrap());
        }
    }
}
