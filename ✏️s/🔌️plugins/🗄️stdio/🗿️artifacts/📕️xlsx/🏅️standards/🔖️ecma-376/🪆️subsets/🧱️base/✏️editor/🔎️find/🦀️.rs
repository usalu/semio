//! 🔎 Bounded worksheet Find primitives and localized engagement.

#[path = "matcher.rs"]
mod matcher;
pub use matcher::{Matcher, Pattern};
#[path = "discovery.rs"]
pub mod discovery;
#[path = "job.rs"]
pub mod job;
#[path = "scan.rs"]
pub mod scan;
#[path = "visibility.rs"]
pub mod visibility;
#[path = "selection.rs"]
pub mod selection;
#[path = "view.rs"]
pub mod view;

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
