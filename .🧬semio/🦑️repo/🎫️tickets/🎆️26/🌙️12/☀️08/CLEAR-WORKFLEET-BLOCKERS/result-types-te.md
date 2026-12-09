# Lane TE: TypeScript errors elsewhere in the program

## Method

`repo typecheck --local --all-errors` runs, increasing scope. The narrow set of lane TC now reports 0 errors elsewhere (the 28 had mostly drifted away by themselves: peers fixed `consent-blocked`, `refuseBuildV1` imports in non-test code). Widening the scope (`resident` tests, `fleet-status`, `fleet-collect`, `sealed`, `snapshot`, `cache-gc`, `tests/graph`, `shared-worktree`, then the whole `library` plus `shared-worktree`) found about 140 more errors and 55 declaration drifts that were hidden because only named files and importers were counted. Every fix below follows the current source; no `any`, no `@ts-ignore`, no compatibility shim.

## Error groups and fixes

| Group | Cause | Fix |
|---|---|---|
| Control flow narrowing lost in a callback | `options.stall` (`false \| {...}`) read inside `onVerdict` | `owned-execution`: hoisted `stallOptions` |
| Optional `variants` | `"variants" in entry` does not remove `undefined` | `prepared/contract`: `entry.variants?.includes` |
| Dead schema field | allocation item has no `namespace` | `nx/graph`: removed the always-true check |
| Missing text key | `artifacts.exact-held-descriptor-lane-cut-required` used, not in `⚡️caching/📖️texts` | added en and de text |
| Wrong schema const | `RustReclaimWait` has no `maximumInformation*`; `InactivePublicationProtocol` has | `🧰️maintenance`: `protocol` reads `InactivePublicationProtocol` |
| Untyped `let` | `execution` implicit any, possibly undefined (also a latent crash on a cancelled bounce) | `checkout-test/client`: typed `OffloadExecutionV1\|undefined`, returns `cancelled` when absent |
| Policy type lacks field | `servingProfiles` in schema const, not in `ImageSlackPolicyV1` | `image-slack`: type extended |
| `Object.freeze` lost contextual typing | implicit any ports | `fleet-collect/real`, `fleet-collect/implementation`: `Object.freeze<Ports>` |
| Widened `ArrayBufferLike` | `Int32Array<ArrayBuffer>` initial value | `replica`: scan state annotated `ArrayBufferLike` |
| Duplicate schema property and definition | `sliceWorkers` twice in `ServiceStatus` (`SliceWorker` and `SliceWorkerStatus`) | `resident/schema`: kept `SliceWorkerStatus`, removed the unused `SliceWorker` |
| Hand-written `.d.mts` behind `.mjs` | `HostStatusV1.sliceWorkers`, `pool.memory()` row, `learned.read(scope,kind,exact)`, `descriptorStampDueV1`, `liveDescriptorsV1`, `standingClaim`, `abandonServiceV1`, `sliceAdmitsV1`, `sliceWorkerCapV1`, `originalWorkV1`, `capturedSliceLaunchV1` and `captured` option, `listProcessesV1` second parameter, `consentBlocked*` re-exports | declarations added to match each `.mjs` |
| Missing declaration file | `inputs/revision/metadata/🟨️.mjs` had no `.d.mts` (TS7016 twice) | created |
| Interface duplicated | `GraphPublicationLeaseV1` declared twice, without `leaseDirectory` in one | `publication` re-exports the `transaction` type |
| Hand-written `.d.mts` incomplete | `coordinates` (40 exports), `data/load`, `script-inputs.fieldAbsentV1`, `assembly` | declarations written; a leading space before `export function assembleGenerationStreamV1` removed |
| Merged test files | duplicate imports in `fixed-images` test, unclosed `for` in `tests/phase` | imports deduped, brace added |
| Policy type literal | `EVENT_SOURCE_POLICY_V1` typed with literal numbers | `tiers`: `EventSourcePolicyV1` type, used by `replica` options |
| Sealed trampoline dead branches | `mode==="promote"` after an early `return` for promote | removed the four dead branches |
| Test fixtures (JSON literal widening against bun's `expect<T>`) | about 40 sites | `expect<unknown>`/`expect<string>`, or typed parameters; real shape fixes in `reservation-shrink` (`grant` is a string id), `slice-orphan`, `grant-growth`, `inode-pressure` (`kind`, `totalBytes`), `journal` (`after` argument), `self-heal` |

## Left alone

- `shared-worktree/🔁️replica/🪤️deletion-guard/🧪️tests/🌪️scenarios.ts` (unreferenced file, modified 2021 minutes ago): tests an unwired feature (`resolveHeldV1`, the `held` event and `report.held` do not exist in `replica`). It needs the integration of the deletion guard in `replica`, owned by the peers rewriting the replica; not a type drift to fix here.

## Final count

Verified clean (0 errors, 0 declaration drifts), each with `--all-errors`:

- `resident`, `fleet-status`, `fleet-collect`, `sealed`, `snapshot`, `tests/graph`, `cache-gc`, `shared-worktree/access` (last full run before the final edits).
- `shared-worktree` as a whole, after all fixes: 7 errors, all in the unwired `deletion-guard/tests/scenarios.ts` (see above), 0 drifts.
- `repo typecheck --local --declarations` over every hand-written `.d.mts`: passed, 0 drifts.

Not re-verified by the compiler after the last edits: the whole-`library` run and the final batch run (`inputs`, `graph`, `source`, `tests`, `caching/graph`, `caching/storage`, `caching/artifacts`, `authorizers`) queued 30 minutes each behind host memory (`not enough free memory`, fleet load 40) and were stopped. Files changed after the last compiler run: `inputs/revision/metadata/🟨️.d.mts` (new), `inputs/data/load/🟨️.d.mts`, `graph/inference/coordinates/🟨️.d.mts`, `graph/inference/script-inputs/🟨️.d.mts`, `generations/assembly/🟨️.d.mts` and `.mjs`, `graph/publication/🟦️.ts`, `tests/phase/🟦️.ts`, `cache-gc/orphan-images/🟦️.ts`, `cache-gc/inode-pressure` test, `tests/graph/native-scope` test, `fixed-images` test, `sealed` verification and self-heal tests. Re-run: `repo typecheck --local --all-errors -- <library>` when the host has memory.

## Follow-up (coordinator request)

- deletion-guard scenarios: `claim who` granted me the folder (no peer claim) and the file is 2144 minutes old, but neither the deletion-guard schema nor the replica event enum contains a `held` event, so the condition to integrate it into `replica` is not met. Left alone; the 7 errors stay.
- Final re-run queued (not cancelled): `repo typecheck --local` on the 13 edited files plus their importers, output in `🗑️generated/te/final.txt`. At the last check it waited for host memory (964 s). Whoever sees it land: errors in it are the remaining ones; the file must be deleted with `🗑️generated/te/` afterwards.
