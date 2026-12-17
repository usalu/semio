//! 🛡️ Staged selection-generation guard for an original retained operation.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SelectionGuard {
    pub generation: u64,
}

impl SelectionGuard {
    pub fn allows(self, current: u64, same_owner: bool) -> bool {
        same_owner && self.generation == current
    }

    pub fn commit<S, R>(self, store: &mut S, same_owner: bool, generation: impl FnOnce(&S) -> u64, apply: impl FnOnce(&mut S) -> R) -> Option<R> {
        if !self.allows(generation(store), same_owner) { return None; }
        Some(apply(store))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guarded_commit_rejects_stale_and_retired_owner() {
        let guard = SelectionGuard { generation: 7 };
        for (generation, owner, expected) in [(7, true, true), (8, true, false), (9, true, false), (7, false, false)] {
            let mut store = (generation, false);
            let result = guard.commit(&mut store, owner, |s| s.0, |s| { s.1 = true; });
            assert_eq!(result.is_some(), expected);
            assert_eq!(store.1, expected);
        }
    }
}
