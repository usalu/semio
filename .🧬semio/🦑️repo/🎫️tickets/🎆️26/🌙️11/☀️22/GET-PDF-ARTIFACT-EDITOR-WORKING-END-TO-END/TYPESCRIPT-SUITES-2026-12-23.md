# TypeScript suites the PDF editor depends on, 2026-12-23

Run with `repo test-file --language en <path>` (the MCP `test_file` and `typecheck` tools fail here with `exact declared managed workspace generation path required`). No Rust file was edited. Nothing was run with cargo.

E = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine`, O = `🧰️framework/🛍️products/💻️os`.

## Results

| Suite | Before | After |
| --- | --- | --- |
| `E/🧱️elements/📐️Canvas2dHost/🧪️tests/🖱️input-contract` | 36 / 5 fail | 41 pass |
| `E/🧱️elements/🗣️Interpreter/🟦️.tsx` | 258 / 2 fail | 260 pass |
| `O/🧪️tests/📚️worker-law-suites` | 1 fail | 103 pass |
| `O/🧪️tests/🪪️document-backbone-worker-wire` | 4 fail | 11 pass |
| browser actor action handoff | 1 fail | 1 pass |
| `O/🔨️modules/🔌️plugin/🧪️tests/🎭️actor-transport` | 7 fail | 192 pass |
| `O/🧪️tests/📞️app-channel-client`, `🧾️app-channel-codec` | pass | 28, 96 pass |
| `🌎️hub/🧪️tests/🤝️integration` (`HUB_E2E` unset) | 1 fail | 11 pass |
| `E/🧪️tests/⏳️document-load-gate` | 1 fail | pass |
| `E/🧪️tests/🧭️command-funnel` | suite did not load | 18 pass |
| channel-version `parity.test.ts` | | 2 pass |
| commit witness `demand`, `receiver`, `exchange` | | 6, 6, 1 pass |
| lease `🔏️document-execution-target-lease-v1`, mode-windows (2 files), agent replacement guard, document-load wiring, host outcome, shared replacement | | pass |

## Causes and fixes

1. **Escape-cancel laws (3).** The host had no Escape handler. The implementation was lost before commit 776 and is not in git. Rebuilt: `📐️Canvas2dHost/⌨️escape-cancel`, `cancelGesture` and `cancelDraft` in `🗂️layers-session`.
2. **`CameraPublicationScopeContext` (2).** Same loss. Rebuilt the camera publication barrier in `📷️camera-owner`, `🔶️scene`, the shell input funnel (`resetWindowSettings` waits for it) and mode-windows.
3. **Interpreter lane tables (2).** Stale expectations. The overlay-lane schema gives icon-render its lanes and overlay lanes have no manifest entry. The tests now use `ICON_RENDER_SCENE_LANES` and `sceneOverlayLaneWire`.
4. **Channel version.** The pin is 26 (Rust `CHANNEL_VERSION`), but TypeScript still required 25, which was a production bug in the document-open protocol constant. Ran `channel-version generate`, moved the unregistered commit-witness schema and tests by hand, and rederived the descriptor bytes, digests and generation ids of three directory fixtures with `rederive-channel-fixtures.py` (it first proves it reproduces the old values).
5. **Command windows.** The split-instance row expected the old refusal. Split instances are now a feature; the row expects the owner-mismatch refusal.
6. **Actor transport.** `ShardClient.wakeTurn` and the worker's `wakeTurn` handling were missing while schema, vectors and laws existed: restored. A wake for another activation is ignored. `cancelJob` now returns the worker's answer, refuses a malformed one and answers `unavailable` for a gone actor. The wake schema now bounds the generation to u64. Stale fixtures: `PendingEntry` lacked `activationGeneration`, the inbox inventory lacked `wakeTurn`, and the disposal rows did not count the idempotent re-post of `dispose`.
7. **Load gate.** The fake lacked members the effect reads. It also cancelled before the load had started, which now correctly aborts it; the law cancels after the load starts.
8. **Command funnel.** `new URL` under jsdom is not a file URL; the fixture is now imported.
9. **Hub canonical pair.** The fixture is right: Rust `canonical_pair_frontier_is_exact` refuses `lastCommitSeq > headEditOrdinal`. The test's inline rule and count (11) now agree.

## Second round: the whole canvas folder

| Suite | Result | Cause and fix |
| --- | --- | --- |
| `👻️gumball-ghost`, `🧱️gumball-body-overlay` | 4, 5 pass | Ghost export, `onGhost`, pointer ownership and abort on hide were missing: added in `🧭️gumball` and the host. |
| `🧲️local-drag`, `👆️pointer-lane` | 9, 4 pass | The lasso was decimated, a flush after cancel lost the owed frame and the lane dropped old samples: all three are lossless now. |
| `🖱️gesture-sample-lane` | 14 pass | **Judgement call.** Its "latest wins" law (2026-12-09) contradicted the newer lossless law in `👆️pointer-lane` (2026-12-14). The older law was rewritten: 300 stalled samples arrive as batches of 256 and 44. Revert both if "latest wins" is wanted. |
| `🖼️original-cap`, `🔄️scene-cache` | 3, 1 pass | The session had no document-original painting at all. Added: bounded reads (4), cancel on removal, retry on scene sync, `disposeOriginals`, `canvasOriginalImageInfo`. |
| `👆️capture-cancel` | 1 pass | The canvas renderer now ignores a lost capture of an unknown pointer and releases the pointer on `pointerleave`. |
| `🚀️image-startup` | 1 pass | Never ran: these four suites were in no Vitest include list. Registered. |
| `🎞️camera-paint-count` | 3, 4 pass | The fixture `raster-lane.tsv` did not exist: written. |
| input-contract, gumball-dispatch, gumball-body, page-window, text-edit, layer-culling, peer-presence, local-select, path, path-paint, paint, original-port, original-media | all pass | |

The `original-cap` test now passes the port as the 10th constructor argument, because the raster lane took the 8th.

## Channel version

Test literals moved to 26 and registered; hostile "future" vectors moved to 27. Rederived: the gis-map frozen binding digest (and the two fixtures quoting it), the stdio-gis-bootstrap generation id, the compiled-dependencies Pack bytes, and `⚖️scale/🦀️.rs` (no crate depends on it; **not compiled**). The hub oracles that read these fixtures are not reachable through `test-file` and were not run.

`channel-version check` still reports: `1` literals in unrelated vectors, some unregistered literals at 26, `v25-witness-route.test.ts` (it asserts that 25 is refused) and the plugin host component descriptor (needs its Rust describe output). Generated `🧩️component/🔣️.json` descriptors under `✏️s` and `🌎️hub/🧩️compositions` still say 25 and need a plugin build.

## Third round

### Document originals in the app

Who: `Canvas2dHost/📦️original-port`, the worker adapter `ShellHost/🧵️backbone-worker/🖼️canvas-original` and the store worker side came in with checkpoint 0aa757588225 (2026-12-11, 🚩️771), changed in a4148354808d. The host provider and the session painting were never committed. No Rust producer builds a `documentOriginal` layer yet (meant for linked originals of the layout plugin).

What paints today without it: everything that did before. The PDF editor paints page images as `image.src` data URLs, a path that does not use the port. **No content painted before this change stopped painting.**

Fix: `useModeWindows` (the host of editor and viewer windows) provides `CanvasOriginalPortContext`, one worker port per open document (`createDocumentCanvasOriginalPorts`). The adapter refused a third concurrent open as `busy`, which the session would have recorded as a failed original; it now queues opens in order (bound 32).

Proof: `mode-windows/🧪️tests/🖼️original-port` mounts the mode window as the shell does (editor, viewer, and without a document worker), answers the worker wire and asserts `drawImage` of the original at its placement and of a data-URL image in all three. 3/3. Adapter suite 15/15 (it was in no Vitest include list). Not tried in the running app.

### The suites that concern committing edits

| Suite | Wrong side | Cause | Now |
| --- | --- | --- | --- |
| commit-witness `🧺️escrow`, `🛑️control`, `🛑️transport` | test | pages built with lane 16; the witness lane is 17 (`TYPED_OPERATION_LANE_COMMIT_WITNESS`, Rust `Self::CommitWitness => 17`). The tests now use the constant. | 33/33 |
| `operation-completion` | product | `parseBrowserActorOperationCompletionV1` accepted `operationId: "0"` and a fault longer than 4096, both refused by its schema. | 4/4 |
| `✅️catalog-publication` | test | the "valid" descriptor had a string `label`; the schema requires the localized `native`/`reuse` × `en`/`de` label. | 45/45 |
| `pointer-identity` | product | `WasmCanvas` forwarded every pointer while one was held: a foreign `pointerup` ended the drag and a foreign `pointerleave` cancelled it. It now ignores untracked pointers while one is held and passes the pointer id to the session. The suite was in no include list. | see below |

### "Latest wins" against lossless

The newer law is `👆️pointer-lane/🟦️.test.ts`, "a stalled guest receives every captured sample in order" (2026-12-14, 934560b5ec91): 600 moves of one held gesture must all arrive. It contradicts `overflow: "newest"` (2026-12-09, 2dab52f85178) as tested by `gesture-sample-lane` (last changed 2026-12-12, 31ba7e906843).

Backlog: at most one command is in flight and owed moves merge into one batch, so a drag adds one queued command per 256 samples of stall (about 2 s at 120 Hz). It grows only while the guest is slower than that. Zoom and pan are applied locally and reported through a one-in-flight, rate-limited reporter and a debounced camera sync, so they cannot queue. Moves with no press held carry no path: they now owe only the newest sample (`hover: "newest"`, law in `pointer-lane`). Moves of a held gesture stay lossless; presses, releases and commits are untouched.

### Hub oracles

Run directly with bun. Pass: catalog identity roles, compiled dependencies, GIS retained browser, GIS map collaboration contract, generation stage, publication, bootstrap codec capture, GIS map frozen binding (52 checks).

Fail, none on a channel pin, not investigated further:

- document browser actor identity and stdio-gis bootstrap: the source check "document-open authority must retain and revalidate the verified full parent dialect" (`🗺️open-plan-checks:405`).
- opened root: the capability ledger expects 36 codecs / 67 inferences / 3 mutations declared, the sources declare 41 / 70 / 121.
- GIS map proposal approval: the process runner lacks `inferenceCheckpointControl: true`.

Component descriptor regeneration was taken over by the coordinator and not done here.

## Not done or not proven

- `completion` was added by hand to the projection schema and the generated `📜️ui-contract/🟦️.ts` (a first hand edit of the generated file alone was overwritten during a run). The Rust typegen test was not run.
- `ShardClient.wakeTurn` has no production caller yet.
- The guest still answers a cancel with nothing; no path returns a finished job's output through `cancelJob`.
- The World3d camera publisher under the publication scope was not restored, and the reset barrier is not verified in a browser.
- Escape on an idle canvas sends a cancelled `canvasPointerUp` whatever the utility is.
- `wgpu-browser-media` (Playwright Chromium not installed) was not rerun.
- Nothing here was tried in the running app.

## Typecheck

`repo typecheck --local --no-importers` over the same nine folders after the second round: 2 errors in 109 files (25 minutes; 98 errors in other files were not counted, importers were not checked). Both were `completion` missing from the generated input props in mode-windows `draft-query.ts`.

Fixed afterwards in the schema (`🟦️projection/🧬️schema`) and the generated `📜️ui-contract/🟦️.ts`. A rerun over mode-windows alone: passed, 4 files, 0 errors (some generated outputs are older than their inputs and were used as they are).

Third round: the typecheck of panel hosting, original adapter, input ledger, canvas renderer and action handoff found two type errors of mine (the `backboneWorkerRef` port type and a parameter property in the new test); fixed, and panel hosting then passed. The errors it lists under `🎯️action-handoff` (`📤️publication` and `🧾️commit-witness` tests, `📮️requests`, `🎛️command`) are in lines this work did not edit. The edited commit-witness and catalog-publication tests were not typechecked.

Third-round runs: original port 3/3, mode windows 1/1, original adapter 15/15, commit-witness 33/33, operation completion 4/4, catalog publication 45/45, pointer identity 1/1, canvas renderer 10/10, pointer lane 5/5, gesture sample lane 14/14. Some `test-file` runs ended with exit 75 (tooling publication over its memory reservation) and were repeated.


## Fourth round

### The four hub failures
| Check | Wrong side | Cause and fix | Now |
| --- | --- | --- | --- |
| document browser actor identity | test | The dialect check cut the concatenated hub binary source at the first inline `mod tests`, which belongs to another crate (new `readHubBinProductionSource`, used by the open-plan and stdio-GIS bundle checks). `encodingSha256` was still pinned for jco 1.34.0; `codegenPolicy` is 1.39.0 since 4061a9d158ad. Rederived. | pass |
| opened root | test | `📇️native-catalog-surface/🧪️full-roster.json` was older than the stdio artifact definitions (bmp, gif, idml, wav): 35 identities, 33 artifact kinds, ledger declared 41/121/70, registered 35/5/67, implemented 35/118/3. | pass |
| GIS proposal approval | test | The check still read the process runner from the package script; it lives in `🕹️gis-map-process` and `🎮️gis-map-process-support`. The supervisor slice assumed an order of the concatenated runtime modules. "Never uses `ArtifactHandle::submit`" matched the comment that says so. | pass |
| stdio-GIS bootstrap | open | The dialect stage passes. The rest needs an issued script invocation (`repo run os-hub:trusted-stdio-gis-bundle-check`), which waits behind the cargo gate. | not proven |

Rust change needed (not edited, not compiled by me): `🌎️hub/🧩️compositions/🗄️stdio/🔌️plugin/📇️catalog/🧪️tests/🔬️unit/🦀️.rs`, `full_catalog_preserves_definition_codec_and_ledger_counts`: `expected.len()` and the schema-pair count 30 → 35, `artifactKinds` 29 → 33, ledger declared `{codecs: 41, mutations: 121, inferences: 70}`, registered `{35, 5, 67}`, implemented `{35, 118, 3}`. It includes the fixture changed above.

The other hub oracles rerun and pass: open plan, generation stage, publication, compiled dependencies, identity roles, GIS retained browser, GIS map collaboration contract, bootstrap codec capture.

### Rerun of all changed suites
79 files through `repo test-file`. All pass except two ShellHost files that I did not change:
- `⚡️host-effects/🟦️.test.ts` 1 pass, 4 fail: it expects `applyHostEffects` to report completion through a sixth argument and `publishBrowserActorResult` to return `applied`/`unavailable`; the executor takes five arguments and reports nothing. Its fake actor also lacks `retained`.
- `🎛️view-state-effects/🧪️tests/tool-notify.test.ts`: imports `notifyProgramToolChange`, which `view-state-effects/🟦️.ts` does not export.
Both tests expect behaviour the product does not have; neither was implemented here. Three collected files are helpers without a runner (`command-ingress-pages/🟦️.ts`, `🔗️store.ts`, `🪢️wire.ts`); `surface-scene-lanes` runs through `Interpreter/🟦️.tsx` (260 pass).

### Typecheck: pending
The complete typecheck with fresh generated outputs has **not run**. It is queued behind other compiler work in the cargo gate, together with the generation it needs: `🗑️generated/cargo/ts-generate.log` (five `-rs` generate targets), then `🗑️generated/cargo/ts-typecheck.log` (`typecheck-parts.sh`, six parts). `ts-bundle-check.log` (the stdio-GIS bootstrap) is queued too.

Fixed in advance, from the errors of earlier runs in `🌐️browser-bundle/🎯️action-handoff` (the 28 tests there pass; the types are not rechecked): the stale `commit_witness` field in `🎛️command` (neither codec nor Rust has it), the digest input type in `📮️requests`, and the literal and array types in the `operation-start`, `demand` and `exchange` tests.

A history search of mine without a path or limit used 5 GB and disturbed a gated build; it was stopped by the coordinator.

## Fifth round: the two missing behaviours

### Host-effect completion
No newer design had replaced it. `applyHostEffects` now reports `applied` or `unavailable` through a sixth argument and `publishBrowserActorResult` returns it. `applied` means every effect was observed: notice shown, clipboard written, download or print handed over, document loaded, view refresh scheduled. Deferred effects, refusals and failures are `unavailable`. `browserActor.refresh` and `applyHistoryPatch` now return whether they took effect.

Notices in English and German (`⚡️host-effects/🧾️completion`): download finished, cancelled or failed; clipboard copied or failed; print handed to the print dialog or failed. A browser does not tell whether its print dialog was cancelled, and an inline (anchor) download reports only the hand-over. Video and icon renders keep their own outcome notices. The forms print command emits `Effect::ReplayShellCommand` with `os.print-document`, so it takes this path.

**Not delivered to the program.** `downloadMediaExport`, `clipboardWrite` and `replayShellCommand` carry no request id, so no result can reach the guest. It needs a wire change (Rust `Effect`, WIT, TypeScript union): a `req` on those three, answered by a completion event with `done`, `cancelled` or `failed`. Only the host caller receives the result now.

### `notifyProgramToolChange`
Nothing but its test named it. The notification itself existed in `handleSetActiveToolAction`, without the safeguards. The function now holds them (exact window, reply dropped after owner retirement, a reply that sets the tool again is refused after its other effects) and the funnel uses it. A failing program is now a `dispatch-failed` refusal instead of being swallowed. Tool changes written by the agent shell-state port and by layout changes still notify no program.

Suites: host-effects 5, tool-notify 4, completion 3, export effects 3, agent replacement guard 5, command funnel 18, load gate 40, mode windows 1, load wiring 1, host outcome 5: all pass. `⚡️host-effects/🟦️.test.ts` changed only by giving its fake actor the newer `retained.actions.watchClaimedDownload`. Typecheck of these folders is part of the queued `ts-typecheck`.

The Rust fixture-count change is **not applied**: it waits for the launch agent to report the editor as served, which I have not been told.

## Sixth round: the six browser plugin host failures
All three causes are production code; no test was changed. Because of the framework hold nothing is applied: `HOST-SUITES/host-suites.patch`, tested by preloading the proposed files (`HOST-SUITES/preview.ts`) under the pinned bun, not through `repo test-file`, and not typechecked.

| Test | Cause | Patched |
| --- | --- | --- |
| `fault-notices` ×4 | A fault page was not settled when accepted: `accept` ignored fault pages, so waiters stayed open; a throwing page made `consumeTypedOperationEffects` skip later pages of the batch; a parked fault dropped at close never settled its operation. | pass |
| `effect-handoff` ×1 | `settlePluginTurn` had no seam to hand job effects over before patch acceptance, so a failing patch dropped `spawn-job`/`cancel-job`. Seam added and wired at the three direct calls in `handle-turn-drive` (reserved tool jobs excluded). Calls in `module-loader` and `settleAcknowledgedPluginTurns` are not wired. | pass |
| `surface-view-receipts` 1 fail + 1 load error (3 tests) | Public `actor/wire-turn` did not re-export the decoder; the host had no `observeActorSurfaceViews` and `coerceTurnResult` dropped `surfaceViewReceipt`. | 2 pass, 1 fail |

Still failing: "actual visible batch reserves panels". It needs a `viewSequence` on every `surface-visible` event; `events.wit` has none and no guest emits a receipt, so this is a WIT and Rust change. Nothing in the app creates `SurfaceViewReceipts` yet.

Patch files also touched by `IMPORT-LANE`: `🧵️turn-dispatch/🟦️.ts`, `🚚️handle-turn-drive/🟦️.ts`, `📬️typed-result/🟦️.ts`. Not touched by it: `🔁️turn-settle/🟦️.ts`, `🪝️wire-codec/🟦️.ts`, `actor/wire-turn` public entry.

## Seventh round: the approved host fixes (replaces the sixth round's patch)
`host-suites.patch` is gone. Nothing is applied. Tests ran with pinned bun on the proposed files (`HOST-SUITES/preview.ts` over scratch copies), not through `repo test-file`; nothing is typechecked.

**`HOST-SUITES/host-fault-effect.patch`** (lands first)
- Job effects: one shared place, `🧵️turn-dispatch/actor-jobs.ts`, applied where every turn enters the host (submitted, lifecycle, UI acknowledgement), so settlement, `module-loader`, the acknowledged-turn path and a failing command loop can no longer drop them. `cancel-job` and isolated `spawn-job` leave the turn at once. A reserved tool job stays for the command lane to commit inline; a drive queued behind that lane does it only if nothing did. Instances register after a successful open; a failed open disposes the actor.
- Faults: accept settles superseded (`interactive-job.stale`) faults and parks or publishes pages other calls own; an owner's own refusal stays with the consumer (accepting every owned fault broke the natural-source password retry). Each operation waiter is settled once, each page published once, also when the call closes during accept; a second owned fault is parked instead of skipped. One case has no waiter settlement, as before: the fault the consumer throws, which rejects the call itself.
- `effect-handoff.test.ts` now registers a job owner instead of passing a twelfth argument. New: `job-handoff.test.ts` (5) and two cases in `fault-notices.test.ts`. Without the dispatch change 3 job tests and `effect-handoff` fail; without the router change 6 fault tests fail.
- Result: every suite in the five host folders passes (surface view excepted).

**With `IMPORT-LANE`:** `import-lane.patch` does **not** apply on top (3 hunks: imports and one scheduler line). The sixth round said it did; that check tested each patch alone. `HOST-SUITES/import-lane.after-host-fault-effect.patch` is the refreshed copy. With both, its 23 new tests and all suites above pass; no difference in results.

**Not covered:** the wgpu plugin bridge is a separate host with its own drive; it also takes job effects only after a settle succeeds. Not changed.

**`HOST-SUITES/host-surface-view.patch`** (not to land). 2 of 3 receipt tests and `wire-codec/surface-view.test.ts` pass with it. A complete version needs: `view-sequence` on `surface-visible-event` and a receipt field on the turn result in WIT, the reactor emitting receipts, host sequence allocation and reservation, a UI consumer, then every plugin rebuilt and described. No ticket document or design found names a consumer (searched ticket markdown up to 200 kB and the sources). Proposal: remove `🚪️lifetime/🎯️surface-view` (Rust, TypeScript, fixture, package entry), `🎠️kernel/🧪️tests/🎯️surface-view-receipt.rs` (it sets a turn field no source declares), `surface-view-receipts.ts` and its test, `wire-codec/surface-view.test.ts`, and the `surfaceViewReceipt` line in the shard worker's quiet check.

**Typecheck:** the tooling checks tree paths only, so after landing: `sh T/gate-run.sh ts-typecheck-host sh T/HOST-SUITES/typecheck-host.sh`.

## Eighth round: receipts removal and the wgpu job gap
**`HOST-SUITES/remove-surface-view.patch`** (replaces `host-surface-view.patch`, which is gone): deletes the TypeScript receipt codec and its package entry, `surface-view-receipts.ts` with its test, `wire-codec/surface-view.test.ts` and the `surfaceViewReceipt` line of the shard worker's quiet check. No use in the wgpu shell or the hub. Applies; no suite run needed beyond the deleted ones.
Left for the next change that re-describes plugins (Rust and its data; no WIT and no channel version involved): `🎭️actor/🚪️lifetime/🎯️surface-view/{🦀️.rs,🔣️.json,🧬️.json}` and `🎠️kernel/🧪️tests/🎯️surface-view-receipt.rs`. I found no path that compiles either Rust file.

**`HOST-SUITES/host-wgpu-jobs.patch`**: job effects are taken in `submitActorWork`, where every wgpu turn, lifecycle answer and acknowledgement answer enters (`🧵️shard-and-actor-calls/job-arrivals.ts`); a drain queued behind the current call drives what that call left. `job-arrivals.test.ts` 3 pass, 2 of them fail without the arrival call. Other wgpu plugin-bridge suites unchanged: `🧾️job-ledger-bridge` and `assets.test.ts` fail the same with and without it. No Rust changed.

**wgpu fault handling: a larger gap, not fixed.** `scanTypedOperationPages` collects fault pages into `faults`, and nothing in the bridge reads them. A guest refusal is acknowledged and dropped: no notice, no rejected call, no settled operation. It needs its own design (the bridge has no typed-operation router apart from downloads).

## Ninth round: wgpu faults and the two bridge suites
**Landing order:** `host-fault-effect`, `host-wgpu-jobs`, `remove-surface-view`, `host-wgpu-faults`, `host-bridge-suites`. Nothing is applied.

**Verification** is now on an APFS clone of the tree with the patches applied by `git apply` (no preload). All five plus the large-files A (`small-fuel`, `import-safety`, `view-only-pdf`) and B (`receipt-race`, `import-lane`) apply in either order (A and B after mine, or after `host-fault-effect`); 28 test files, 188 pass, 0 fail. Not typechecked.

**Correction to round eight:** "the other bridge suites are unchanged" was wrong. The extraction tests read source files from disk, so the preload never showed them the patch; `host-wgpu-jobs` broke one. Its test ports are fixed in that patch.

**wgpu faults (`host-wgpu-faults`).** Design: no second rule set. The bridge feeds its typed pages to the React host's `TypedOperationRouter` and `consumeTypedOperationEffects`. A command's drive owns a call (its refusal rejects the command as a `SemioFaultError`, which the shell already turns into the app's notice); every other drive observes (refusals are parked for the owner or published); a later owned refusal stays with the router. One fixture, `🔔️typed-operation-fault-routing.json` (6 scenarios), drives both hosts. A thrown owned refusal settles by rejecting its call, as in React.

**Needs Rust (not done, no channel version change):**
1. A refusal no call waits for is published as `code: message` plus a structured `refusal`. The shell reads only the string, so an app's own English/German notice is not chosen for it (framework history refusals are). Needed: `OperationPublication.refusal` in `🌉️ProgramBridge/…/📡️operation-publications`, and the frame pump recording it with the app's `faultNotices` before `note_dispatch_fault`.
2. Nothing installs `installSpawnedJobLedgerBridge`, and the renderer has no door for its events, so the wgpu task list shows no plugin jobs.

**The two failing suites (`host-bridge-suites`).** `assets.test.ts`: the bridge registered the plugin manifest without the descriptor's `assets`, so package fonts never reached `instance-open`. `job-ledger-bridge`: `cancelIsolatedJobByLedgerKey` did not exist, and the shared job drive never stated job events or waited out a deferred start. Both are fixed in the product.

## Tenth round: the two Rust parts (uncompiled)
Both apply alone, on the five approved patches, and on `🖥️wgpu-device-layout-seed.py`. **They share no file with the seed script.** Its files: `⚓️dock/⌨️keyboard-and-palette`, `…/🎯️dispatch-action/🪟️layouts`, `🚶️session/🧩️session-and-topology`, `🛰️Dock/…/🧱️dock-types-and-window-state`, the `focus-window-of-kind` test.

**`HOST-SUITES/wgpu-rust-refusal-notice.patch`:** `OperationPublication.refusal` is decoded; the frame pump tells it with the session app's `faultNotices`; an undeclared code reads React's "The input could not be delivered." and any publication that would show its raw string reads "The action could not be completed." (both in German too). It goes through `show_transient_notice`, so the existing polite `shell.notice` accessibility status carries it. Two laws over the shared fault-notices corpus.

**`HOST-SUITES/wgpu-rust-job-tasks.patch`** (needs `host-bridge-suites` for the drive's events): `JobEvent`, its strict decoder and `JobLedger::apply` move with the ledger into `💼️spawned-job-ledger/📒️facts`, compiled by the shard natively and by `host-base` for wasm; `semioWgpuApplySpawnedJobEvent` feeds it and a row's Cancel calls `semioCancelSpawnedJob`; the frame Worker installs the bridge; the Task Manager lists the ledger on wasm too. The orphaned `spawned-job-event-replay` test is declared as a test target. Progress, completion and failure follow the React rows: steps, cancelling, gone when finished. A waiting job is recorded but, as in React, not shown.

**Size limits:** shard 209,701 of 262,144 bytes and 2805 of 4000 lines, 12 of 32 files (the split moves code within the crate and adds about 3 KB); program-bridge 185 KB; shell prefs 171 KB; frame pumps 88 KB. None of the four crates above 97 % is touched.

**Also seen:** `🌉️ProgramBridge/…/📡️operation-publications/🦀️.rs` is compiled by nothing; the live parser is in `📡️js-calls-and-operation-publications`.

**Compile and test:** superseded by the `rs-*` commands in `LANDING-ALL.md`, which use the root workspace (`--manifest-path Cargo.toml`); these packages do not belong to the framework workspace.

## Eleventh round: rehearsal corrections
`rs-*` commands: accepted as corrected in `LANDING-ALL.md` (root workspace).

`host-wgpu-faults`: the rehearsal found a real defect in my patch, so it is fixed in the product, not only in the test. `observe()` again records each turn and its acknowledgements before its first `await`, so two overlapping calls cannot acknowledge a page twice and `🗞️wgpu-typed-operation-reply` needs no change. `HOST-SUITES/` and `LANDING-ALL/host-wgpu-faults.landing.patch` are the same new file. On a clone: extraction suite 34, fault routing 6, host cancel 5, job arrivals 3, job ledger bridge 2, all pass; the reply suite keeps the one failure it has without any patch. All 36 steps of `land.py`'s order apply on copies.
