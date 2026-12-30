# Graph backbone source admission

- The current backbone root declares `replay-ordinary.rs`, which is absent. `member-inbound.rs` exists (7,824 bytes).
- The earlier captured root in `/Users/ueli/.l/3f08/c/a3b9aeb90d53` equals the current root after removing only the new replay module declaration; its sibling module file is absent there as well. This does not establish an extractable previous implementation.
- The store Rust sources contain no other references to the replay module. Repo claim who reports no active claim on either the root or replay module; a claim result does not establish that no writer exists.
- The root was modified recently, consistent with work in progress. No source was changed, no stub or revert was introduced, and no build was started.
- Blocker g1-m15-676 records the missing module. The complete implementation needs to be supplied by its author or recovered from a trustworthy source before Graph can compile.
