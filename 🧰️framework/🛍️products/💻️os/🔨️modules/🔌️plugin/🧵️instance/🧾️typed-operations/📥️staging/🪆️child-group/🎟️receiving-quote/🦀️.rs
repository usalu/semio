//! 🎟️ The receiving quote of one private child publication step.

use semio_framework_value::retained_clone::RetainedCloneGrant;

/// 🎟️ Quotes one child publication step within the live turn and receiving scope setup.
pub(super) fn child_publication_receiving_quote(
    requested: RetainedCloneGrant,
    live: RetainedCloneGrant,
    (scope_items, scope_copy, scope_work): (usize, usize, u64),
    fuel: u64,
) -> (RetainedCloneGrant, u64) {
    let grant = requested.restricted_by(live);
    let quote = RetainedCloneGrant {
        maximum_items: grant.maximum_items.min(live.maximum_items.saturating_sub(scope_items)).min(1),
        maximum_copy_bytes: grant.maximum_copy_bytes.min(live.maximum_copy_bytes.saturating_sub(scope_copy)),
        ..grant
    };
    (quote, fuel.div_ceil(2).min(fuel.saturating_sub(scope_work)))
}
