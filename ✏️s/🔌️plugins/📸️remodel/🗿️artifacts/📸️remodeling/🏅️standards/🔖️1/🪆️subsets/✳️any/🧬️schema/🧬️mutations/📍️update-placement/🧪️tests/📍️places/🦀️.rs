//! 🧪️ `update-placement` fixture — `📍️places`.
//!
//! Source of truth is the committed JSON quintet of the fixture mirror, read at test runtime.
//! `../../../../🧪️tests/📸️mutate-remodeling-1/🥒️.feature` replays the same bytes against this subset's independent Python reference.
//!
//! 🏞️ places an unplaced reconstruction in the world

/// ⚖️ The vector holds the law set its declared outcome selects, its inverse restores the before-document and its committed JSON is canonical.
#[test]
fn holds_its_laws() {
    crate::vectors::assert_case("📍️update-placement", "📍️places");
}

/// ➕️ The inverse rows of this applied vector sum to the negative of its diff.
#[semio_framework_async_macros::async_test]
async fn inverse_diffs_sum_to_the_negative_diff() {
    crate::vectors::assert_inverse_sum("📍️update-placement", "📍️places").await;
}
