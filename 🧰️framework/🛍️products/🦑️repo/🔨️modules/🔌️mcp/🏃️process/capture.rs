use std::collections::VecDeque;

#[derive(Default)]
pub(crate) struct Capture {
    pub head: Vec<u8>,
    tail: VecDeque<u8>,
    head_tail_bytes: usize,
    pub total: usize,
}

impl Capture {
    pub(super) fn append(&mut self, data: &[u8], head_limit: usize, tail_limit: usize) {
        self.total = self.total.saturating_add(data.len());
        let head_count = head_limit.saturating_sub(self.head.len()).min(data.len());
        self.head.extend_from_slice(&data[..head_count]);
        let beyond_head = &data[head_count..];
        let keep = beyond_head.len().min(tail_limit);
        let discard = self.tail.len().saturating_sub(tail_limit - keep);
        self.tail.drain(..discard);
        self.tail.extend(&beyond_head[beyond_head.len() - keep..]);
        self.head_tail_bytes = (self.head_tail_bytes + head_count).min(tail_limit - self.tail.len());
    }

    pub fn text(&self) -> String {
        let head_suffix = &self.head[self.head.len() - self.head_tail_bytes..];
        let (first, second) = self.tail.as_slices();
        let bytes = match (head_suffix.is_empty(), first.is_empty(), second.is_empty()) {
            (_, true, true) => std::borrow::Cow::Borrowed(head_suffix),
            (true, _, true) => std::borrow::Cow::Borrowed(first),
            _ => std::borrow::Cow::Owned([head_suffix, first, second].concat()),
        };
        let mut text = String::from_utf8_lossy(&bytes).into_owned();
        if text.as_bytes().contains(&0) { text.retain(|character| character != '\0'); }
        text
    }

    pub fn truncated(&self) -> bool { self.total > self.head_tail_bytes + self.tail.len() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    #[test]
    fn bounded_streams_match_neutral_capture_vectors() {
        let cases: Value = serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/build-output.json")).unwrap();
        for case in cases["cases"].as_array().unwrap() {
            let mut capture = Capture::default();
            for chunk in case["chunks"].as_array().unwrap() {
                capture.append(chunk.as_str().unwrap().as_bytes(), case["headLimit"].as_u64().unwrap() as usize, case["tailLimit"].as_u64().unwrap() as usize);
            }
            if let Some(hex) = case["headHex"].as_str() {
                let observed: String = capture.head.iter().map(|byte| format!("{byte:02x}")).collect();
                assert_eq!(observed, hex);
            } else {
                assert_eq!(capture.head, case["head"].as_str().unwrap().as_bytes());
            }
            assert_eq!(capture.text(), case["tail"]);
            assert_eq!(capture.total as u64, case["bytes"].as_u64().unwrap());
            assert_eq!(capture.truncated(), case["truncated"]);
            assert_eq!(capture.tail.len() as u64, case["ringBytes"].as_u64().unwrap());
        }
    }
}
