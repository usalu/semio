//! 🎯️ Small exact-match and uniqueness laws for an authored creation preference.

pub(super) fn matches_preferred_target_v1(app: &str, kind: &str, schema: &str, editor: bool, wanted_app: &str, wanted_kind: &str, wanted_schema: &str) -> bool {
    editor && app == wanted_app && kind == wanted_kind && schema == wanted_schema
}

pub(super) fn unique_preferred_v1<T: Copy>(values: impl IntoIterator<Item = T>, matches: impl Fn(T) -> bool) -> Option<T> {
    let mut result = None;
    for value in values {
        if matches(value) {
            if result.is_some() { return None; }
            result = Some(value);
        }
    }
    result
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
