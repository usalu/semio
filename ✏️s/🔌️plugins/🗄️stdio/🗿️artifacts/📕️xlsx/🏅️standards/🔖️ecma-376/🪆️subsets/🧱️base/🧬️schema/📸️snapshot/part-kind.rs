//! 📄️ Package part classification.

/// 📄️ Classifies XML-bearing package parts independently from their relationship role.
pub fn xlsx_part_is_xml(content_type: &str) -> bool {
    let lower_type = content_type.split(';').next().unwrap_or_default().trim().to_ascii_lowercase();
    lower_type.ends_with("+xml") || lower_type.ends_with("/xml") || lower_type.contains("vmldrawing")
}
