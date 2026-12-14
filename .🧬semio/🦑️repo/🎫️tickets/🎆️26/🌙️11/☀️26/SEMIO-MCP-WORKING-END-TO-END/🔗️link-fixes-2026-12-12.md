# Link fixes 2026-12-12

Paths relative to `🧰️framework/`. Originals of every overwritten file: `🗑️generated/link-backup/<same path>` in this ticket folder. Verification: bun import of the importer and `bun test` of the nearby tests.

## 1. relocateIdleHomeLanesV1 (`⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧩️image/🟦️.ts`)
- Source: none anywhere (disk, index, HEAD, HEAD^, snapshot, all backups, history). The importers (`📍️placement/🔌️real`, `📍️placement/🧪️tests`) and the policy, schema, oracle and fixtures were present; only the image-side functions were lost. Implemented.
- Added `laneAsidePathV1` (aside dir `<root>/<lanes>/.relayout-<id>`, the dir the relayout-leftovers collector reads), `resumeLaneRelayoutV1`, `relocateIdleHomeLanesV1` and the types `LaneRelayoutOptionsV1` and `LaneRelayoutOutcomeV1`. `ensureLaneImageV1` is now a wrapper that first resumes an interrupted move (pending move refuses with detail `relayout-space`) and then runs the old body, renamed `ensureLaneImageCoreV1`.
- Verification: `📍️placement/🔌️real` imports. `🧩️image/🧪️tests` 26 pass. `📍️placement/🧪️tests` 10 of 12 pass, including all relocation, resume and aside tests. Two pre-existing failures unrelated to links, both other lost parts of the same placement feature: "a new lane is born cut to the host room" (`ensureLaneImageV1` still lacks the `laneBirthCapacityV1` cut) and "state outside the checkout" (`laneImagePortsV1` finds no shard rule without a `.cache` path). Note that `🔌️real` calls `ensureLaneImageV1` with a 6th argument (`projectedBytes`) that the signature does not take, a type-only gap.

## 2. traceOptionalPublicationV1 (`🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/💾️storage/🟨️.mjs`)
- Source: none (only the new test `🧭️trace/🟦️.ts` in HEAD). Implemented: appends closed rows `{version,at,pid,outcome,reason?,leaves,first,peakBytes,retainedDeltaBytes,availableBytes,usedBytes,pendingBytes}` to `optional-trace.jsonl` beside the store, rotates to `.1` past 1 MiB, never throws. Wired into `withBuildGraphOptionalPublicationsV1` (every decline and the publish). Disk content (newer than HEAD) was kept.
- Verification: `🧭️trace/🟦️.ts` 2 pass.

## 3. sliceUnmeasuredShareV1 (`🏗️build/🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🧱️limit/🟨️.mjs` and `.d.mts`)
- Source: index and HEAD^ (has `Share`, `ShrinkKeep`, `Booking`); the 04:43 snapshot has the newest `sliceShrinkKeepV1` (cap, elapsed and prelude arguments, required by `🧪️tests/🔒️shrink-keep`). Disk had a bad merge (`Share` renamed to a second `sliceUnmeasuredBookingV1`, duplicate export, no `ShrinkKeep`).
- Merged: `.mjs` = snapshot content plus the unique `sliceUnmeasuredBookingV1` block of the index; `.d.mts` = index with the extended `sliceShrinkKeepV1` input type.
- Verification: slice-pool imports. `🧪️tests/📐️unmeasured-share` and `🧪️tests/🔒️shrink-keep` 8 pass.

## 4. `'🔨️modules/🏃️process'` from `🏭️walk-farm/👷️child/🟨️.mjs`
- No defect. The child is an executable: importing it runs its main with `process.argv[3]` taken as the deriver module path, and the scan's argv made it `import()` the directory `🧰️framework/🔨️modules/🏃️process`. The file has no such import and its static graph resolves. No change.

## 5. inheritedPartitionValidV1 (`🏗️build/🏛️sealed/🚦️trampoline/🟦️.ts`)
- Source: index and HEAD^ (coherent newer version with the export and the pin-root handling; disk equalled the older HEAD content, nothing newer on disk). Restored from the index.
- Verification: `🏛️sealed/🪟️isolated/🟦️.ts` imports. `🧪️tests/custody.test.ts` 1 pass.

## 6. requireRetainedBrowserModelV1 (`🛍️products/💻️os/🔨️modules/🔌️plugin/📦️model/👓️reading/🟦️.ts`)
- Source: none (the importer `🏁️host` and the test exist only in HEAD). Implemented `withRetainedBrowserModelV1`, `requireRetainedBrowserModelV1`, the `browserModels` registry and the type `RetainedBrowserModelV1`, to the contract of `🧪️tests/retained-browser.test.ts` (selected plan, target and receipt package, source evidence bound to receipt and live checkout bytes, recheck after borrow, Original invocation and control refinement, token dies with the body).
- Verification: reading module imports, `retained-browser.test.ts` 1 pass (21 expects).

## 7. requirePreparedPrototypeComponentV1 (`🏗️build/🧩️driver-stages/📸️plan/✅️held/🟦️.ts`)
- No change needed. No version of `held` ever defined it. The importer `🧩️driver-stages/🟦️.ts` (index, HEAD^, snapshot, forward-backup) used it, but the disk copy (rewritten 18:13, equal to HEAD) no longer imports it, so the link is gone. `driver-stages/🟦️.ts` imports cleanly. Caution: the index and HEAD^ copy of that importer still wants the missing export.

## 8. hostGuestContractRowsIdentityV1 (`🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🤝️host-guest-contract/🟦️.ts`)
- Source: none (importer `🏁️host` is new in HEAD, and it also needed `hostGuestContractRowsV1`). Implemented `hostGuestContractRowsV1` (rows ordered by NUL-joined bytes), `hostGuestContractRowsIdentityV1`, and `hostGuestContractIdentityV1` is now derived from them (same digest).
- Verification: `🧪️tests/🟦️.ts` 6 pass (incl. the Python oracle); `🏁️host/🟦️.ts` imports cleanly.

## 9. rootDevPlaygroundPreparedChildV1 (`🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/📨️playground-request/🟦️.ts`)
- Already fixed on disk (export present, modified 18:02, equal to index and HEAD^). No change. `🌱️birth/🟦️.ts` and `📸️cut/🟦️.ts` import; `🌱️birth/🧪️tests/retained-cut.test.ts` 5 pass.

## Changed files
- `🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧩️image/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/💾️storage/🟨️.mjs`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🧱️limit/🟨️.mjs`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🧱️limit/🟨️.d.mts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🚦️trampoline/🟦️.ts`
- `🛍️products/💻️os/🔨️modules/🔌️plugin/📦️model/👓️reading/🟦️.ts`
- `🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🤝️host-guest-contract/🟦️.ts`
