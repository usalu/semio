# Graph planning: registry repair under churn and heap beyond the grant

## What the host log shows (`host-5d6d462334ac.log`)

- The read is already bound to one source cut: `[graph-snapshot] digest sha256:078c93d7...` is the same line before and after the SIGINT restart, and its text says edits of the live tree "neither restart the read nor change its result". So the live churn does not restart the plan.
- The cut itself is inconsistent: its owner registry lists rows the cut's manifests contradict (renamed or removed crates, here the `en1998 ... catalogue` crate). The first heavy owner (`framework-os-dev`) refuses with `Build owner manifest absent`, the read settles the registry from the snapshot (`Owner registry settled from the snapshot: added 4, removed 4, published: no`, `[graph-repair] round 1`) and restarts. That is one repair per read, not a loop; it repeats per new read/restart of the same cut because the settlement lives in the process only.
- After the settlement every giant owner (`framework-os-dev`, `framework-plugin-web`, `framework-surface-rs`, `os-plugin-describe-rs`, `os-plugin-native-transpile-rs`, `dsl-derive-rs`) logs `[graph-owner-heavy] where:"parent" reason:"The owner registry of the child differs from the registry of the parent"`. Before the settlement the same owners ran in children (peak about 4 GB each, closed afterwards).

## Root cause of the heap beyond the grant

`ownerFactsHeavyV1` and the owner farm run `./👷️deriver` in a child. The deriver reads the registry itself (`readBuildOwnerRegistrySourceV1(workspaceRoot,"current")`) and refuses on a digest mismatch. The settled registry of a snapshot is a process-local override (`settleAuthorityTextV1`), so the child read the unsettled file of the snapshot, had another digest than its parent and refused every owner. The caller then discovered 50k to 250k-row owners in the parent, one after the other, in the slice worker itself: the heap census climbed 3.6 -> 4.7 -> 5.3 -> 6.1 -> 6.5 GB (second run 4.2 -> 9.8 GB) against the 6553 MB grant, the warden took the worker, and the next attempt started over. The children were meant to keep exactly this memory out of the parent.

## Fix

- `🕸️graph/🧾️registry-reads/🟨️.mjs`: `registryAskV1(workspaceRoot,registry)` is the one builder of what a child is asked under (`registryDigest` plus `registrySource` while the snapshot settled its registry); see the follow-up below (it replaced a first `settledOwnerRegistrySourceV1` in registry-follow).
- `🕸️graph/📥️load/🟦️.ts`: one `askOf(owner,targets,inputs)` builds the request of both the heavy child and the farm and adds `registrySource` while the snapshot has a settlement.
- `🕸️graph/📥️inference/🔎️owner-discovery/🏭️farm/👷️deriver/🟨️.mjs`: when `request.registrySource` differs from what the child holds it settles its own registry reads to it (or clears it), so child and parent hold the same registry and the digest check passes.
- `.../🏭️farm/🧬️schema/🔣️.json`: optional `registrySource` in the Request.

## Tests

- `.../🏭️farm/🧪️tests/🐘️heavy-child/🔣️.json` (language-agnostic `settled` case: registry on disk, settled registry, refusal text), `👷️fixture.ts` (settle hook beside the read), `🟦️.ts` (new test: the child refuses without `registrySource`, answers with it).
- `🧭️registry-follow/🧪️tests/🟦️.ts`: new test for `settledOwnerRegistrySourceV1` (set, scoped to its root, cleared).
- bun (run from the repo root): heavy-child `-t "settled|plan without room|observations while"` 3 pass; registry-follow file 16 pass; farm `👷️children` 3 pass (needs `SEMIO_TEST_ARTIFACT_DIR` on a real, non-symlinked path); `🧪️tests/🕸️graph/🩹️repair-rounds` passes with them (51 of 53 earlier, the two failures were the missing artifact dir).

## Not done / open

- No before/after plan measurement: the host is busy with another graph service and `repo` commands are not run from here. The fix takes effect on the next graph service generation.
- (closed below) Project-farm children.
- Remaining refusals "no room for a child of 4096 MB" (two or three owners per run) still discover inline in the parent when the parent already holds most of the grant; a wait-for-room or lower parent retention is still needed.
- The settlement is derived lazily at the first failing owner; every new snapshot of a churning tree repeats it once. Settling eagerly per snapshot (or persisting it next to the cut) would save that attempt.
- The registry digest still keys every owner record, so any registry change between two cuts invalidates all records (cross-cut, not within a cut).

## Follow-up: project-farm children through the same builder

Project-farm workers adopted the registry in `adoptProjectInferenceRegistryV1` through `currentOwnerRegistryV1`, which reads the file of the snapshot unless pinned, so they also held the unsettled registry (silently, no refusal).

- `🧾️registry-reads/🟨️.mjs` (+ `.d.mts`): `registryAskV1` is the single builder; `currentRegistryV1` now answers the settled text (an unpinned read no longer bypasses the settlement).
- `📥️load/🟦️.ts` (`askOf` of the owner farm and heavy child) and `📥️inference/📦️project-nodes/🏊️project-farm/🟨️.mjs` (both `pool.farm.run` jobs) spread `registryAskV1(...)`; the duplicate `settledOwnerRegistrySourceV1` of registry-follow is removed.
- `🏊️project-farm/👷️service/🟨️.mjs`: `run(job)` settles the worker's registry reads to `job.registrySource` (or clears them) and forgets `registryAskedFor` when it changes, then adopts by digest as before.
- Tests: `🏊️project-farm/🧪️tests/🧾️registry/🟦️.ts` new case (jobs carry `registrySource` only while settled; a worker adopting the job digest holds the settled registry, not the file); `🧭️registry-follow/🧪️tests/🟦️.ts` helper test now via `registryAskV1`; `🧾️registry-reads/🧪️tests/♻️memo/🟦️.ts` source assertions updated to `{ ...job, ...registryAsk() }`.
- bun with `SEMIO_TEST_ARTIFACT_DIR` on a real path: farm registry, registry-follow, memo and registry-reads files 28 pass, 1 fail; the owner farm files (heavy-child settled, plan-without-room, children) pass. The one failure, "the identity of a selected scope is the digest of the selection and never reads the registry" (`buildGraphScopeKeyV1` against its Python oracle in `🧾️registry-reads/🧪️tests/🟦️.ts`), is not touched by this change (the admission scope key was edited by someone else meanwhile).

## Scope key test drift (registry-reads)

- Cause: `buildGraphScopeKeyV1(selection,sourceRoot?)` gained a second string parameter (source root). The test still passed the edited registry object there, so it was hashed as `[object Object]`. The implementation was right, the test and oracle were stale.
- Fix: `registry-reads/🧪️tests/🟦️.ts` now asserts the key is identical across every registry edit, takes no registry slot, and matches the oracle both without and with source root `/w`. `🐍️.py` models the root (`scopeAt`: sha256 of compact JSON + NUL + root). All 7 tests of the file pass under bun.
