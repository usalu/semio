# Guest Residency Waiter Regression

The workspace unit suite now includes a_compile_slot_waiter_observes_its_own_cancellation beside concurrent_operations_share_one_compile. The first caller enters a real residency compile slot and waits on a oneshot. A distinct second context is polled while the slot is held, then canceled and must return Cancelled without invoking its compiler. The first completes when released; a third context receives the same Arc, with exactly one compile.

The workspace test has not run. Pinned rustfmt request 20261210T221439933Z-64699-vjlwo2 waited behind the host memory floor and was canceled without a parse verdict. No implementation was changed.
