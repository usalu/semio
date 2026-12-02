# Native history edits: xlsx Rust gates (2026-11-30)

## Status
IN PROGRESS. Last started run: `🗑️generated/native-history/quick8.log` (quick level). No gate is green yet.

## Root cause of `value.refusal` ("replacement input is not the admitted canonical operation wire")
`ArtifactApp::persisted_operation_wire()` replaces the owners' wire of every document store with `<Mutation as ArtifactPersistedOperation>::install_persisted_receiving`. `XlsxMutation` declared `artifact_persisted_binary_operation!`, which installs only plain binary receiving (no Pack-value comparison, no conflict target). The history-edit replacement comparison then took the paged-encoder path, whose canonical length differs from the OpBinary bytes, and refused. The editor's own `install_original_history_wire` (Pack-value receiving + conflict target) was overwritten. Same family as the PDF fix in `GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/🧪️pdf-lib-failures.md`.

## Changes
- base mutations `🧬️schema/🧬️mutations/🦀️.rs`: removed `artifact_persisted_binary_operation!(XlsxMutation)`.
- base mutations `🎯️history-target/🦀️.rs`: `impl ArtifactPersistedOperation for XlsxMutation` delegating to `install_original_history_wire`.
- strict mutations `🧬️schema/🧬️mutations/🦀️.rs`: `artifact_persisted_pack_value_operation!(XlsxStrictMutation)`.

## Blockers found on the way (not the history refusal)
- The earlier "compile failure" of sqlite_laws/model_laws/mutation_laws/lib test was the host warden cancelling rustc ("suspended for too long"), not a compile error.
- crate `semio-s-artifact-stdio-xlsx-base` exceeded the 262144-byte / 32-file source boundary (measured 271000 bytes, 33 files; the closure counts `include_str!` fixtures). Fixes: inlined clipboard `shift` module into `📋️clipboard/🦀️.rs` (33 -> 32 files); moved the canonical-save helpers and three tests plus their 46 KB fixture out of the lib unit tests into the new integration target `canonical_save_laws` (`xlsx-base/🧪️tests/🔬️canonical-save-laws/🦀️.rs`, `[[test]]` in the base Cargo.toml).
- clipboard integration test compile errors fixed (`reference.as_str()`, temporary lifetime) and a test that pasted `=A1+1` into A1 (circular) now uses `=1+1`.

## Gate results (no green result)
- quick1 exit=1 (source boundary), quick2 exit=1 (boundary 265120 > 262144), quick3 exit=1 (33 files > 32), quick4 exit=1 (270281 bytes), quick5/quick6 exit=137 (SIGKILL by concurrent runs), quick7 exit=1 (clipboard test compile errors, then the `=A1+1` failure; both fixed afterwards), quick8 exit=137 (SIGKILL), quick9 stopped on coordinator request (SIGTERM).
- Full-level gate: not run by me.

## Unverified
- The persisted-wire fix has NOT been observed to turn `history_edits_end_to_end` / `conflict_history_edits_end_to_end` green: no run got past the earlier failures to those tests (quick7 stopped at the clipboard target, which runs first).
- The moved `canonical_save_laws` target and the inlined `shift` module have never compiled; likely issues: missing imports or non-public paths in the new integration test.
- Strict subset change (`artifact_persisted_pack_value_operation!`) is by analogy only.
- Logs are in `🗑️generated/native-history/` (quick*.log); delete when done.
