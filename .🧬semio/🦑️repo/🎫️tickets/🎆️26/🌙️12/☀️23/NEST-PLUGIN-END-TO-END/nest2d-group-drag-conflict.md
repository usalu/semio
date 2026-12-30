# 2D grouped drag conflict handling

A retained group drag now aborts and emits CancelGesture (clearing local transient state and shared held presence) when any grabbed member disappears, conflicts with its authored pose, fails admission, or cannot be projected onto a sheet. The group is never reduced to a surviving subset. Solver-only rows are admitted while absent from the authored document and conflict if a peer publishes the same copy.

Pin-only peer edits remain accepted and the current authored pin is carried into the held row. The existing pin-on-drop option may deliberately pin on release. The final guarded batch still checks all rows atomically at publication.

A neutral fixture and Rust unit test cover a moved peer in a two-copy group, pin-only edits, a solver-only row and a peer-created solver-only collision. An isolated stable-Rust harness ran the actual reconciliation function with typed stand-ins and passed these cases. The command worker cancellation path, Store, solver and UI have not been run end-to-end.
