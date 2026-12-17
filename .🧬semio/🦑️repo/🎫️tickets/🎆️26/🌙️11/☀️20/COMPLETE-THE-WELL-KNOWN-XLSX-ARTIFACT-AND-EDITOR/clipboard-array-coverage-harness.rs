//! 🧪 Isolated array coverage proof harness.
#[path = "clipboard-array-coverage-candidate.rs"]
mod coverage;
#[cfg(test)]
#[path = "clipboard-array-coverage-law.rs"]
mod law;
