//! 🧪️ Links the vector renderer into the isolated Layout card-host verification.

use semio_s_artifact_layout_card::CardEntry;

pub fn entry(kind: &str) -> Option<&'static CardEntry> {
    (kind == "vector").then_some(&semio_s_artifact_layout_card_vector::ENTRY)
}
