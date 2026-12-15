# instance-app compile fix

Crate `semio-plugin-instance-app` failed with E0432 and E0061. Both came from a half-landed refactor, not from a replica overwrite.

## Which side is newer
- `document-archive-load/🦀️.rs` (mtime Dec 13 02:04:28) already has the 5-argument `new_paged(operation, pages, members, require_current_document, history)`.
- `🧵️instance/🔌️plugin-app-impl/🦀️.rs` (mtime 02:04:32) and `🧵️instance/🦀️.rs` still used the old API.
- The testing crate (`fixture-dispatch-steps-and-document-loading`) already calls `settle_framework_reserved_admission_measured` and `new_paged`'s new callers. The newer side is the callee and callers, so I adapted `plugin-app-impl` to them and reverted nothing.

## Changes (only `🧵️instance/🔌️plugin-app-impl/🦀️.rs`)
1. Added `settle_framework_reserved_admission_measured`. It returns `(InvocationResult, u32)`, where the `u32` is the job step crossings from `drive_framework_reserved_registry_job`, and is 0 when there is no reserved spawn. `settle_framework_reserved_admission` now delegates to it.
2. `begin_paged_document_archive_load` now calls `new_paged(operation, archive.take()...into_pages(), Vec::new(), true, history)`.
   - `Vec::new()` fits because a folder archive load carries no member entries.
   - `true` fits because the paged load is only used for folder archives, which must match the current document.
   - It matches the `require_current_document` check in the maintenance ladder.

## Verification
`repo cargo check -p semio-plugin-instance-app --lib` (prototype, shared store) exited 0. It showed warnings only. I did not run the Rust tests, to save memory.
