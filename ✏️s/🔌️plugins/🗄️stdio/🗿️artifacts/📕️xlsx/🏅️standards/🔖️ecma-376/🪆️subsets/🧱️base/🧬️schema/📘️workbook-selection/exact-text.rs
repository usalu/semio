//! 🔤️ Paid equality for two original immutable text values.

/// 🧮 Compares exact UTF-8 bytes under the caller's work grant.
#[derive(Default)]
pub struct ExactTextCursor {
    left: usize,
    left_len: usize,
    right: usize,
    right_len: usize,
    offset: usize,
    started: bool,
    result: Option<bool>,
}

impl ExactTextCursor {
    /// ⏭ Advances without retaining source references.
    pub fn advance(&mut self, left: &str, right: &str, maximum_work: usize) -> Result<(usize, bool), &'static str> {
        if self.started && (self.left != left.as_ptr() as usize || self.left_len != left.len() || self.right != right.as_ptr() as usize || self.right_len != right.len()) {
            return Err("text comparison source changed");
        }
        if maximum_work == 0 { return Ok((0, self.result.is_some())); }
        let mut used = 0;
        if !self.started {
            self.left = left.as_ptr() as usize; self.left_len = left.len();
            self.right = right.as_ptr() as usize; self.right_len = right.len();
            self.started = true; used += 1;
            if left.len() != right.len() { self.result = Some(false); }
            else if left.is_empty() { self.result = Some(true); }
        }
        while used < maximum_work && self.result.is_none() {
            used += 1;
            if left.as_bytes()[self.offset] != right.as_bytes()[self.offset] { self.result = Some(false); }
            else {
                self.offset += 1;
                if self.offset == left.len() { self.result = Some(true); }
            }
        }
        Ok((used, self.result.is_some()))
    }

    /// 📍 Returns the completed comparison.
    pub fn result(&self) -> Option<bool> { self.result }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neutral_texts_use_one_unit_grants() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/exact-text.json")).unwrap();
        for case in fixture["cases"].as_array().unwrap() {
            let left = case["left"].as_str().unwrap();
            let right = case["right"].as_str().unwrap();
            let mut cursor = ExactTextCursor::default();
            for _ in 0..8192 {
                let (used, done) = cursor.advance(left, right, 1).unwrap();
                assert!(used <= 1);
                if done { break; }
            }
            assert_eq!(cursor.result(), case["equal"].as_bool());
        }
    }
}
