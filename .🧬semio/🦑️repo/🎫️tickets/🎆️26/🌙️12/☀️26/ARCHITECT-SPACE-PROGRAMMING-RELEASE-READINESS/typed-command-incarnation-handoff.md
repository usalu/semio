# Typed command incarnation handoff

The eighth frozen `semio-plugin-instance-dispatch` failed E0063 because its original pending typed command did not initialize the required document incarnation. The live handoff now captures the current `child_composition.document_incarnation` immediately before handing the original source to its funded pending owner, and constructs the declared `CapturedDocumentIncarnation`. The existing mounted operation consumes `Some(pending.document_incarnation)`; it does not re-read the live replacement epoch. The existing source law in `🧪️tests/🔬️app-typed-command-full-operation/🧾️source-rejection-anchors-and-host-lane/🦀️.rs` explicitly requires the two new expressions.

A focused source check verified the frozen omission, live original-source capture and transfer into the mounted operation. Receipt `20261228T115157188Z-60690-bscevs` contained no other distinct Rust error. No native compiler was launched.
