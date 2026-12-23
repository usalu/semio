//! 📇️ Every card kind the Layout editor offers, in catalogue order. A new kind adds one row here and nothing elsewhere.

pub use semio_s_artifact_layout_card as contract;
use semio_s_artifact_layout_card::{entry_of, CardEntry};

static ENTRIES: &[CardEntry] = &[semio_s_artifact_layout_card_shape::ENTRY, semio_s_artifact_layout_card_image::ENTRY, semio_s_artifact_layout_card_text::ENTRY, semio_s_artifact_layout_card_model::ENTRY, semio_s_artifact_layout_card_vector::ENTRY];

/// 🗂️ The rows in catalogue order.
pub fn entries() -> &'static [CardEntry] {
    ENTRIES
}

/// 🔎️ The row of `kind`.
pub fn entry(kind: &str) -> Option<&'static CardEntry> {
    entry_of(ENTRIES, kind)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinds_are_complete_and_unique() {
        for (index, row) in entries().iter().enumerate() {
            contract::laws::check_entry(row);
            assert!(entries()[..index].iter().all(|other| other.descriptor.kind != row.descriptor.kind), "{}", row.descriptor.kind);
        }
    }
}
