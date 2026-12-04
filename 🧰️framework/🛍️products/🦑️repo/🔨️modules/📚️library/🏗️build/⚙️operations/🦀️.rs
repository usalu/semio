//! 📚️ The authored operation catalogue shared by native repository commands.

/// 📋️ Exact catalogue bytes for parsing and comparison with the live checkout.
pub const JSON: &str = include_str!("🔣️catalog.json");

#[path = "../🧭️invocation/📥️dependencies/🦀️.rs"]
pub mod dependencies;
