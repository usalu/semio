//! 📚️ Example demo for stdio.idml: a minimal two-run IDML package.

use semio_ui_locale::LocalizedLabel;

pub const ID: &str = "demo";
pub fn label() -> LocalizedLabel {
    LocalizedLabel::native("Demo", "Demo")
}
pub const ICON: &str = "file";
/// 📦️ The package bytes the example ships; they decode to a strict IDML package.
pub const NATIVE_BYTES: &[u8] = include_bytes!("🖼️assets/🧪️example/📚️.idml");

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
