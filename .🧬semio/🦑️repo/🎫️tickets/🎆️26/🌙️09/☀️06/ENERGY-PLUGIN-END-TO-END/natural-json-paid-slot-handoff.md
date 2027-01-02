# Paid JSON session output slot

The real generic paid grammar session now offers `slot_handoff_demand()` and `take_output_into(&mut Option<V>, control, effect)`. The demand includes both source and receiving slot metadata, the phase and two units of work. An occupied slot, an insufficient grant or cancellation leaves the completed original value in the session and leaves the caller's slot untouched; only a fully funded move changes the session to published. No new allocation, alternate wallet or source read is introduced. Existing by-value handoff remains available.

The actual `PagedBytes` grammar law now exercises occupied, unfunded, cancelled and successful slot handoff, compares the resulting JSON against the existing language-neutral fixture through `serde_json`, and retires both the session and its original page owner. The test target source closure is 70,912 bytes / 1,076 active lines; both edited Rust files pass tree-sitter syntax in 20270101T053022669Z-57794-tgn9ut. This is authored test coverage only: no native test or typecheck was run while native capacity is constrained.

The handoff is a composable original-value boundary, not a mounted Energy decoder or a typed Energy snapshot projection. A `StepContext` source adapter, native and epJSON projection parity, format fallback and real browser cancellation remain required before routing.
