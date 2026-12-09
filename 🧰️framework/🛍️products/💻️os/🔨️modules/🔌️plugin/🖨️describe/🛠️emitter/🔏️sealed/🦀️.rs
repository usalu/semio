//! 🔏️ A sealed descriptor compiler is judged against its own recorded digests only; the live worktree is never consulted because the sealed binary is the product of its recorded inputs.

use crate::text::Text;

/// 🔏️ One sealed file: its path and the digest it was sealed with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SealedFile { pub path: String, pub sha256: String }

/// 🔏️ Verifies sealed files against their recorded digests and names every drifted path with both digests; `digest` answers `None` for an absent file.
pub fn assert_sealed_files(files: &[SealedFile], digest: &dyn Fn(&str) -> Option<String>) -> Result<(), Text> {
    let drifted: Vec<String> = files.iter().filter_map(|file| {
        let actual = digest(&file.path);
        (actual.as_deref() != Some(file.sha256.as_str())).then(|| format!("{} expected {} actual {}", file.path, file.sha256, actual.as_deref().unwrap_or("absent")))
    }).collect();
    if drifted.is_empty() { return Ok(()); }
    let joined = drifted.join("; ");
    Err(Text::new(format!("Sealed descriptor compiler file changed: {joined}"), format!("Versiegelte Datei des Deskriptor-Compilers geändert: {joined}")))
}
