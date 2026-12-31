//! 🧾️ Original archive page allocation failure preserves every physical receipt field.
use semio_framework_value::RetainedCloneProgress;

pub(super) fn allocation_failure(copied_bytes: usize, allocated_bytes: usize) -> RetainedCloneProgress {
    RetainedCloneProgress {
        copied_items: usize::from(copied_bytes != 0 || allocated_bytes != 0),
        copied_bytes,
        retained_capacity_bytes: allocated_bytes,
        ..Default::default()
    }
}

#[cfg(test)]
#[path = "../🧪️tests/🧾️receipt/🦀️.rs"]
mod tests;
