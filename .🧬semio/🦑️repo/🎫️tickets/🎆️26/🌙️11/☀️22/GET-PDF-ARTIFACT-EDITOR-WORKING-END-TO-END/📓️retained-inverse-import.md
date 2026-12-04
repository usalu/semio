# Retained inverse close import

R10 snapshot `3c2ddcdcc4ba` failed because the retained inverse imported `RetainedCloneClose` from the `semio_framework_value` root. The facade exposes that owner through `semio_framework_value::retained_clone`, which re-exports its source contract. The imports in `replacement-draft.rs`, `replacement-original.rs` and `replacement-inverse-draft.rs` now name that canonical module; no lifecycle code changed.

A brace-aware scan of all retained-inverse Rust files found zero stale grouped root imports, and a separate scan found zero direct root-qualified references. The facade chain and referenced owner were checked structurally. No Cargo or compiler was run; fresh actual Stdio compilation is required. The independent successful Space receipt was untouched.
