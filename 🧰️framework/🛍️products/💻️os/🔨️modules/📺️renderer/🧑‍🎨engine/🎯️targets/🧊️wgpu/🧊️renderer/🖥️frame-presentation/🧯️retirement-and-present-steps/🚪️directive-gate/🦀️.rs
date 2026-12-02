//! 🚪️ Keeps the completion owner until the post-pump publication item is available.

pub(super) fn ready(directives: bool, remaining_items: usize) -> bool {
    !directives || remaining_items != 0
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
