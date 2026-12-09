//! 🧰️ Shared context of the native workspace commands `stdio`, `examples`, `generate` and `scale-fixture`: the repository root, the
//! explicitly chosen language (there is no default language), process cancellation and bilingual messages.
//! @see ../🧱️scale-fixture/🦀️.rs

use std::io::Write;
use std::path::Path;

/// 🛑️ The exit code of a cancelled command.
pub const CANCELLED: i32 = 130;

/// 🧳️ What every native workspace command receives from the verb that fronts it.
pub struct Context<'a> {
    pub root: &'a Path,
    pub language: &'a str,
    pub cancelled: &'a dyn Fn() -> bool,
}

impl Context<'_> {
    /// 🗣️ Picks the English or the German wording of one message.
    pub fn say(&self, en: impl Into<String>, de: impl Into<String>) -> String {
        if self.language == "de" { de.into() } else { en.into() }
    }

    /// 🛑️ True once the process observed an interrupt.
    pub fn stopped(&self) -> bool { (self.cancelled)() }

    /// 🛑️ Reports the cancellation in the chosen language and returns its exit code.
    pub fn cancel(&self, err: &mut dyn Write, command: &str) -> i32 {
        let _ = writeln!(err, "[{command}] {}", self.say("Cancelled.", "Abgebrochen."));
        CANCELLED
    }
}
