# Document-original and witness-ack stale write 2026-12-15

A peer wrote 101 files from a stale tree between 16:40:25 and 16:41:20. Proof it was not deliberate: untouched consumers still use the wiped symbols (`DocumentOriginal*`, `HostRequestCompletionId`, `witness_ack_request`, `enqueue_witness_ack_request`, `MountedWitnessAckRequest`, the `witness_ack` / `witness_abandon` actor modules) and their module directories still exist. Pre-write copies came from `.cache/f/lost/<ms>-*` (newest older than 1797349225000).

## Restored (method: hunk merge keeping newer lines, or whole pre-write copy where the diff held only stale reversions)
- document-original: `📜️declaration/👷️job/🎯️completion-and-owned-context` (field, require/install/accessor, ready gate), `🧵️retained-command/🔄️full-operation` (park fn and test, wake fields, demand, step, readiness), `⚛️reactor/🎟️context/🌉️call/🎭️exports` (`Event::DocumentOriginalCompleted`), kernel return-json tests (`🔣️.json`, `🧬️.json`, `🦀️.rs`), wgpu `🧾️typed-operations-and-handle/🟦️.ts` (`captureDocumentOriginalCompletion`).
- witness-ack: whole pre-write copies of `full-operation/🦀️.rs`, `🔖️checkpoint-and-work-contract/🦀️.rs`, `🔌️plugin-app-impl/🦀️.rs`.
- actor: `🖼️wire-turn/📬️typed-operation/🦀️.rs` (`witness_abandon`, `witness_ack` modules, `EphemeralWrite` = 16, `CommitWitness` = 17), `🔖️turn-result/🟦️.ts` (MAX 17, lane-16 refusal, witness ack gate), typed-operation-page fixtures `🔣️.json`, `declared-verb-probing/🦀️.rs`.
- `🧵️instance/📄️docs/📥️staging/🧱️components/🦀️.rs`: `ArtifactBoundedToolFault` from `semio_plugin_decl_tool_records`, plus `retire_segmented_download`.
- `OriginalAuthoringEffect` privacy: it is reached through a private glob re-export, so `♻️retirement/🦀️.rs` now names `semio_plugin_decl_tool_records::OriginalAuthoringEffect` (same as the pre-write copy).

## Lane change (coordinator decision): HostCancel
`HostCancel` is newer work referenced by `host-custody.test.ts`, `host-cancellation.test.ts`, `host-cancel.test.ts`, `host-receipt.test.ts`. Pre-write lane table: Artifact 0 .. Diagnostic 15, EphemeralWrite 16 (never a page), CommitWitness 17. `HostCancel` is now 18 (next free):
- Rust enum, `renderer_tag`, `accepts_renderer_tag` in `📬️typed-operation/🦀️.rs`.
- Schema fixture `🧫️fixtures/🔣️.json`: lane `hostCancel` 18; invalid tags 16, 19, 255.
- TS `TYPED_OPERATION_LANE_HOST_CANCEL = 18`, `TYPED_OPERATION_RESULT_LANE_MAX = 18`, exported from both actor wire-turn indexes.
- `declared-verb-probing` arm `"hostCancel"`.
- Test page headers `header[25]` 16/17 -> 18 in the four host tests above (receipt pages ride the same host lane).

## Not restorable here
The TS host-receipt runtime (`hostCancellationAdmissions`, `registerHostCancellation`, `adoptHostDocumentEffect`, `acknowledgeHostDocumentOutcome`, `wgpuCancellationAdmissions`) has no copy in `.cache/f/lost` or the tree, so those four host tests cannot pass until it is rebuilt. `repo test-file` fails in this environment before any test (`Cannot find package 'vite'`; `bun` is not on PATH).

## Also restored in the loop
- `typed-operation-unit/🦀️.rs` (pre-write copy: `semio_plugin_decl_tool_records` imports; `borrowed_report` was never wiped, it lives in decl-app `⚠️fault`).
- Facade `🧰️framework/📦️packages/🦀️rust/🦀️.rs`: `ChildSlotDeclaration` added to both manifest-plugin re-exports (fixes `semio-plugin-builder`).
- Left as is, window diffs that cannot be restored: job construction tests (`cancelled_recovery` target file missing), decl-media segmented-download constants (dependency absent), retained-command-job `advance_checkpoint_batch` (unused).

## Result
`repo cargo --store=shared --configuration=prototype --language=en -- check --manifest-path <layout>/Cargo.toml --workspace`: exit 0, 0 errors (log `claude-1214/cargo-layout-check15.txt`). A `cargo test -p semio-framework-actor typed_operation` was queued behind the capacity ledger (`actor-test.log`) and not finished when this was written.

## Actor test
`cargo test -p semio-framework-actor typed_operation`: 8 pass (including both witness_ack and witness_abandon fixed-frame tests), 1 fails: `typed_operation_diagnostics::tests::operation_diagnostics_original_pages_preserve_ack_custody_and_physical_receipts` ("retained source original authority is closing or transferred", at `📬️typed-operation/🦀️.rs:125`). No other actor file in the 16:40 window differs from its pre-write copy, so this looks like a separate pre-existing fault in the page-source custody path, not a lost piece; not investigated further.

## Follow-up (claude-1214): actor test fixed, TS tests run

### Actor test: 9 pass, 0 fail
`repo cargo ... test -p semio-framework-actor --lib typed_operation` (log `claude-1214/actor-test5.log`). Not a lost piece: the typed-operation file matches every pre-write copy under `.cache/f/lost` apart from the intended HostCancel lane. Two independent faults:
1. Real bug, `📬️typed-operation/🦀️.rs` `TypedOperationResultPage::bytes()`: the `Published(admission, Some(source))` arm used `source.try_authority().expect(..)`, which refuses while the source's authority is closing or handed to the admission. The `Published(_, None)` arm already used the tolerant `original_authority()`. Now `owner.original_authority().or_else(|| admission.original_authority())`, so the page still reads its original bytes during admission handoff.
2. Stale test bound, `⚠️diagnostic/🧪️tests/🦀️.rs`: `ResultPageDelivery::capture_demand().copy_bytes <= 4096`. The demand is 2 x Delivery (2416 B) + Page (2352 B) = 7184 B; the page frame grew with the witness and source-admission states. The production original driver quantum is 16384 (asserted by the sibling test from the fixture, and by every other copy bound in this test), so the bound is now 16384. The 4096 was already in HEAD, so it predates the restore.

### TS tests (`repo test-file`, works now; logs `claude-1214/ts-*.log`)
| test | result |
|---|---|
| `lane-parity.test.ts` (declared-verb-probing) | 1 pass, 0 fail |
| `🔖️turn-result/🧪️tests/🟦️.ts` | 4 pass, 0 fail |
| `host-cancellation.test.ts` | 0 pass, 1 fail (suite): `Export named 'hostCancellationAdmissions' not found` |
| `host-custody.test.ts` | 0 pass, 1 fail (suite): same missing export |
| `host-cancel.test.ts` (wgpu) | 0 pass, 1 fail (suite): `Export named 'wgpuCancellationAdmissions' not found` |
| `host-receipt.test.ts` (wgpu) | 3 pass, 5 fail: `drivers.adoptHostDocumentEffect` / `drivers.retireHostDocumentEffects` are not functions |

### Host-receipt runtime: truly missing
A grep of the whole tree (including `.cache/f/lost`, excluding node_modules/target) for `hostCancellationAdmissions`, `registerHostCancellation`, `adoptHostDocumentEffect`, `acknowledgeHostDocumentOutcome`, `wgpuCancellationAdmissions` hits only the four tests and ticket notes. The earlier partial reconstruction of `hostCancellationAdmissions` in `📬️typed-result/🟦️.ts` (GET-NORM-PLUGIN ticket note) is also gone from the tree. Present: the wire codecs `🎭️actor/🖼️wire-turn/📨️host-receipt/🟦️.ts` (`encodeHostProgress`, `decodeHostProgress`, `encodeHostReceipt`, `encodeHostReceiptAck`).

Design note (what is needed, not implemented):
- `📬️typed-result/🟦️.ts`: export `hostCancellationAdmissions: Map<receiverId, (payload) => boolean>` and `registerHostCancellation(receiver, admit)`. `typedOperationAcknowledgements` acks a lane-18 `HostCancel` page only once the receiver's admit callback returns true, and drops the entry when the receiver retires.
- `🧊️wgpu/🐚️plugin-bridge` turn drivers (`🖼️render-and-turn-drivers/🟦️.ts`): `createTurnDrivers` must return `adoptHostDocumentEffect(receiver, operation, generation, sequence, attempt)` (moves an attributed document effect into the driver's custody, keyed by the five-field token), `acknowledgeHostDocumentOutcome(...)` (settles the WGPU receipt sender only on the exact page ACK), and `retireHostDocumentEffects(receiver)` (drain exactly once per live activation, none after retirement), plus `hostDocumentCancellationSignal`.
- `📥️operation-document-load`: export `wgpuCancellationAdmissions`, the wgpu twin that feeds `hostCancellationAdmissions`.
- The oracle is the four tests plus `host-receipt-lanes-dec14.md` (SOURCING ticket) and `wgpu-download-and-cancellation-audit.md` (GET-NORM ticket). The whole 2026-12-14 host-receipt feature is lost, not just these symbols, so it needs one dedicated rebuild ticket driven by those tests.

## Host-receipt / host-cancellation runtime rebuilt (claude-1214)

Rebuilt from the four surviving tests, the codecs and the lane constants; nothing was recovered, everything below is new code. Result: `host-cancellation` 1 pass, `host-custody` 2 pass, wgpu `host-cancel` 4 pass, wgpu `host-receipt` 8 pass; neighbours `turn-result` 4, `lane-parity` 1, `fault-notices` 17, `typed-download` 6, renderer `host-receipt` 1, `host-outcome` 5 all pass. No cargo was run.

### Shared law (actor wire-turn, one place for both targets)
- `📨️host-receipt/🟦️.ts`: `hostEffectKey` (five-field identity), `HostEffectLedger` (bounded custody: `admit` a cancellation before or after its effect arrives, `adopt`, `claim` single delivery, `signal`, `finish`, `settle`, `retire`; finished entries are evictable, so a late cancellation never reserves a pending slot), and `hostReceiptMatchesV1` (moved here from the renderer; the renderer file re-exports it).
- `🔖️turn-result/🟦️.ts`: `typedOperationAcknowledgements(turn, admissions?)` and `scanTypedOperationPages(effects, admissions?)` acknowledge a lane-18 page only when the receiver's admission returns `true`; `typedOperationPageAnswerV1` is unchanged (policy stays with the caller). `TYPED_OPERATION_LANE_HOST_CANCEL` is now also exported from the `@semio-tech/framework/actor/wire-turn` package entry.

### React renderer
- `📬️typed-result`: `hostCancellationAdmissions`, `registerHostCancellation` (returns the retirement that withdraws only its own admission); the renderer `typedOperationAcknowledgements` passes the map.
- `🚚️handle-turn-drive`: `createSpawnedJobDriver` gains `registerHostCancellation(receiver, actorId)`, `adoptHostDocumentEffect`, `hostDocumentCancellationSignal` (refused after activation retirement), `retireHostDocumentEffects`; `routeHostEffects` takes a `load-operation-document` effect into custody, delivers it once to the unsolicited effects and keeps a cancellation that arrived first. `createTurnPump` gains `acknowledgeHostDocumentOutcome`: delivers the receipt as a shell message, acknowledges only the guest page whose payload matches the exact receipt, settles once, repeats return `true` without sending, retired activation rejects.
- `🧩️module-loader`: registers cancellation when the instance opens, retires it in `destroyApp` and recovery release, exposes `acknowledgeHostDocumentOutcome` and `hostDocumentCancellationSignal` on the handle (types added to `🧷️handle-contract`).

### wgpu
- `📥️operation-document-load`: `wgpuCancellationAdmissions`; `WgpuOperationDocumentLoads` rebuilt on the ledger (`start(.., sequence, attempt)`, `admitCancellation`, `markTerminal`, `cancel`, `retire`).
- `🧾️typed-operations-and-handle`: `WgpuTypedOperationDrive.observe` scans with `wgpuCancellationAdmissions`; `WgpuPluginHandle` gains `adoptHostDocumentEffect`, `takeAttributedDocumentEffect`, `acknowledgeHostDocumentOutcome`, `notifyHostDocumentProgress` (coalesced to the newest value while the actor is busy, never regresses), `retireHostDocumentEffects`, and a `progress` callback on `loadAppDocumentArchive`.
- `🖼️render-and-turn-drivers`: the drain queues `load-operation-document` effects once per identity and wakes the runtime, `takeAttributedDocumentEffect` yields one per call and re-wakes while more wait; the drain's effect loop is now `absorbHostEffects`, shared with the receipt and progress turns.
- `plugin-bridge/🟦️.ts`: `createApp` registers the instance's admission (admit, then adopt), `destroyApp` removes it, `loadAppDocumentArchive(instance, archive, operation, generation, sequence, attempt)` adopts, refuses a pre-cancelled load without calling the archive door, and forwards exact-token progress without awaiting it; `takeAttributedDocumentEffect` and `acknowledgeHostDocumentOutcome` are bridged.

### Typecheck (`repo typecheck --no-importers --language=en`, 14 files)
No error in the new code. Remaining errors in the touched files existed before: `runBesideCommandIngressV1` arity in `handle-turn-drive/🟦️.ts:455`, `client.startJob(actorId, ..)` argument type and `erasableSyntaxOnly` on `WgpuTypedOperationDrive`'s parameter property in the wgpu files, and the lost wgpu download exports (`completeWgpuDownload`, `takeWgpuDownloads`, `subscribeWgpuDownloads`) imported by `🔌️plugin-handle/🟦️.ts`. The last one also fails the wgpu driver harness test "failed instance opening disposes its registered timer owner" (33 pass, 1 fail in `🧪️tests/🟦️.ts`).

### Not done
- Shell consumers: `applyLoadDocumentEffect` does not yet call `hostDocumentCancellationSignal`, send `encodeHostProgress`, or call `acknowledgeHostDocumentOutcome` with the final outcome, and the wgpu Rust bridge does not yet call `takeAttributedDocumentEffect`; the runtime door is complete, the callers are the next ticket.
- The React renderer has no progress door (only wgpu has `notifyHostDocumentProgress`).
- Rust producers (`HostReceipt` page emission, ladder gate in the mounted operation) were not touched.

## Wgpu download exports restored and the typecheck leftovers fixed (claude-1214)

Result: `repo typecheck --no-importers --language=en --local` on the 6 files (handle-turn-drive, typed-operations-and-handle, render-and-turn-drivers, plugin-handle, plugin-bridge, operation-document-load) passes with 0 errors. Tests: wgpu driver harness 34 pass, 0 fail; `host-cancellation` 1, `host-custody` 2, wgpu `host-cancel` 4, wgpu `host-receipt` 8, `turn-result` 4, all pass. No cargo was run.

- Restored in `🧾️typed-operations-and-handle/🟦️.ts` from the newest pre-write copy (`.cache/f/lost/1797273528987-000000-g1-m20`): the download custody block (`completeWgpuDownload`, `takeWgpuDownloads`, `retireWgpuDownloads`), the lane 9/11 download routing inside `WgpuTypedOperationDrive.observe` (now async), the heartbeat `report`, and the `subscribeWgpuDownloads`, `takeWgpuDownloads`, `takeSegmentedDownloadChunk` and `retireSegmentedDownload` members of `WgpuPluginHandle`. All newer changes (host-cancel admissions, host-document door, requested effects) were kept.
- `WgpuTypedOperationDrive`: the parameter property became an explicit `readonly instanceId` field (`erasableSyntaxOnly`).
- `🖼️render-and-turn-drivers/🟦️.ts`: every `drive.observe` caller awaits it, and `settleHostTurns` is async. `client.startJob/stepJob/cancelJob` take the activation lease through a per-job `portFor(activation)`, captured once per job (isolated: the lease taken at admission; inline: the route's current lease).
- `🚚️handle-turn-drive/🟦️.ts`: `runCommandIngress` takes a `wake` and passes it to `runBesideCommandIngressV1`; the command call site wakes with `drainTypedOperations(instanceId)`, which re-arms the standing drain so the holder reaches its ingress boundary.
- Driver harness test fixture: the "failed instance opening disposes its registered timer owner" test builds the plugin handle without the `hostDocument` door that the rebuilt handle now requires; the fixture now supplies a no-op `hostDocument`.

## Wit-bridge arms restored (claude-1214, dev-server34 E0004)

The three E0004 errors in `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🧬️wit-bridge/🪢️bridge/🦀️.rs` came from the same stale write: the bridge had 0 `DocumentOriginal` mentions, and HEAD has none either. The newest copy with the arms is `.cache/f/lost/1796958895362-000137-g1-server/<relpath>` (12 mentions). Only three hunks were merged in; the current file's newer `commit:` field on the `OriginalMediaAck` mapping was kept.
- WIT event to kernel: `W::DocumentOriginalCompleted(payload)` maps to `Event::DocumentOriginalCompleted { req, result: wit_completion_to_kernel(payload.outcome) }`.
- Kernel event to bytes (the line 130 match): `wit::Event::Completed(c) | wit::Event::DocumentOriginalCompleted(c)` use `completion_bytes(&c.outcome)`.
- Kernel effect to WIT effect: 11 arms, `HostRequestCompletionAck` plus the `DocumentOriginal{Open,Poll,Read,Close,Abandon}` and `DocumentOriginalUpload{Open,Poll,Page,Commit,Cancel}` effects. They match the kernel `Effect` and the `effects.wit` records field for field.

`semio-plugin-actor-input-wire` and `semio-plugin-registration` had no compiler errors. Both log `[admission-tempfail] NOT RUN (capacity, retry later) ... not a compile error` (memory wait limit), so they were collateral of the capacity limit. Not touched, not rechecked.

Verification (one cargo at a time):
- `repo cargo ... -- check -p semio-plugin-reactor-wit-bridge`: exit 0, 1 warning (15 min, log `claude-1214/bridge-check1.txt`).
- Same with `--target wasm32-wasip2`: exit 0 (28 min, log `claude-1214/bridge-check2.txt`).
