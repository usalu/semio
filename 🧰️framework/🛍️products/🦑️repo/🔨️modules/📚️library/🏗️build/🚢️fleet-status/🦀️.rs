//! 🚢️ The pure core of repo fleet status: facts in, report, summary, selection and rendering out. Every function is a pure
//! function of its arguments and keeps the key order of the TypeScript twin, so its JSON is byte-identical.
//!
//! @see ./🧬️schema/🔣️.json the closed schema (policy and EN+DE texts)
//! @see ./🟦️.ts the TypeScript twin and oracle

#[path = "🔎️access/🦀️.rs"]
pub mod access;

#[path = "🗣️text/🦀️.rs"]
pub mod text;

#[path = "🧮️aggregate/🦀️.rs"]
pub mod aggregate;

#[path = "📇️summary/🦀️.rs"]
pub mod summary;

#[path = "🖨️render/🦀️.rs"]
pub mod render;

#[path = "🎯️select/🦀️.rs"]
pub mod select;

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
