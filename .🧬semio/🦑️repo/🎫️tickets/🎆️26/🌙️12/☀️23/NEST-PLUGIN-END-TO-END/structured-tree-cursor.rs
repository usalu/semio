//! 🌳️ Allocation-free incremental traversal of an already retained value.
#[cfg(not(test))]
use semio_framework_value::DslValue;
#[derive(Clone, Copy, Debug, Default)]
#[cfg_attr(not(test), derive(semio_framework_value::RetireOwned))]
struct Frame { index: usize, next: usize, entered: bool, key_emitted: bool }
#[derive(Debug, PartialEq, Eq)]
#[cfg_attr(not(test), derive(semio_framework_value::RetireOwned))]
#[cfg_attr(not(test), value(send_only))]
enum CursorError { Depth, Capacity, ChangedSource }
enum Event<'a> { Value(&'a DslValue, usize), Key(&'a str, usize), Edge, Done }
#[cfg_attr(not(test), derive(semio_framework_value::RetireOwned))]
#[cfg_attr(not(test), value(send_only))]
struct TreeCursor { frames: Vec<Frame>, maximum_depth: usize, done: bool }
impl TreeCursor {
    fn from_reserved(frames: Vec<Frame>, maximum_depth: usize) -> Result<Self, (CursorError, Vec<Frame>)> {
        if maximum_depth == 0 { return Err((CursorError::Depth, frames)); }
        if !frames.is_empty() || frames.capacity() < maximum_depth { return Err((CursorError::Capacity, frames)); }
        let mut cursor = Self { frames, maximum_depth, done: false };
        cursor.frames.push(Frame::default());
        Ok(cursor)
    }
    fn current<'a>(&self, root: &'a DslValue) -> Result<&'a DslValue, CursorError> {
        let mut value = root;
        for frame in self.frames.iter().skip(1) {
            value = match value { DslValue::Array(items) => items.get(frame.index), DslValue::Object(items) => items.get(frame.index).map(|(_, value)| value), _ => None }.ok_or(CursorError::ChangedSource)?;
        }
        Ok(value)
    }
    fn current_text<'a>(&self, root: &'a DslValue, key: bool) -> Result<&'a str, CursorError> {
        match (key, self.current(root)?) {
            (false, DslValue::String(value)) => Ok(value),
            (true, DslValue::Object(items)) => items.get(self.frames.last().ok_or(CursorError::ChangedSource)?.next).map(|(key, _)| key.as_str()).ok_or(CursorError::ChangedSource),
            _ => Err(CursorError::ChangedSource),
        }
    }
    fn step<'a>(&mut self, root: &'a DslValue) -> Result<Event<'a>, CursorError> {
        if self.done { return Ok(Event::Done); }
        let mut value = root;
        for frame in self.frames.iter().skip(1) {
            value = match value {
                DslValue::Array(items) => items.get(frame.index),
                DslValue::Object(items) => items.get(frame.index).map(|(_, value)| value),
                _ => None,
            }.ok_or(CursorError::ChangedSource)?;
        }
        let depth = self.frames.len();
        let frame = self.frames.last_mut().ok_or(CursorError::ChangedSource)?;
        if !frame.entered { frame.entered = true; return Ok(Event::Value(value, depth)); }
        let length = match value { DslValue::Array(items) => items.len(), DslValue::Object(items) => items.len(), _ => 0 };
        if frame.next == length {
            self.frames.pop();
            if self.frames.is_empty() { self.done = true; return Ok(Event::Done); }
            return Ok(Event::Edge);
        }
        if frame.next > length { return Err(CursorError::ChangedSource); }
        if let DslValue::Object(items) = value {
            if !frame.key_emitted {
                frame.key_emitted = true;
                return Ok(Event::Key(&items[frame.next].0, depth));
            }
        }
        if depth >= self.maximum_depth { return Err(CursorError::Depth); }
        if self.frames.len() == self.frames.capacity() { return Err(CursorError::Capacity); }
        let frame = self.frames.last_mut().unwrap();
        let index = frame.next;
        frame.next += 1;
        frame.key_emitted = false;
        self.frames.push(Frame { index, ..Frame::default() });
        Ok(Event::Edge)
    }
}

#[derive(Debug, PartialEq, Eq)]
#[cfg_attr(not(test), derive(semio_framework_value::RetireOwned))]
#[cfg_attr(not(test), value(send_only))]
enum MetricError { Cursor(CursorError), Items, StringBytes, ChangedSource, DuplicateKey }
#[cfg_attr(not(test), derive(semio_framework_value::RetireOwned))]
#[cfg_attr(not(test), value(send_only))]
struct KeyCheck { target: usize, prior: usize, offset: usize }
#[cfg_attr(not(test), derive(semio_framework_value::RetireOwned))]
#[cfg_attr(not(test), value(send_only))]
struct TreeMetrics { cursor: TreeCursor, items: usize, maximum_items: usize, maximum_string_bytes: usize, refusal: Option<MetricError>, text: Option<(bool, EscapedLength)>, key_check: Option<KeyCheck> }
impl TreeMetrics {
    fn step(&mut self, root: &DslValue) -> Result<bool, &MetricError> {
        if self.refusal.is_some() { return Err(self.refusal.as_ref().unwrap()); }
        if let Some((key, metric)) = self.text.as_mut() {
            let text = match self.cursor.current_text(root, *key) { Ok(text) => text, Err(error) => { self.refusal = Some(MetricError::Cursor(error)); return Err(self.refusal.as_ref().unwrap()); } };
            match metric.step(text) {
                Ok(true) => self.text = None,
                Ok(false) => {},
                Err(TextError::Limit) => { self.refusal = Some(MetricError::StringBytes); return Err(self.refusal.as_ref().unwrap()); },
                Err(TextError::ChangedSource) => { self.refusal = Some(MetricError::ChangedSource); return Err(self.refusal.as_ref().unwrap()); },
            }
            return Ok(false);
        }
        if let Some(check) = self.key_check.as_mut() {
            let rows = match self.cursor.current(root) { Ok(DslValue::Object(rows)) => rows, _ => { self.refusal = Some(MetricError::ChangedSource); return Err(self.refusal.as_ref().unwrap()); } };
            if check.prior == check.target { self.key_check = None; return Ok(false); }
            let Some((target, _)) = rows.get(check.target) else { self.refusal = Some(MetricError::ChangedSource); return Err(self.refusal.as_ref().unwrap()); };
            let Some((prior, _)) = rows.get(check.prior) else { self.refusal = Some(MetricError::ChangedSource); return Err(self.refusal.as_ref().unwrap()); };
            if target.len() != prior.len() { check.prior += 1; check.offset = 0; return Ok(false); }
            let end = check.offset.saturating_add(64).min(target.len());
            if target.as_bytes()[check.offset..end] != prior.as_bytes()[check.offset..end] { check.prior += 1; check.offset = 0; return Ok(false); }
            if end == target.len() { self.refusal = Some(MetricError::DuplicateKey); return Err(self.refusal.as_ref().unwrap()); }
            check.offset = end;
            return Ok(false);
        }
        let event = match self.cursor.step(root) {
            Ok(event) => event,
            Err(error) => { self.refusal = Some(MetricError::Cursor(error)); return Err(self.refusal.as_ref().unwrap()); }
        };
        let string = match event {
            Event::Value(DslValue::String(value), _) => Some((false, value.as_str())),
            Event::Key(value, _) => Some((true, value)),
            Event::Value(DslValue::Bytes(value), _) => {
                let encoded = value.len().checked_add(2).and_then(|length| (length / 3).checked_mul(4));
                if encoded.is_none_or(|length| length > self.maximum_string_bytes) { self.refusal = Some(MetricError::StringBytes); return Err(self.refusal.as_ref().unwrap()); }
                None
            },
            Event::Value(_, _) => None,
            Event::Edge => return Ok(false),
            Event::Done => return Ok(true),
        };
        self.items = match self.items.checked_add(1) {
            Some(items) if items <= self.maximum_items => items,
            _ => { self.refusal = Some(MetricError::Items); return Err(self.refusal.as_ref().unwrap()); }
        };
        if let Some((key, value)) = string {
            if key { self.key_check = Some(KeyCheck { target: self.cursor.frames.last().unwrap().next, prior: 0, offset: 0 }); }
            self.text = Some((key, EscapedLength::new(value, self.maximum_string_bytes)));
        }
        Ok(false)
    }
}


#[derive(Debug, PartialEq, Eq)]
enum TextError { ChangedSource, Limit }
#[cfg_attr(not(test), derive(semio_framework_value::RetireOwned))]
#[cfg_attr(not(test), value(send_only))]
struct EscapedLength { address: usize, length: usize, offset: usize, encoded: usize, limit: usize, failed: bool }
impl EscapedLength {
    fn new(text: &str, limit: usize) -> Self { Self { address: text.as_ptr() as usize, length: text.len(), offset: 0, encoded: 0, limit, failed: false } }
    fn step(&mut self, text: &str) -> Result<bool, TextError> {
        if self.failed { return Err(TextError::Limit); }
        if (text.as_ptr() as usize, text.len()) != (self.address, self.length) { return Err(TextError::ChangedSource); }
        for _ in 0..64 {
            let Some(&byte) = text.as_bytes().get(self.offset) else { return Ok(true); };
            let extent = match byte { b'"' | b'\\' | 8 | 9 | 10 | 12 | 13 => 2, 0..=31 => 6, _ => 1 };
            let Some(encoded) = self.encoded.checked_add(extent).filter(|bytes| *bytes <= self.limit) else { self.failed = true; return Err(TextError::Limit); };
            self.encoded = encoded;
            self.offset += 1;
        }
        Ok(self.offset == self.length)
    }
}

#[cfg(test)]
#[derive(Debug)]
enum DslValue { Null, String(String), Bytes(Vec<u8>), Array(Vec<DslValue>), Object(Vec<(String, DslValue)>) }
#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> DslValue {
        DslValue::Object(vec![("a".into(), DslValue::Array(vec![DslValue::String("x".into()), DslValue::Null])), ("b".into(), DslValue::String("y".into()))])
    }
    #[test]
    fn walks_one_event_per_step_without_growing_its_stack() {
        let root = sample(); let mut cursor = TreeCursor::from_reserved(Vec::with_capacity(3), 3).unwrap();
        let address = cursor.frames.as_ptr(); let mut events = Vec::new();
        loop {
            match cursor.step(&root).unwrap() {
                Event::Value(value, depth) => events.push(format!("value:{depth}:{}", match value { DslValue::Object(_) => "object", DslValue::Array(_) => "array", DslValue::String(text) => text, DslValue::Bytes(_) => "bytes", DslValue::Null => "null" })),
                Event::Key(key, depth) => events.push(format!("key:{depth}:{key}")),
                Event::Edge => {}, Event::Done => break,
            }
            assert_eq!(cursor.frames.as_ptr(), address);
        }
        assert_eq!(events, ["value:1:object", "key:1:a", "value:2:array", "value:3:x", "value:3:null", "key:1:b", "value:2:y"]);
        assert!(matches!(cursor.step(&root).unwrap(), Event::Done));
    }
    #[test]
    fn refuses_depth_before_pushing_child_and_keeps_stack_intact() {
        let root = sample(); let mut cursor = TreeCursor::from_reserved(Vec::with_capacity(2), 2).unwrap();
        loop { match cursor.step(&root) { Err(error) => { assert_eq!(error, CursorError::Depth); break }, Ok(Event::Done) => panic!("expected a depth refusal"), Ok(_) => {} } }
        assert_eq!(cursor.frames.len(), 2);
        assert!(matches!(cursor.step(&root), Err(CursorError::Depth)));
    }
    #[test]
    fn refuses_an_unfunded_or_nonempty_stack() {
        assert!(matches!(TreeCursor::from_reserved(Vec::new(), 2), Err((CursorError::Capacity, _))));
        assert!(matches!(TreeCursor::from_reserved(vec![Frame::default()], 1), Err((CursorError::Capacity, _))));
        assert!(matches!(TreeCursor::from_reserved(Vec::new(), 0), Err((CursorError::Depth, _))));
    }
    #[test]
    fn counts_keys_and_values_and_retains_limit_refusals() {
        let root = sample();
        let cursor = TreeCursor::from_reserved(Vec::with_capacity(3), 3).unwrap();
        let mut metrics = TreeMetrics { cursor, items: 0, maximum_items: 6, maximum_string_bytes: 8, refusal: None, text: None, key_check: None };
        while metrics.step(&root).is_ok_and(|done| !done) {}
        assert_eq!(metrics.refusal, Some(MetricError::Items));
        assert_eq!(metrics.step(&root), Err(&MetricError::Items));
        let cursor = TreeCursor::from_reserved(Vec::with_capacity(3), 3).unwrap();
        let mut metrics = TreeMetrics { cursor, items: 0, maximum_items: 7, maximum_string_bytes: 1, refusal: None, text: None, key_check: None };
        while !metrics.step(&root).unwrap() {}
        assert_eq!(metrics.items, 7);
        let cursor = TreeCursor::from_reserved(Vec::with_capacity(3), 3).unwrap();
        let mut metrics = TreeMetrics { cursor, items: 0, maximum_items: 7, maximum_string_bytes: 0, refusal: None, text: None, key_check: None };
        while metrics.step(&root).is_ok_and(|done| !done) {}
        assert_eq!(metrics.refusal, Some(MetricError::StringBytes));
    }

    #[test]
    fn counts_escaped_utf8_incrementally_and_retains_refusal() {
        let text = "é\"\n\u{0001}";
        let mut metric = EscapedLength::new(text, 12);
        while !metric.step(text).unwrap() {}
        assert_eq!(metric.encoded, 12);
        let mut short = EscapedLength::new(text, 11);
        while short.step(text).is_ok_and(|done| !done) {}
        assert_eq!(short.step(text), Err(TextError::Limit));
        let other = String::from(text);
        let mut original = EscapedLength::new(text, 12);
        assert_eq!(original.step(&other), Err(TextError::ChangedSource));
    }

    #[test]
    fn byte_values_count_as_one_base64_string() {
        let root = DslValue::Bytes(vec![1, 2]);
        let cursor = TreeCursor::from_reserved(Vec::with_capacity(1), 1).unwrap();
        let mut metrics = TreeMetrics { cursor, items: 0, maximum_items: 1, maximum_string_bytes: 4, refusal: None, text: None, key_check: None };
        while !metrics.step(&root).unwrap() {}
        assert_eq!(metrics.items, 1);
        let cursor = TreeCursor::from_reserved(Vec::with_capacity(1), 1).unwrap();
        let mut metrics = TreeMetrics { cursor, items: 0, maximum_items: 1, maximum_string_bytes: 3, refusal: None, text: None, key_check: None };
        assert_eq!(metrics.step(&root), Err(&MetricError::StringBytes));
    }

    #[test]
    fn enforces_escaped_not_raw_string_extent() {
        let root = DslValue::String("\"".into());
        let cursor = TreeCursor::from_reserved(Vec::with_capacity(1), 1).unwrap();
        let mut metrics = TreeMetrics { cursor, items: 0, maximum_items: 1, maximum_string_bytes: 1, refusal: None, text: None, key_check: None };
        while metrics.step(&root).is_ok_and(|done| !done) {}
        assert_eq!(metrics.refusal, Some(MetricError::StringBytes));
    }

    #[test]
    fn rejects_duplicate_keys_after_bounded_prefix_comparisons() {
        let key = "a".repeat(130);
        let root = DslValue::Object(vec![(key.clone(), DslValue::Null), (key, DslValue::Null)]);
        let cursor = TreeCursor::from_reserved(Vec::with_capacity(2), 2).unwrap();
        let mut metrics = TreeMetrics { cursor, items: 0, maximum_items: 10, maximum_string_bytes: 200, refusal: None, text: None, key_check: None };
        let mut steps = 0;
        while metrics.step(&root).is_ok_and(|done| !done) { steps += 1; }
        assert_eq!(metrics.refusal, Some(MetricError::DuplicateKey));
        assert!(steps > 8);
        assert_eq!(metrics.step(&root), Err(&MetricError::DuplicateKey));
    }

}
