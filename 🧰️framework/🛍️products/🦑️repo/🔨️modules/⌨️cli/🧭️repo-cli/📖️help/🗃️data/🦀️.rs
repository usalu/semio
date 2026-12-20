//! 📖️ Compiled public command help and metadata.

const HELP_TEXT: &str = include_str!(concat!(env!("OUT_DIR"), "/build-help.txt"));

/// 🗂️ Input for the caller's lazily decoded help flags and labels.
pub const HELP_INDEX_JSON: &str = include_str!(concat!(env!("OUT_DIR"), "/build-help-index.json"));

fn page(start: usize, end: usize) -> &'static str {
    &HELP_TEXT[start..end]
}

include!(concat!(env!("OUT_DIR"), "/build-help.rs"));

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn localized_help_keeps_base_and_subcommand_boundaries() {
        for language in ["en", "de"] {
            let (root, base, words) = root_help(language);
            assert!(root[base..].starts_with("\n\n"));
            assert!(root[..base].starts_with("repo - "));
            assert!(words.split(", ").any(|word| word == "graph"));
            let capacity = operation_help("capacity", None, language).expect("capacity help");
            assert_eq!(operation_help("capacity", Some("?"), language), Some(capacity));
            assert!(operation_help("capacity", Some("status"), language)
                .expect("capacity status help")
                .starts_with("repo capacity status - "));
            assert_eq!(operation_help("?", None, language), None);
        }
        assert_ne!(root_help("en").0, root_help("de").0);
    }
}
