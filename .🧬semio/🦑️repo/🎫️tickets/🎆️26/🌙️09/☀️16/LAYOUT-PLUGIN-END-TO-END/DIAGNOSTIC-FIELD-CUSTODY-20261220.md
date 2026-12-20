# Diagnostic Field Custody

Prototype `wTD4i3H` showed that the authored diagnostic draft expected two retained-field methods absent from the current field owner. The current owner has a paid close-start operation and its cursor's terminal state requires actual closure, including a freshly created embedded field. The draft's old pristine-drop assumption therefore does not match the live custody contract.

The diagnostic now calls `begin_close_paid` on the real field and quotes the two flags actually changed in that turn (field close and diagnostic target-close state). Its unstarted predicate accepts only fields that already report their actual terminal empty state; it no longer assumes an unclosed cursor is pristine. The existing diagnostic fixture test now explicitly closes fresh embedded fields through the same funded path, and continues to exercise cancellation cuts.

Rustfmt parsed both changed Rust files. `repo limits --strict` reports nothing near or over for the diagnostic manifest. Native tests have not run against this live source; no Cargo build was started by this repair.
