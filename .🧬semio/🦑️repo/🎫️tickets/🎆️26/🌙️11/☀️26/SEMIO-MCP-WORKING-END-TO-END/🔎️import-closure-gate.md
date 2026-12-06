# Import closure gate before the graph read

## Problem
`repo run semio-hub-stdio-component:component:prototype` read the graph slice for 7768 s and then failed with "The plan cannot continue: ...🔬️test-file/🟦️.ts imports ...🚨️error/🟦️.ts, which is still not there although the replica has settled". A peer's broken relative import killed a note build after about 1 h the same way.

## Where the late check lives
- Text keys `host-slice-import-missing` and `host-slice-import-missing-unattributed` in `📚️library/🏗️build/🏡️resident/🧬️schema/🔣️.json`; raised by the slice pool (`🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs`, after a worker restart, using `🔕️quiet/🟨️.mjs` `missingImportOfV1`, `awaitMissingImportV1`, `lastChangeOfV1`).
- The worker's restart cause comes from `nxBuildEngineSourceFileV1` in `📚️library/🟨️.mjs` (`Private Nx engine import missing: <specifier> from <importer>`), thrown while `nxBuildEngineClosureV1` walks the module closure of the private executor (2890 files, includes `🔬️test-file/🟦️.ts`). That walk runs inside the graph read, i.e. only after snapshot, capacity and service start.

## Change (one closure law)
- `📚️library/🟨️.mjs`: the walk body of `computeNxBuildEngineClosureV1` became the exported, parameterised `nxBuildEngineClosureOfV1({root,entries,policy,stamp,memoDirectory})` (typed in `🟨️.d.mts`). The engine closure and the new gate both walk through it; resolution (`nxBuildEngineSourceFileV1`, suffix list from the format-stamp protocol), reference scanning (`classifyModuleReferencesV1`: imports, exports, `import("...")` and type imports, `require`, JSON files followed as leaves) and the references memo are unchanged and shared.
- New module `📚️library/⚡️caching/🚧️import-gate/`: `🟦️.ts` (`importClosureGateV1`), `🧬️schema/🔣️.json` (policy, en/de texts, stamp and case schemas), `🧪️tests/`.
- Hook: `🏗️build/🧭️invocation/🏃️run/🟦️.ts` `runInvocationV1`, directly after the Cargo manifest gate and before `requestInvocationPlanV1` (graph read); same skip for nested runs with a plan handoff. A failure prints the bilingual text, sets exit code 1, returns.
- Stamp (as the Cargo gate): machine state of the original checkout (`machinePathV1(root,".cache","import-closure-gate")`), one file per closure root, rows `[file, dev:ino:size:mtimeNs]` of every closure file, written after a complete walk only. Recall = one `lstat` per file, no walk (2890 files: 14 ms; a cold walk with the references memo: 318 ms on the real tree). An edited, removed or added-by-edit file changes a row.
- Peer settle: a missing import waits with the existing `awaitMissingImportV1` (landed or importer gone: walk again, up to 3 attempts; refuse only when importer and target folder were quiet for 5 s, at most 20 s in total). Texts name importer, import and last editor (`lastChangeOfV1`; the unattributed variant when the author is unknown), en and de joined by ` | `: `Import refused: <importer> imports <missing>, which is not there although the replica has settled ... | Import abgelehnt: ...`.
- Failures that are no missing relative import (outside workspace, unparsable) are left to the graph read (`skipped`).

## Late check
Kept, not duplicated: it resolves with the same functions (`nxBuildEngineSourceFileV1`, `missingImportOfV1`, quiet waiter, texts' fields) and still guards against a peer breaking an import after the gate or inside the frozen snapshot (snapshot-stale logic). The gate only moves the common case (already broken at start) to the front.

## Tests
`repo test-file 📚️library/⚡️caching/🚧️import-gate/🧪️tests/🟦️.ts`: 7 pass.
- Language-agnostic fixtures `🧫️fixtures/🔣️cases.json`: complete closure (relative module, directory index, JSON, `import type`/type `import()`), missing import two modules deep, missing import named only by type `import()`, missing JSON. Every case is also resolved by the TypeScript compiler (`preProcessFile` + `resolveModuleName`, Bundler) as oracle; verdict, importer and missing file must agree with the gate and the fixture.
- Stamp: unchanged closure skips the walk (1 walk, then `unchanged`), an edit walks again, a deleted file refuses and leaves no stamp.
- A landing import passes while waiting (en/de waiting line); a standing missing import refuses with the unattributed text; non-import failures skip; cancellation rejects.

## Verification
- Real tree, real closure through the gate (bun script, since removed): `passed`, 2890 files, 318 ms; second call `unchanged`, 14 ms.
- `repo run semio-hub-stdio-component:component:prototype` twice (40 s timeout, killed by me): the gate lines did not appear because the front door's capacity wait (host memory, `door.capacity`) comes before `runInvocationV1`, as it does for the Cargo gate. The snapshot capture (11 s) and that wait still precede the gate; under memory pressure the gate starts only after admission.

## Open
Moving both gates in front of the capacity wait (the front door, before snapshot) would give "seconds from start" even under memory pressure; not done since the Cargo gate and the request parsing live in the invocation phase.
