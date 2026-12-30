# Native component funding and close audit

Read-only source audit of the current WIP; no compiler or browser was run.

- Frame transaction 📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/🧾️frame-build/🧮️frame-transaction/🦀️.rs:712 combines selection and preview Result values; its error arm at :717–721 records a generic frame fault, returning Fault and discarding OriginalTurnFailure. The same enum has CloseFailure(OriginalTurnFailure) at :52, used for funded paths at :318 and :415.
- World host ♾️infinite/🌍️world/🎛️host/📥️snapshot-and-input/🦀️.rs:484 discards a with_original_effect ValueError via .ok() and returns pending. It is an older close path, but the new fallible retirement signature can now report the real failure, retaining pending only for Ok(None). Debit any partial retained progress through the existing original-failure convention.
- The surface component close uses a retained loan and ? at 🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🫧️surfaces/🖼️chrome-frame-and-main-window/🦀️.rs:116; the mailbox forwards WorldSurfaceCloseFailure unchanged and OS host :339–347 distinguishes semantic world failures from original failures. The loan is non-nested Result<R, OriginalTurnFailure> per 🧵️job/⏱️context/🦀️.rs:289.
- All searched direct callers of the changed functions handle their new result via ?, expect, or explicit matching; the source audit found no remaining direct boolean type mismatch. This is not a full Rust type check.
