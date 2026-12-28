//! ♻️ What one half of an edit computed and the other half takes: a diff and its inverse run the same computation on the
//! same base. The store holds a [`MutationStep`] around the two calls, so a result nobody asked for twice, as in a replay
//! that needs the diff alone, is released when that step ends and never waits for a later edit.

use std::any::Any;
use std::cell::RefCell;

thread_local! {
    static HELD: RefCell<Option<Box<dyn Any>>> = const { RefCell::new(None) };
}

/// 🧹️ Releases what the running step holds when it ends, however it ends.
#[must_use = "the step releases its held result when this is dropped"]
pub struct MutationStep(());

impl Drop for MutationStep {
    fn drop(&mut self) {
        drop(take_held());
    }
}

/// 👣️ Opens the step around the diff and inverse of one operation.
pub fn mutation_step() -> MutationStep {
    MutationStep(())
}

/// 📥️ Holds one result for the other half of the running step; an earlier one is released.
pub fn hold_for_step(result: Box<dyn Any>) {
    drop(HELD.with_borrow_mut(|held| held.replace(result)));
}

/// 📤️ Takes the held result, leaving none.
pub fn take_held() -> Option<Box<dyn Any>> {
    HELD.with_borrow_mut(Option::take)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::rc::Rc;

    struct Result(Rc<Cell<usize>>);
    impl Drop for Result {
        fn drop(&mut self) {
            self.0.set(self.0.get() - 1);
        }
    }

    /// 🔁️ A replay of twenty fills keeps at most one result alive, and none afterwards, whether or not the second half asks.
    #[test]
    fn twenty_replayed_steps_keep_at_most_one_result_and_none_afterwards() {
        let alive = Rc::new(Cell::new(0));
        for step in 0..20 {
            let _step = mutation_step();
            alive.set(alive.get() + 1);
            hold_for_step(Box::new(Result(alive.clone())));
            assert_eq!(alive.get(), 1);
            if step % 2 == 0 {
                drop(take_held());
                assert_eq!(alive.get(), 0);
            }
        }
        assert_eq!(alive.get(), 0);
        assert!(take_held().is_none());
    }
}
