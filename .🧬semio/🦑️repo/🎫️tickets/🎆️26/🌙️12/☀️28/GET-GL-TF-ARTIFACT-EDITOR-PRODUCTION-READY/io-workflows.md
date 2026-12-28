# Document I/O workflows

The picker now validates ordered batch counts, target consistency, data URLs and individual file size before retaining a package. Export refuses absent buffer data or external image URIs and embeds resolved buffer bytes. The language-neutral `io-workflow.gltf` fixture exercises packaging and export with an independent serde_json reader.

The focused repository test-file run timed out at the MCP 300-second deadline. The exact `repo test-rust` run also timed out at the MCP 300-second deadline; no test result was returned. The fixture checks glTF JSON and GLB binary resources with serde_json as an independent reader.


## Package and transfer audit

The package path normalizer rejects traversal. The picker caps each source at 64 MiB and the combined source pick at 256 MiB. ZIP expansion and direct entries now share the 1 GiB and 4096-file package limits; duplicate normalized paths are rejected before any later file overwrites a sidecar. Unpacking and parsing produce a snapshot before publication. Missing sidecars remain unresolved and export refuses them.

WGPU serializes queued imports and user cancellation already calls the app abort. Dispatch or staging-reservation failure now also schedules the declared abort after an earlier file was delivered. Dispatch failure pauses queue draining so deferred cleanup runs before the next import. Other hosts or direct invocations can interleave equal-target batches because the editor keys pending files by app instance without a pick-wide identity; a complete fix requires a host-to-editor pick identity and cancellation contract. ZIP expansion and document parsing remain synchronous in the retained command, with a large expansion budget.

Changed paths, relative to `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any`:

- `✏️editor/🎮️commands/📥️import/🦀️.rs`
- `✏️editor/🎮️commands/📥️import/🧪️tests/🔬️unit/🦀️.rs`
- `✏️editor/🎮️commands/🦀️.rs` (export function)
- `✏️editor/🧪️tests/🧫️fixtures/📂️natural/io-workflow.gltf`
- `🚪️io/🎬️scene-assembly/📦️package/🦀️.rs`
- `🚪️io/🎬️scene-assembly/🧪️tests/🔬️unit/🦀️.rs`

Changed WGPU paths, relative to `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell`:

- `🎯️targets/🧊️wgpu/📥️staging/🖐️pointer/🎨️theme-file-import-and-accessibility/🦀️.rs`
- `🧪️tests/🧪️wgpu-time-travel/📡️reprojection-blur-import-and-context-menu/🦀️.rs`

New focused tests: `a_pick_rejects_inconsistent_counts_and_malformed_data_urls`, `export_refuses_missing_resources_and_embeds_resolved_buffers`, `packaged_resources_survive_gltf_export`, `packages_refuse_ambiguous_normalized_paths_and_too_many_files`, `a_failed_later_file_frees_a_started_document_import`, and `a_failed_later_file_reservation_frees_a_started_document_import`. The combined package/WGPU test-file request also timed out after 300 seconds without a result and was launched before the final reservation regression edit. Number conversion accepts both unsigned integer and float DSL numbers. No source-level type mismatch was found by inspection; compilation remains required.

## Scene creation

Add Empty Node creates and binds a first scene before adding its root when the document has none. Add Scene is exposed in the creation panel and editor commands. The language-neutral `🎮️commands/🧫️fixtures/🎬️.json` fixture and `scene_creation_makes_scene_less_documents_editable` exercise both actions and an independent GLB oracle. Tests were not launched separately while shared builds compile. Changed `✏️editor/🎮️commands/🦀️.rs`, `✏️editor/🎮️commands/🧪️tests/🔬️unit/🦀️.rs`, `✏️editor/🎮️commands/🧫️fixtures/🎬️.json`, `✏️editor/📌️panels/🔍️inspection/🦀️.rs`, and `✏️editor/🦀️.rs`.

## Default scene switching

The scene inspector shows default status and offers a localized action to set any selected scene as the authored default. The existing paged outline enumerates all scenes. `default_scene_can_switch_between_existing_scenes` uses the language-neutral scene fixture to switch 0 → 1 → 0 and checks independent GLB round trips; `scene_inspector_offers_localized_default_action_for_each_other_scene` covers labels and unique action keys. No separate heavyweight tests were started. Additional changed paths are `✏️editor/📌️panels/🔍️inspection/🧪️tests/🔬️unit/🦀️.rs`, plus the previously recorded editor command, fixture, inspector, and action registration files.


## Pick identity audit

There is no shared pick-wide identifier in the callback contract. React `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🎞️media-import/🟦️.ts` dispatches retained arguments plus each file’s name, payload, index/total and chunk metadata; `🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🟦️.ts` calls it without a pick identifier. WGPU `🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/📂️doc-open/🎨️theme-file-import-and-accessibility/🦀️.rs` assigns a local transfer ID but does not put it into callback arguments. Its `importRun` changes per file and is absent on single-chunk files. `🎠️kernel/🎞️media-jobs/🦀️.rs` strips `importRun` as staging envelope metadata when constructing the whole-file callback. The WGPU `🪝️window-actions/⚙️settings-and-dock-persistence/🦀️.rs` file-open effect destructures away `req`; the editor also currently uses a constant request ID.

The editor `✏️editor/🎮️commands/📥️import/🦀️.rs` stores one pending pick per app instance and receives no identity with which to distinguish late files from another same-target pick. A complete fix needs a unique pick ID carried unchanged from both hosts through whole-file callback arguments and scoped abort/cancellation, plus corresponding editor admission and host tests. No source workaround was added.


### Lifecycle assessment

Retained picker arguments already pass unchanged through React and WGPU chunk assembly, but generating an editor token at `gltfOpenFiles` would omit the direct drop/import routes and does not provide scoped host abort. A random ID first seen on a callback cannot distinguish a delayed old first callback from a new pick. A complete contract requires an ordered, owner-scoped pick lifecycle allocated before asynchronous pick/read, with explicit begin and ID-scoped abort/failure, passed by both host entry points and preserved through kernel staging to all complete-file callbacks. It must define authority and retirement on document/app replacement, concurrent or repeated begin, duplicate/late callbacks, and all picker/drop routes. React failure currently rethrows in `importOpenedFilesV1` while cancellation sends an unscoped abort; WGPU `ImportTransfer` owns a local ID but its abort lacks the pick ID. The shared `🎠️kernel/🧪️tests/🧫️fixtures/📤️file-open-import` fixtures and Rust/TypeScript implementations are the cross-language contract point.

This exceeds a bounded use of the existing plumbing: a new shared protocol and coordinated React, WGPU, kernel, editor and other affected consumers are required. No partial source implementation or heavyweight build was started.


### Pick lifecycle staged contract

Added schema `🧰️framework/🔨️modules/🎠️kernel/🧬️schema/📥️pick/🔣️.json` and shared fixture `🧪️tests/🧫️fixtures/📤️file-open-import/pick-lifecycle.json`. `PickLifecycle` in `🎞️media-jobs/🦀️.rs` and `🗄️file-open-import/🟦️.ts` models begin/file/finish/abort with a canonical 19-digit owner sequence, retaining the latest sequence after retirement. The fixture tests both implementations and covers superseded, retired and malformed events. The TypeScript fixture completed with `repo tools exec --light bun`; Ajv 2020 independently validated fixture event shapes against the schema. Rust fixture test `🧪️tests/📤️file-open-import/pick-lifecycle.rs` is authored but has not been run while heavy builds are blocked.

This is an isolated staged contract only; no host or editor uses it yet. Integration must establish the begin barrier before picking/reading: WGPU `queue_host_effects` is synchronous and starts native picker work immediately, while WGPU direct drop separately launches async reads in `🖐️pointer/⌨️keyboard-and-palette/🔁️deferred-menus/🦀️.rs`. React resolves its actor/plugin dispatch after asynchronous selection in `🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🟦️.ts`. Simply dispatching begin after reading allows the previous transfer to land before the newer begin. Both paths need one owner-scoped sequence allocator and an awaited admission barrier at pick/drop initiation, token-preserving staging, and scoped abort/finish before the editor can enforce the lifecycle without breaking direct drops. No runtime partial acceptance was added.

### Staged React and glTF integration

The opt-in React path now reserves an owner-ordered sequence before asynchronous selection, cancels superseded work, admits `importPickBegin` before consuming files, carries `pickSequence` through callbacks and scopes finish/abort. Direct React drops use the same host-effect path. The glTF importer has dormant scoped state helpers and stale/interleaving regression; the final file retires its lifecycle. Begin/finish actions are not advertised, so the end-to-end gate remains off until WGPU picker routing and cross-host validation are complete. Existing unscoped imports remain supported. React helper smoke checks for scoped finish, failure cleanup and owner replacement passed under Bun; the host file parsed under Bun transpilation. Full TypeScript typecheck, Rust tests, and host end-to-end validation have not run.

The staged React and WGPU sequence allocators are independent. Before enabling the gate, verify that a mounted guest owner is bound to exactly one host allocator for its entire lifetime, including remount and migration, or replace them with a shared owner sequence authority. Without that invariant, equal or decreasing sequences from another host could be rejected or incorrectly supersede an active pick. The current schema states owner ordering but does not itself enforce host ownership.

Staged integration paths: kernel `🎞️media-jobs/🦀️.rs`, `🗄️file-open-import/🟦️.ts`, `📦️packages/🟦️typescript/🟦️.ts`, `🧪️tests/📤️file-open-import/{🦀️.rs,🟦️.ts,pick-lifecycle.rs}` (the first existing Rust test is unchanged), plus schema and fixture above; framework facade `🧰️framework/📦️packages/🦀️rust/🦀️.rs`; React `🛠️ShellHelpers/🎞️media-import/🟦️.ts`, `🛠️ShellHelpers/⏪️time-travel/🧪️tests/🧺️list-notices-and-document-load/🟦️.tsx`, `🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🟦️.ts`; glTF `✏️editor/🎮️commands/📥️import/🦀️.rs`, its unit test, and editor `🦀️.rs`. The action registration and cross-host gate remain disabled.


### Renderer ownership and acknowledgement receipts

Standard Vite composition selects one renderer entry in `🧑‍💻dev/🏗️builder/🌐️vite/🖥️renderer.ts`; React boot mounts its own React root in `🐚️Shell/🟦️.tsx`, while each WGPU browser root creates a dedicated frame Worker in `🎯️targets/🧊️wgpu/🌐️browser-host/🟦️.ts:319`, with its own pooled shard client in `🐚️plugin-bridge/🧵️shard-and-actor-calls/🟦️.ts:115`. React constructs its own shard Workers in `🔌️PluginRuntime/🛰️runtime-singletons/🟦️.ts:268`. Native WGPU constructs its own ShellState in `🧊️renderer/🧾️frame-build/🧮️frame-transaction/🦀️.rs:1060`; the native Wasmtime runtime owns one Store per actor in `🔌️plugin/🖥️host/🎭️guest-runtime/🐎️wasmtime-runtime/🦀️.rs:12`. Hub reconnection requires the same target (`actor-lifecycle/🟦️.ts:111`), whose full equality checks `rendererTarget` (`📇️directory/🧬️schema/🔏️document-open/🟦️.ts:313`); a different target retires the mounted child (`actor-lifecycle/🟦️.ts:234`). These support separate allocator lifetimes for standard renderer roots and native guest stores. Arbitrary injected composition factories and hot-reload survival have not been independently proven.

React local-plugin control waits the operation landing derived from a terminal `awaitOperationSettle` receipt. The direct browser-actor path requests observed operation completion, watches its exact reply, and retains the owner lane through the terminal; abort/stall requests cancellation without treating it as completion. The exact action arguments are `importPickBegin`, `importPickFinish`, and `importAbort`, each with `pickSequence`; complete-file callbacks carry the same field. WGPU uses the same strings but its `dispatch_action_for_owner` can return a started retained operation, so the begin barrier is not yet a definitive terminal receipt. React holds the owner lane on a missing/malformed started receipt until owner retirement, reporting an unconfirmed outcome. The gate remains off.

Focused React Vitest `pick-tests.vitest.ts` passed 14 tests, covering scoped finish/abort, sequence protection, owner supersession, delayed begin, missing receipt, and cancellation before terminal or at final file admission. Full host typecheck, Rust compilation and cross-host end-to-end tests remain outstanding.


### Final staged React status

The owner counter survives React module replacement through a per-realm registry. For opted-in imports, the local plugin path waits for exact operation settlement, while the direct actor path requests observed terminal receipts and holds an owner lane through the terminal; an explicit abort requests cancellation but does not count as a terminal. Missing operation identity remains fail-closed until owner retirement. Non-final chunks are staging-only and do not require a whole-file terminal. A final chunk requires terminal confirmation before finish; cancellation at final admission causes scoped abort. GlTF retains a per-instance lifecycle tombstone and rejects stale callbacks without removing the current pick, rechecks after decoding, and retires a pick on its final accepted file. The action registration/gate remains disabled.

Focused source-root React Vitest passed **15/15** after the final helper change. The earlier MCP test-file request timed out; its duplicate incremental typecheck was cancelled because the coordinator already had the same React sources queued. The Rust fixture, shared host compilation, React end-to-end admission/cancellation, WGPU terminal ordering and cross-renderer injected-factory isolation remain unverified. WGPU preview ownership work is documented separately in `wgpu-pick-review.md`.
