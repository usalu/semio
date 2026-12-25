//! 🔌️ The one seam through which the rule record reads and renames the text of conditions and assignment expressions.

pub use semio_s_trinity_rewriting_expression::parse;

/// 🔁️ Text with every `from` variable renamed to `to`; unreadable text stays as typed.
pub fn rename(text: &str, from: &str, to: &str) -> String {
    semio_s_trinity_rewriting_expression::rename(text, from, to).unwrap_or_else(|_| text.to_string())
}
