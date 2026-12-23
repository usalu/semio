# Native progress and cancel for long commands

`R` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine`, `K` = `R/🎯️targets/🧊️wgpu/🧊️renderer/📦️kernel-runtime`. Not compiled yet.

## Cause

1. One request settled the whole operation. `settle_turn` (`K/🏊️kernel-pool/🔄️exchange-and-turn-settling/🦀️.rs`) continued every `MoreWork` turn until the guest was quiet or 30 s passed, and returned only then. Unlike React, the native host had no drain after the call.
2. Nothing was published meanwhile: `take_operation_publications` answered an empty list natively (`R/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🌉️program-bridge-entry/🦀️.rs`), and `invocation_from_frames` ignored `OperationCompleted` and `typed_results`, so a completion's history patch and dirty scope were lost too.
3. The shell awaits `handle_action` inside its own dispatch (`R/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔀️actions/🎬️shell-actions/🎯️dispatch-action/🦀️.rs:333`), so it could neither redraw progress nor take the Cancel of the guest's progress group (`cancelTypedOperation`).

## Affected

Every typed retained command of every plugin that runs longer than a moment. In raster: paint stroke, fill region, fill selection, apply filter, image transform, the six geometry commands, select pixels (wand), mask from selection, flatten, merge, text and shape layers, PNG file import, and the tile store/load of P2.

**Added afterwards, same turn loop:** reserved jobs (undo, redo, checkpoint, copy, paste, interaction verbs): `settle_reserved_jobs` hands over after the slice and the background step runs their job steps. Media export and archive load: their answers (`MediaExportSubmitted`, `MediaExportStatus`, `DocumentArchiveLoad`) hand over like an `Invocation`; their polls and cancels are requests of their own, so they are served between turns.

## Fix

No shell crate, no guest, no wire change.

- `K/🏊️kernel-pool/🛰️background-settle/🦀️.rs` (new): a request whose command is answered and which has run for 50 ms (`INLINE_SETTLE_SLICE`) hands its owed turns to the pool and returns. The pool loop takes one such turn whenever its queue is empty, and one after every request, so a Cancel is served between two turns. What the turns publish waits in a mailbox (256 frames, then `resync`); blob requests are served there. A shorter command never leaves its request.
- A request for an instance that already runs in the background hands over after the slice too; otherwise a surface refresh would settle the whole operation inside itself.
- `OperationCompleted` frames of any settle now go to the mailbox, so short commands stop losing them.
- `serve_guest_blob` is the one implementation of the blob host; the program exchange uses it and no longer depends on the blob folder.
- Program exchange `take_published_operations`; the bridge answers `take_operation_publications` natively with it. The shell's existing per-frame drain applies the scope, the history patch, effects and faults.
- `R/🎯️targets/🧊️wgpu/🏛️host-base`: `set_host_wake` / `wake_host` / `take_host_pump_request`, installed by the native winit app and read by the app runtime, so an idle window redraws and pumps when something was published.

Manifests: the kernel pool gained `semio-framework-blob-folder` and `semio-framework-value`; the program exchange lost `semio-framework-blob-folder`. None of these crates is in the raster `Cargo.lock`.

## Tests

In `🛰️background-settle/🦀️.rs` with `🧫️fixtures/🔣️.json`: a 200-turn command publishes progress that is takeable after each turn; a cancel after 5 turns ends it within 3 and the document is unchanged; a short command does not hand over.

**Limit:** the guest is scripted. The test runs the real folding, mailbox and hand-over rule, not the kernel loop and not a wasm guest: no built guest has a long command that a native test drives. Not proven until the playground shows a progress group and a working Cancel.

## Needs a different mechanism (not built)

- **Archive load from the shell.** The kernel now returns between polls, but these callers await `load_app_document_archive`, which passes no cancel and drops progress (`…/🧳️wasm-program-exchange/🦀️.rs`, `drive_app_document_archive`): `R/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🖐️pointer/🎬️shell-actions/🦀️.rs:143`, `📂️doc-open/🎨️theme-file-import-and-accessibility/🗂️kept-open.rs:109` and `📦️archive.rs:80`, `🪝️window-actions/📎️local-folders/🦀️.rs:115`, `🔀️actions/📨️command-dispatch/📨️dispatch-app-switch/🦀️.rs:416`. Each must run its load detached with `load_app_document_archive_observed` (`…/🌉️program-bridge-entry/🎛️handle-doors.rs:72`), the way `DeferredDocumentLoad` does (`…/🪝️window-actions/⚙️settings-and-dock-persistence/🦀️.rs:83-150`).
- **Media export (native Save)** already runs detached with its own progress counter and cancel (`…/📂️doc-open/🎨️theme-file-import-and-accessibility/💾️save.rs`, cancel at `…/🎯️dispatch-action/🦀️.rs:225`). Only the kernel half was missing.

## Open

- A native test or law that expects a command's full effect in the reply of `handle_action` can now see it in a publication instead, mostly in debug builds. Run the renderer kernel and shell tests.
- A reserved verb that runs past the slice publishes its scope but not its `interactionView`.
- A background operation that stays silent for `run_turn_quiescent_continuations()` turns is dropped, as an inline settle stopped before; its next request resumes it.
- Cancelling a reserved job natively was not traced past the request reaching the guest.

## Compile status (2026-12-23)

`check … blob-native-4`: `semio-renderer-wgpu-host-base`, `-kernel-pool` and `-program-exchange` compile with their test targets. `semio-plugin-extension` compiles.

Fixed on the way, older than this work: the program exchange sent `view_sequence` and `receipt_required` on `Event::SurfaceVisible`, which the kernel event does not have (both sides already so in `HEAD`). Removed from that one caller; `🧰️framework/🔨️modules/🎠️kernel/🧪️tests/🎯️surface-view-receipt.rs` still expects them in the kernel.

`semio-renderer-wgpu-program-bridge` does not compile, so it, `-app-runtime` and `-host-winit` and the changes in them are unchecked. A half-landed transaction feature, also so in `HEAD`, five errors in `R/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu`:
- `🦀️.rs:39` imports `semio_renderer_wgpu_program_exchange::native_transaction`; `🧳️wasm-program-exchange/🎫️transaction.rs` exists but nothing mounts it.
- `🦀️.rs:72` `impl RetainedTransaction for GatewayTransaction` lacks `matches_key` (`🗂️transaction-registry.rs:28`).
- `🎫️transaction.rs:53, 63, 72` call `ProgramBridgeEntry::transaction_turn`, which no file defines.

## The missing transaction wiring

Not dropped by an edit of this session, and `HEAD` never had it. No machine of the 17 read besides g1-m10/13/14/15 mounts `native_transaction` or defines `ProgramBridgeEntry::transaction_turn`; those four neither.

g1-m14 holds an unpublished half (files of 2026-12-22): a newer `🎫️transaction.rs` (`matches_owner`, `close_unadmitted`), a bridge `🦀️.rs` that mounts `📥️transaction-owner.rs` in place of the old `impl`, and a separate gateway refactor (`🔌️gateway-exchange/{🦀️.rs,🌐️browser/🦀️.rs}`, a 17 KB `📖️reads.rs` here 1.9 KB).

Done here: the two transaction changes from g1-m14; mounted `🧳️wasm-program-exchange/🎫️transaction.rs` as `native_transaction`; wrote `transaction_turn` (a delegation). **Not taken:** the gateway refactor. Its owner has to publish it; its bridge `🦀️.rs` must keep the `transaction_owner` mount.

`🌉️program-bridge-entry/🦀️.rs` here lagged the fleet (`document_archive_of_pair`, not yet received). Both changes are merged; the function itself arrives with this replica's incoming queue (13,921 files when checked).

## Build status, after blob-native-5

- Blocked: `semio-renderer-wgpu-app-runtime` and `semio-renderer-wgpu-host-winit`, by g1-m14's unpublished AgentBridge/Shell rework (blocker `g1-m18-723`). My edits in these two crates (`🧠️app-runtime/🦀️.rs`, `🚀️native-winit-app/🦀️.rs`) and the host wake they use are therefore not compiled here.
- Files of that rework: `🔗️AgentBridge/🎯️targets/🧊️wgpu/{📨️wire-and-gateway-messages,🧠️bridge-state-and-dialer}/🦀️.rs` (old on every machine but g1-m14), `🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🚰️frame-pumps/🧭️pumps/🦀️.rs` (same).
- Files taken over from other machines: none for the AgentBridge rework. Earlier: `ProgramBridge/…/🎫️transaction.rs` `matches_owner`/`close_unadmitted` and the `📥️transaction-owner.rs` mount from g1-m14; `document_archive_of_pair` hunks in `🌉️program-bridge-entry/🦀️.rs` from g1-m01.
- Changed outside my own files: added `INFERENCE_DOCUMENT_DEPENDENCY` to the two `semio_framework_manifest_contribution` re-export lines in `🧰️framework/📦️packages/🦀️rust/🦀️.rs` (it broke `semio-plugin-plugin-program`).
- Changed outside my own files: `🌊️flow/🖥️host/⏱️eval-session/🪆️cluster-levels/🦀️.rs` — `level_recorder`, `install_levels`, `unsettle_levels` widened to `pub(in super::super)`, and `id.as_str()` replaced by `id` (unstable `str_as_str`); broke `semio-os-flow-host-session` fleet-wide (same content on g1-server, g1-m14, g1-m17).

## Rust test results (`blob-native-tests-7`, queued 09:43, first cargo run)

| Crate | Result |
| --- | --- |
| `semio-renderer-wgpu-kernel-pool` | 11 passed, 0 failed, including `progress_arrives_while_a_long_command_runs` and `a_cancel_between_two_turns_ends_the_command_and_leaves_the_document` |
| `semio-renderer-wgpu-program-exchange` | 8 passed, 0 failed, including `every_door_serves_the_blob_effects_of_its_turn` (completion with two blob loads; remote edit, binding and surface render with one each) |
| `semio-renderer-wgpu-host-base` | 8 passed, 2 failed: `runtime_assets::tests::{an_explicit_root_wins_and_a_missing_one_is_refused_not_replaced, icons_resolve_after_the_native_install}` (asset root and icons, not the host wake) |
| `semio-renderer-wgpu-program-bridge` | not built: `semio-plugin-runtime-instances` misses `live_cleanup_moved` (the field is on g1-m10 and g1-m14, not here) |
| `app-runtime`, `host-winit` | not built: blocker `g1-m18-723` |

The progress and cancel tests drive `fold_turn` with a fake guest. They do not run the pool thread, a wasm guest or a shell.
