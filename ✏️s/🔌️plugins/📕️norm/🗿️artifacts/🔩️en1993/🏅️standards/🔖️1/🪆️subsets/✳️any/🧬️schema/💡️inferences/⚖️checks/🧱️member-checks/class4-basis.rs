//! 🧱 Class 4 member rows that use incompletely determined effective properties.

/// 🔎 Identifies the member resistance rows whose effective-section basis is not yet established.
pub fn needs_effective_section(class: u8, id: &str) -> bool {
    class == 4 && ["en1993.6.2.4.n.", "en1993.6.2.5.my.", "en1993.6.2.5.mz.", "en1993.6.2.9.mn.", "en1993.6.2.7.w.", "en1993.6.3.1.nb.", "en1993.6.3.2.mb.", "en1993.6.3.3.inta.", "en1993.6.3.3.intb."].iter().any(|prefix| id.starts_with(prefix))
}

#[cfg(test)]
mod tests {
    use super::needs_effective_section;

    #[test]
    fn neutral_class_four_basis_vectors() {
        for row in include_str!("../🧪️tests/class4-basis.tsv").lines().skip(1) {
            let fields: Vec<_> = row.split('\t').collect();
            assert_eq!(needs_effective_section(fields[0].parse().unwrap(), fields[1]), fields[2] == "true", "{}", fields[1]);
        }
    }
}
