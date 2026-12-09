# Installer Bytes Text Visibility

The failed immutable source snapshot `de7167a92270` compiled `semio-framework-replica-join-verbs`, whose `🌱️seed-join/🦀️.rs:4` imports `status::bytes_text` from `semio-framework-repo-cli-replica-verbs`. The defining `🔁️replica-verbs/📋️status/🦀️.rs:37` was `pub(crate)`, SHA-256 `812831e8868612c44d047d99537b9acc8f19b5af8028e601111ae569bafb0e98`; the compiler emitted E0603. The current live definition is already `pub fn`, SHA-256 `d240755c6ceffc76a1ea44e1819292428283baa214480edbfacbb8d45102a21a`, and `replica-verbs/🦀️.rs` exports `pub mod status`.

The current immutable installer snapshot `/Users/ueli/.lv/o/3f08/c/e1f733aee64c` contains the exact same corrected file hash. The current installer log was still receiving compiler output and had no E0603 at inspection; its final outcome was not established. No source was changed and no build was started by this check.
