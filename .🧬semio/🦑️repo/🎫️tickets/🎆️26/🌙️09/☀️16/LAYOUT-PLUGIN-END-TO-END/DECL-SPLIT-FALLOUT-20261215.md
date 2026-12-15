# Decl App Split Fallout (2026-12-15)

Status: the whole plugin framework dependency chain (semio-plugin-job, semio-plugin-decl-surface, semio-plugin-decl-app and everything up to the Layout workspace) compiles with `repo cargo check`. The Layout workspace check now stops only in two crates unrelated to the split (below).

## Checks
- `-p semio-plugin-job -p semio-plugin-decl-surface -p semio-plugin-decl-app` with the root `Cargo.toml`: clean (c2). These three crates live in the root workspace, not the framework manifest.
- Layout workspace check (c3 to c14 in `🗑️generated/claude-1214/`): iterated until the first non-split errors.
- Not run: `--tests` / test targets, `admission-preflight.ts` (no code moved between crates, only imports and restored files; core crate sources untouched).

## Fixes by cause
1. Stale paths to moved items (the core `tool_contract` imports them privately). Callers now import from the owning crate:
   - `ReservedOutcomeKind`, `ReservedJobOutcomes`, `BoundedFaultText`, `ToolOwnerWitness`, `ArtifactToolPublicationLane`, `ArtifactBoundedToolFault`, `ArtifactToolRawInput`, `decode_typed_operation_fault_page`, `TYPED_OPERATION_FAULT_*` -> `semio_plugin_decl_tool_records`
   - `borrowed_report*`, `ArtifactCompletionFault` -> `semio_plugin_decl_tool_records::completion_fault`
   - `admit_reserved_work`, `ArtifactReservedWork`, `ArtifactReservedRequestJob` -> `semio_plugin_decl_reserved_work`
   - `DocumentOriginalRead*` -> `semio_plugin_decl_original_read`
   - `viewer_rejects_action` -> `semio_plugin_decl_viewer_actions`
   - `ArtifactMediaExportRequestRetirement` -> `semio_plugin_decl_media_export_retirement`
   - `media_original_read_capture_demand` -> `semio_plugin_original_job_ownership::media_original_read`
   - `OriginalActionCommandBridge`, `RUNTIME_COMMAND_WIRE_MAXIMUM` re-exported by the `semio-plugin` facade from `semio_plugin_original_job_ownership::original_op_binary_command`
   Files touched: about 25 Rust sources (see git status) plus Cargo.toml deps added to: retained-command full-operation owner (decl-original-read), instance dispatch (decl-original-read), instance (decl-viewer-actions).
2. Stale peer overwrites restored from `.cache/f/lost/` (lost version taken, then new-crate path rewrite applied; current-only content merged back where it existed):
   - `retained-command/full-operation/🦀️.rs` (1797289533686): restored `retain_composed_result`, `admission_generation` placement, `original_read_wake*`, witness ack request handling, park law test.
   - `retained-command/full-operation/📥️emission/🦀️.rs`: no lost copy; added the new fields by hand (`retain_composed_result` taken from `OriginalEmissionInput`).
   - `instance/dispatch/.../typed-command/🦀️.rs` (1797289557490): restored lost version, merged back the current-only `run_bounded_one_shot` / `PendingBoundedEmission` code.
   - `instance/command-routes/.../actions/🦀️.rs` (1797276720822): restored `commit_witness` plumbing through `dispatch_action`, `dispatch_command`, `drive_original_typed_command`.
   - `retained-command/mounted/frontier`, 4 `app-typed-command-full-operation` tests, `publication-retirement-authority` test, `mounted-owned-child/driver` test: restored.
   - Actor `typed-operation/🦀️.rs` (`witness_ack`, `witness_abandon` modules, `EphemeralWrite` lane), `turn-result/🟦️.ts`, and two typed-operation-page fixtures: restored.
   - `instance/typed-operations/.../inline-interaction-and-latest-wins` literal: new fields added by hand (false/None).

## Remaining errors, unrelated to the split
- `semio-s-artifact-layout-original-body` (62 errors): `edge-factory.rs`, `edge-job.rs`, `query-factory.rs` cannot find `LayoutQueryPairAdmission`, `LayoutEdgeExpected`, `LayoutReplayAdmission`, `LayoutOriginalEnvelopeAdmission`, `LayoutOriginalReplayRecipient`. The crate `🦀️.rs` was cut from 1060 to 127 lines and a `pair-admission.rs` exists; the sibling files lack imports. Someone is mid-split of that crate. Not touched.
- `semio-s-artifact-draw-drawing-editor-tool` (2 errors): `ByteReadRange` has no `byte_len` / `read_bytes` (a framework value change, `canvas/transient`). Not touched.
- Other lost versions in `.cache/f/lost` (store native-snapshot pair, Cargo.lock files, native-build ts, publication group members) are peer work outside this chain and were left.

## Caveats
- Other lost files under `retained-command/full-operation/pending` look newer than the lost copies; left as is.
- Leftover files `declaration/job/completion-and-owned-context/original-wake*.rs` and `original-authority-test.rs` look like pre-move copies of code now in decl-original-read; check they are not orphaned.
- Test targets of the chain were not compiled.
