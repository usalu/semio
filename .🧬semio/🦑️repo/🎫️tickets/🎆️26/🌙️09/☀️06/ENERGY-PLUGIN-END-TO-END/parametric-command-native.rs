//! 🎮️ Detached candidate command value boundary; not registered with the editor.
#[derive(Debug, PartialEq)]
pub enum Command { Start, Advance { resume: bool }, Cancel { run: Option<u8> }, Apply { run: u8 }, Discard }
/// 🔢️ Validates the baseline-inclusive queue index against the current sixteen-run plan bound.
pub fn index(value: u64) -> Option<u8> { (value < 16).then_some(value as u8) }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn plan_indices_include_baseline_and_exclude_the_seventeenth() {
        assert_eq!(index(0), Some(0)); assert_eq!(index(15), Some(15)); assert_eq!(index(16), None); assert_eq!(index(u64::MAX), None);
    }
}
