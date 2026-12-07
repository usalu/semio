//! 🪦️ Thread teardown of the trace primitives: whether an abandoned owner may still fail loudly. See [`super`].

use super::*;
use std::sync::Once;

thread_local! {
    static THREAD_PANICKED: Cell<bool> = const { Cell::new(false) };
}

static TEARDOWN_HOOK: Once = Once::new();

/// 🪝️ Chains a panic hook that records on the panicking thread that it panicked, so owners that outlive the unwind inside thread-local storage can tell a failed thread from a leaking one. Idempotent; call it when the first owner is born.
pub fn arm_teardown_guard() {
    TEARDOWN_HOOK.call_once(|| {
        let previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            let _ = THREAD_PANICKED.try_with(|panicked| panicked.set(true));
            previous(info);
        }));
    });
}

/// 🪦️ Whether an owner dropped without its terminal close may panic: false while unwinding and on every thread that panicked earlier, because thread-local teardown then drops owners outside the unwind and a second panic there aborts the process and hides the first message.
pub fn abandonment_is_fatal() -> bool {
    if std::thread::panicking() {
        return false;
    }
    arm_teardown_guard();
    !THREAD_PANICKED.try_with(Cell::get).unwrap_or(true)
}

/// 🪦️ Enforces an owner's terminal-empty invariant in `Drop`: panics with `message` unless the owner is terminal or [`abandonment_is_fatal`] is false, in which case the caller deliberately leaks it.
#[track_caller]
pub fn assert_terminal_or_failed(terminal: bool, message: &'static str) {
    if !terminal && abandonment_is_fatal() {
        panic!("{message}");
    }
}
