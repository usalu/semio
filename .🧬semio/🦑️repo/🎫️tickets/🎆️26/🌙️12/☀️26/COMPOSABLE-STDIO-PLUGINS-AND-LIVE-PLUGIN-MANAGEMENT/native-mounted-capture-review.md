# Managed native mounted capture review

`🌎️hub/🧪️tests/🔄️catalog-live/🧊️native/🟦️.ts:23–25` requires the evidence prefix at the beginning of a stdout line. The child is an ignored Rust libtest run with `--nocapture` (101–103), and libtest can print `test <name> ... ` before the test's `println!`, putting the evidence prefix later on that same line. Verify actual protected-child output; emitting an initial newline before the evidence and covering realistic libtest framing makes the contract robust. This is a source-based risk, not a completed managed reproduction.

The Rust fixture stringifies PID and offer, and its action argument type matches `ActionDescriptor`. Its evidence `generation` is the action operation ID rather than an actor identity; the Rust law separately asserts `same_native_identity` across reload and cancellation and that assertion is the actual owner witness.

Read-only inspection; no product edits or managed build.
