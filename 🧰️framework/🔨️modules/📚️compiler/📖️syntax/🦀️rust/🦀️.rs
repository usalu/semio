//! 🦀️ Owned Rust syntax inspection domains.

#[path = "📁️paths/🦀️.rs"]
pub mod paths;

#[path = "🧬️tokens/🦀️.rs"]
pub mod tokens;

#[path = "📤️generation/🦀️.rs"]
pub mod generation;

#[cfg(test)]
use crate as rust;

#[cfg(test)]
#[path = "📁️paths/🧪️tests/🦀️.rs"]
mod paths_tests;

#[cfg(test)]
#[path = "📤️generation/🧪️tests/🦀️.rs"]
mod generation_tests;
