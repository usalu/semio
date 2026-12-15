# Missing exports that blocked every `repo ./📜️script.ts` command (2026-12-14)

Playgrounds #25 through #27 failed at load time. In each case, a live caller imported an export that its module did not define. The causes were in-flight edits by other agents and the loss from the 06:13 HEAD revert. I waited 15 minutes where an agent was visibly working. After that, I implemented each export from its callers, its tests and its oracles.

| Export | Module | Spec source | Verification (`repo test-file`) |
|---|---|---|---|
| `residentGrantMegabytesV1` | `🏗️build/🌡️host-capacity/🛰️resident-servers` | `📜️script.ts:62`. I added the schema row field `grantMegabytes` and the oracle mode `grant`. | 9/9. A Python oracle check covers the real table and a synthetic table that has `grantMegabytes`. |
| `optionalModuleSpecifiersV1` | `🏗️build/🧮️task-model/🔎️module-references` | The other agent's `🛟️optional.test.ts` and its TypeScript-compiler oracle. It counts `import("x").catch(cb)` where `cb` does not rethrow. A `throw` that sits inside a nested `.catch(...)` does not count as a rethrow. | 2/2, with 2712 expectations covering every source in the build engine closure. |
| `AdmissionTempfailErrorV1`, `TempfailFactsV1`, `recordFinishedUnitsV1`, `finishedUnitsV1`, `isArtifactCompilerTempfailV1` | `🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔁️tempfail` | The spec in `☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/native-build-tempfail-progress.md`. The revert lost these exports. The classifier walks the cause chain and accepts both the typed error and the `native-build.cargo-artifact-build` refusal that carries the evidence. The caching recovery module now re-exports this classifier instead of keeping its own copy. | wasm tempfail 2/2, recovery 12/12, structured 4/4. |

## Still open
- `verifyPreparedDescriptorEmitterV1` is imported by `🎮️playground/📸️prepared` but is missing from the descriptor `🛠️emitter` module (since Dec 13, and absent from every snapshot). It is reached only on the CAD variant with a source cut, so the PDF path does not use it.
- The wasm provider (`🕸️wasm-build/🔌️provider`) lost its contained tempfail retry in the revert. A wasm build classifies the typed tempfail but does not re-run it yet.
- The stale test `🎟️admission/🧪️tests/🔁️tempfail/🟦️.ts` (untracked, 02:56) imports `ADMISSION_BOUNDS_V1`, `cargoArtifactBuildFailureLinesV1` and `retryArtifactCompilerTempfailV1` from the framework tempfail module. That retry logic now lives in the caching `💽️recovery` module.

Scanner used to find these gaps: `missing-exports.py` in this ticket, a static walk of the closure of `📜️script.ts` over named imports.

## Rust compile error in the PDF component (playground #28)
`semio-plugin-document-media` failed with `E0061` at `🗃️document/🗄️document-archive-load/🦀️.rs:383`: `PagedArchiveParent::new(archive.into_pages())` passed one argument where two are required. The live file had a 09:38:39 write built on a stale base. That write had:
- dropped HEAD's paged API: `new_paged(operation, pages, members, require_current_document, history)`, `validate_paged_step`/`validate_donor`, and `note_hydration_work`/`hydration_sequence()`;
- added an unused `hydration_work` counter instead.

Its callers match HEAD: `🔌️plugin-app-impl` calls `new_paged(…, into_pages(), Vec::new(), true, history)` and `🪜️maintenance-ladder` calls `note_hydration_work()`. Nothing references the stale shape. I restored the file to its HEAD blob and kept the stale copy under `🗑️generated/r0114/archive-load.stale-0938.rs`. The other 16 source files of that write batch carry small, coherent diffs against HEAD and were left as they are.

## Tempfail module reconciled with the 11:01 redesign
At 11:01 another agent rewrote `🎟️admission/🔁️tempfail/🟦️.ts` with its own `TempfailFactsV1` and finished-units counter. In that version a tempfail-only wasm run throws a plain `Error` whose cause is the typed evidence, so `AdmissionTempfailErrorV1` is gone and the module no longer exports a classifier. My earlier version of the caching recovery module re-exported `isArtifactCompilerTempfailV1` from that module, and that broke playground #29 at load time. I restored recovery's own local classifier, which accepts a `failed` refusal `native-build.cargo-artifact-build` with the evidence cause. The table rows above for `AdmissionTempfailErrorV1` and the framework classifier are superseded by this. Results with `repo test-file`: recovery 12/12, structured 4/4, wasm tempfail 2/2.

## Orphan ephemeral-write hunks (playground #30)
`semio-plugin-instance-dispatch` failed with `E0026`: `📤️emit/🦀️.rs:144` destructured `Emit { …, ephemeral_writes, … }`. The ingress file `🚪️ingress/🦀️.rs` matched `ArtifactToolPublicationLane::EphemeralWrite`. Both edits come from the same 09:38:39 write. Neither the `Emit` field nor the lane variant exists in the live tree, in HEAD or in any snapshot. These hunks are therefore the consumer half of an ephemeral-write publication lane whose declaration half was never written. I reverted both files to HEAD; the stale copies are under `🗑️generated/r0114/{📤️emit,🚪️ingress}.stale-0938.rs`. To land the lane, add `ArtifactToolPublicationLane::EphemeralWrite` and `Emit.ephemeral_writes` (the `EphemeralWrite` type already exists in `🪟️window/🫧️transient/✍️ephemeral-write`) together with these two consumers.

## Recurring stale writes of `🛤️lanes/🟦️.ts` (playgrounds #32 and #34)
`sceneOverlayLaneWire` is defined in `🎬️scene/🚚️lane-contract/🟦️.ts`. The lanes module `🛤️lanes/🟦️.ts` re-exported it, but an old copy without that re-export was written back twice: once at 12:05 and again at 12:19:54, ten seconds after I restored the HEAD line. The package barrel `🧰️framework/📦️packages/🟦️typescript/🟦️.ts` and the test `🧪️tests/🚚️world3d-scene-lanes` import it through lanes, so each stale write broke the playground at load time. Both consumers now import `sceneOverlayLaneText` and `sceneOverlayLaneWire` directly from `🚚️lane-contract`, where the functions are defined. Whichever version of the lanes file wins, they keep working. Tests: scene lanes 3/3.

The same 12:19:44 batch moved `retryArtifactCompilerTempfailV1`, `AdmissionTempfailErrorV1` and the classifier back into the framework tempfail module, and recovery now imports them from there. That batch is consistent: recovery 14/14 and wasm tempfail 2/2 pass. That batch also has `🛬️materialise` importing `olderCopyVerdictV1` from `🎣️tiers`, which another agent is still writing, as the replica's stale-copy check. It is not on the PDF playground path.
