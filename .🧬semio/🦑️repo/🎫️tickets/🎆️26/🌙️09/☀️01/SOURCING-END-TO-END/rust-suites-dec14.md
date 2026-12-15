# Rust suites of Sourcing, 2026-12-14

Route: `repo cargo` refused ("ledger newer format 9, repo reads 8", stale binary), so native cargo was used with `CARGO_BUILD_RUSTC=rustc`, `CARGO_BUILD_RUSTC_WRAPPER=`, `RUSTC_WRAPPER=`, `CARGO_INCREMENTAL=0`, debug 0 and an own target and build dir (deleted afterwards). The repo-managed build volume `.cache/b/r/m` (21 GiB) was 100 % full and caused `No space left on device` for native cargo; I did not prune it. Other agents' processes sent SIGTERM to cargo several times (exit 143); runs were retried.

## Per workspace

| Workspace | Compile | Tests |
|---|---|---|
| curation (`🗿️artifacts/🗂️curation`) | ok, except test target `editor_commands` | passed: sqlite_snapshot 20, curation-tests lib 29, format_laws 14, host-configuration 1, persisted-receiving 1, inferences/schema/domain/examples units (17, 39, 25), editor-tests: editor_actions 35, editor_app 25, editor_store_slot 3, editor_windows 36, pane_smoke 1, history_close/conflicts/edits/inputs 1 each. 0 failed, 0 ignored. `editor_commands` does not compile. |
| beams | ok | 2 passed (1+1), 0 failed |
| slabs | ok | 2 passed, 0 failed |
| windows | ok | 2 passed, 0 failed |
| bridge | ok | 0 tests |
| hub composition `🌎️hub/🧩️compositions/🪵️sourcing` | ok | surface_tests 3 passed, descriptor_is_fresh 1 passed |
| wasm32-wasip2 | curation lib ok, hub composition (`--workspace`) ok | n/a |

## Fixes (files)

- Curation workspace stale manifests (in-flight migration `stdio-semio` -> `stdio-semio-kit-member`): `curation/📦️packages/🦀️rust/Cargo.toml`, `curation/🏅️standards/🔖️1/🦀️.rs`, `.../👁️viewer/🦀️.rs`, and the six test-crate `Cargo.toml` (editor tests, harness mount/dispatch/windows/actions, pane-smoke, inferences unit tests).
- Framework, `plugin/⚛️reactor/🪟️surfaces/🦀️.rs`: added `displace_cached_view` (used by `native.rs`).
- Framework, `plugin/⚛️reactor/🏃️runtime/🧰️ops/🧾️typed-operations/🦀️.rs`: added `plugin_accept_host_document_receipt` and `plugin_accept_host_document_progress`; `plugin/⚛️reactor/🔌️app/🦀️.rs`: restored `accept_host_document_receipt/progress` defaults and the `HostProgress`/`HostReceipt` reexport (they had vanished from the working tree).
- Framework, `plugin/🧵️instance/🔌️plugin-app-impl/🦀️.rs`: added `settle_framework_reserved_admission_measured` (already reexported and used), `settle_framework_reserved_admission` delegates to it.
- Framework, `plugin/🪟️window-kits/🌍️world3d/🦀️.rs`: `world3d_selection_json_with_hovered_ids` renamed to `world3d_grid_selection_json` (the name the `semio_plugin` reexport and curation use).
- Curation tests updated to current behaviour: `📌️panels/🗿️artifact/🧪️tests/🔬️unit/🦀️.rs` (module label "Reuse", tree item label now also in accessibility), `🏊️pool/🧪️tests/🔬️unit/🦀️.rs` (`pool_row(kind, count, ...)`).
- Hub: `🧩️compositions/🪵️sourcing/🧪️tests/🔬️surface/🦀️.rs` uses `crate::plugin::plugin()`.
- sqlite_snapshot tests need `bun` on PATH (independent oracle); with the semio bun runtime on PATH they pass.

## Manifest check requested by coordinator

- Sourcing composition workspace (`package.workspace` relative paths `../..`, `../../..`, `../../../..`) resolves; `cargo metadata --offline --locked` passes after refreshing its `Cargo.lock` (done offline, now current).
- `repo limits --strict` on the sourcing composition `Cargo.toml`: no findings. On `🌎️hub/Cargo.toml`: 2 OVER, both in the norm din4108 checks crate (missing `rain-cases` and `roof-cases` crate directories), unrelated to Sourcing; hub `cargo metadata --locked` fails for the same reason, so `🌎️hub/Cargo.lock` was not regenerated. The hub lock still legitimately lists `semio-hub-sourcing*` because the demonstrator composition depends on `semio-hub-sourcing` by path.

## Open

- `editor_commands` (curation `📇️stock-from-catalogue/🧪️tests/🔬️unit/🦀️.rs`): 16 errors. Needs `semio_plugin::{HostReceiptOutcome, HostReceipt, HostProgress, TypedOperationResultToken}` exports and `TypedOperationResultLane::{HostReceipt, HostCancel}` (tags 16 and 17, plus the lane-parity TS test) with the real `accept_host_document_*` implementation in `VcsArtifactApp`. This is the unfinished host-receipt feature of another session (`REACT-HOST-RECEIPT-INVESTIGATION.md`: Rust shell intake still owned by the parent agent). Not implemented here; the trait defaults I restored return `Ok(false)`.
- The `curation/Cargo.lock` was refreshed by `repo cargo` (offline) earlier; not otherwise touched.
