//! 🧾️ Borrowed canonical fragment view for a funded typed-result page.
use semio_framework_pack_json::{JsonWriteNode, JsonWriteSource};
use semio_framework_value::{Number, ValueError, ValueRefusalKind};

pub type WitnessBytes = semio_framework_value::paged::PagedBytes<{ isize::MAX as usize }>;

struct Decimal { bytes: [u8; 20], start: usize }
impl Decimal {
    fn new(mut value: u64) -> Self {
        let mut bytes = [0; 20];
        let mut start = bytes.len();
        loop { start -= 1; bytes[start] = b'0' + (value % 10) as u8; value /= 10; if value == 0 { break; } }
        Self { bytes, start }
    }
    fn text(&self) -> &str { std::str::from_utf8(&self.bytes[self.start..]).expect("decimal digits are UTF-8") }
}

/// 🪟️ Borrows unchanged committed bytes for a single paid encoding turn.
pub struct WitnessFragmentWire<'a> {
    operation: Decimal, generation: Decimal, index: u8, bytes: &'a WitnessBytes, offset: usize, length: usize,
}
fn invalid() -> ValueError { ValueError::literal(ValueRefusalKind::InvariantViolated, "witness page source or path is invalid") }
impl<'a> WitnessFragmentWire<'a> {
    /// 🎟️ Binds a nonempty fragment to the immutable operation birth identity.
    pub fn new(operation: u64, generation: u64, index: u8, bytes: &'a WitnessBytes, offset: usize, length: usize) -> Option<Self> {
        if length == 0 || length > 4000 || offset.checked_add(length)? > bytes.len() { return None; }
        Some(Self { operation: Decimal::new(operation), generation: Decimal::new(generation), index, bytes, offset, length })
    }
}
impl JsonWriteSource for WitnessFragmentWire<'_> {
    fn node_at_path(&self, path: &[usize]) -> Result<JsonWriteNode<'_>, ValueError> {
        match path {
            [] => Ok(JsonWriteNode::Object(6)),
            [0] => Ok(JsonWriteNode::Number(Number::UInt(1))),
            [1] => Ok(JsonWriteNode::String("fragment")),
            [2] => Ok(JsonWriteNode::String(self.operation.text())),
            [3] => Ok(JsonWriteNode::String(self.generation.text())),
            [4] => Ok(JsonWriteNode::Number(Number::UInt(self.index.into()))),
            [5] => Ok(JsonWriteNode::Array(self.length)),
            [5, index] if *index < self.length => self.bytes.retained_bytes().contiguous_at(self.offset + *index).and_then(|page| page.first()).map(|value| JsonWriteNode::Number(Number::UInt((*value).into()))).ok_or_else(invalid),
            _ => Err(invalid()),
        }
    }
    fn object_key_at_path(&self, path: &[usize], index: usize) -> Result<&str, ValueError> {
        if !path.is_empty() { return Err(invalid()); }
        ["version", "kind", "operationId", "generation", "index", "bytes"].get(index).copied().ok_or_else(invalid)
    }
}

/// 🏁️ Borrows the committed digest and original operation birth for a terminal page.
pub struct WitnessTerminalWire<'a> {
    operation: Decimal, generation: Decimal, fragments: u16, total_bytes: usize, committed_count: u64, outcome: &'a str, coverage: &'a str, sha256: &'a str,
}
impl<'a> WitnessTerminalWire<'a> {
    /// 🎟️ Rejects incomplete framing or an invalid bounded terminal before encoding.
    pub fn new(operation: u64, generation: u64, fragments: u16, total_bytes: usize, committed_count: u64, outcome: &'a str, coverage: &'a str, sha256: &'a str) -> Option<Self> {
        if fragments > 256 || total_bytes > 1_024_000 || !matches!(outcome, "complete" | "fault" | "cancelled") || !matches!(coverage, "complete" | "unavailable") || sha256.len() != 64 || !sha256.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)) { return None; }
        Some(Self { operation: Decimal::new(operation), generation: Decimal::new(generation), fragments, total_bytes, committed_count, outcome, coverage, sha256 })
    }
}
impl JsonWriteSource for WitnessTerminalWire<'_> {
    fn node_at_path(&self, path: &[usize]) -> Result<JsonWriteNode<'_>, ValueError> {
        match path {
            [] => Ok(JsonWriteNode::Object(10)),
            [0] => Ok(JsonWriteNode::Number(Number::UInt(1))),
            [1] => Ok(JsonWriteNode::String("terminal")),
            [2] => Ok(JsonWriteNode::String(self.operation.text())),
            [3] => Ok(JsonWriteNode::String(self.generation.text())),
            [4] => Ok(JsonWriteNode::Number(Number::UInt(self.fragments.into()))),
            [5] => Ok(JsonWriteNode::Number(Number::UInt(self.total_bytes as u64))),
            [6] => Ok(JsonWriteNode::Number(Number::UInt(self.committed_count))),
            [7] => Ok(JsonWriteNode::String(self.outcome)),
            [8] => Ok(JsonWriteNode::String(self.coverage)),
            [9] => Ok(JsonWriteNode::String(self.sha256)),
            _ => Err(invalid()),
        }
    }
    fn object_key_at_path(&self, path: &[usize], index: usize) -> Result<&str, ValueError> {
        if !path.is_empty() { return Err(invalid()); }
        ["version", "kind", "operationId", "generation", "fragments", "totalBytes", "committedCount", "outcome", "coverage", "sha256"].get(index).copied().ok_or_else(invalid)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn borrowed_fragment_preserves_birth_identity_and_octet_boundaries() {
        let bytes = WitnessBytes::try_from_slice(&[0, 9, 10, 99, 100, 255]).unwrap();
        let page = WitnessFragmentWire::new(u64::MAX, 17, 255, &bytes, 1, 4).unwrap();
        assert_eq!(page.operation.text(), "18446744073709551615");
        assert_eq!(page.generation.text(), "17");
        assert!(matches!(page.node_at_path(&[5, 0]), Ok(JsonWriteNode::Number(Number::UInt(9)))));
        assert!(matches!(page.node_at_path(&[5, 3]), Ok(JsonWriteNode::Number(Number::UInt(100)))));
        assert!(page.node_at_path(&[5, 4]).is_err());
        assert!(WitnessFragmentWire::new(0, 0, 0, &bytes, 6, 1).is_none());
        assert!(WitnessFragmentWire::new(0, 0, 0, &bytes, 0, 0).is_none());
        let digest = "0".repeat(64);
        let terminal = WitnessTerminalWire::new(42, 17, 1, 4, 1, "cancelled", "complete", &digest).unwrap();
        assert_eq!(terminal.operation.text(), "42");
        assert!(matches!(terminal.node_at_path(&[7]), Ok(JsonWriteNode::String("cancelled"))));
        assert!(WitnessTerminalWire::new(0, 0, 0, 0, 0, "complete", "complete", "bad").is_none());
    }
}
