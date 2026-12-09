//! 📚️ The authored operation catalogue shared by native repository commands.

/// 📋️ The compact form of the authored catalogue, equal to it once parsed; `🗜️runtime/🟦️.ts` writes it.
pub const JSON: &str = include_str!("🗜️runtime/🔣️.json");

#[path = "../🧭️invocation/📥️dependencies/🦀️.rs"]
pub mod dependencies;
