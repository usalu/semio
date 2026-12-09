ready to land: /Users/ueli/semio-wave-sp/1208/AP5/a, then b, then c (queued: AP5a after AP1c2,AP1d2; AP5b after AP5a; AP5c after AP5b). Precheck: AP5b OK, AP5c OK, AP5a only `chain-conflict:land@1203/FS1/stage` (FS1b is in running batch B021526, no END yet in train.log: re-run precheck once it ends)

# AP5 rework (12/08 03:10): ONE canonical reader
- Decision: live's `🚉️land/📖️live-read` is the one module (it already had callers and a test). My `🏛️sealed/🪞️live-read` is gone, and so is RS90's delegating variant: no wrapper, no alias, no re-export.
- AP5a now extends live's module: the raw descriptor read `landReadLiveBytesV1` (null when absent) moves from `land/🟦️.ts` into `land/📖️live-read/🟦️.ts` next to live's `landLiveBytesV1` (throws like readFileSync, typed Buffer, keeps live's `refuseBuildV1` ENOENT) and `landLiveTextV1`. `land/🟦️.ts` imports all three from it (no cycle: the module only imports node:fs and the texts module). The sealed-read test imports it from there.
- Callers use landLiveBytesV1/landLiveTextV1 only: AP5a land + verdict reuse, AP5b change-sync, lock, checkout, gates, baseline, command, image, resolver, slots (9 files, peers had already converted recheck, typecheck baseline, overlay, owners), AP5c fleet-run, offload inputs, action, paths, checkout replica. Re-based on current live bytes twice (live landed `refuseBuildV1` edits in verdict-reuse, image, change-sync, replica meanwhile); the stage bases equal live now except the policy json chain (a -> b -> c).
- The law moved with it: policy `land/📖️live-read/🔣️.json` (+schema), test `land/📖️live-read/🧪️tests/🪞️no-shim/🟦️.ts` with fixture, fixture schema and Python oracle `🐍️.py`. Scopes: AP5a land/🟦️.ts + live-read + verdict-reuse; AP5b the whole land folder + verdict-reuse; AP5c + fleet-run and four offload readers.
- Proof (union stage `u` = a+b+c, load ~85, one test file at a time): `repo stage typecheck` passed (125 files, errors elsewhere not counted: 20 pre-existing); law test 7 pass (scanners agree on 9 cases and on all scoped files, 0 violations); sealed-read test 8 pass. Earlier on the previous design: land 78, image 9, baseline typecheck 18, verdict-reuse 8 passed; not repeated this round because only the import line of those callers changed.
- Not done: RS90's version of AP5a was in the old `a` path that I had replaced; its tolerateLanded/observe changes are already on live (RS90 dropped them as well), so nothing of it was lost. Old trees are in a-old, b-old, c-old, u-old (delete when landed).

# AP5 result (12/08)

## 1. Promote verified
- `.🧬semio/🦑️repo/⚡️cache/implementation/1890b1fdaf4975e9/current.json` (the land door entry) points to digest `b5830922...`, promoted 00:42:13 (`promotions.jsonl`).
- I decoded the image `b5830922....json` (3545 files, base64 members): `🚉️land/🟦️.ts` in it has sha256 `a9dada26...` = the live file, and contains `landReadLiveBytesV1` 9 times (the previous images `ad8945f2...`, `f239945d...` do not). So `repo land` runs the fixed tool. The loader (`67fc07e8...loader.js`) shims only `readFileSync`, `readFile` (callback) and `fs.promises.readFile`; `openSync/readSync` are untouched, so the raw reader is correct. Running processes keep the image they started with (resident daemons started before 00:42 still hold the old one).

## 2. Remaining shimmed live reads, fixed (three chained stages)
- New shared module `🏗️build/🏛️sealed/🪞️live-read/🟦️.ts`: `liveReadBufferV1` (throws like readFileSync), `liveReadTextV1`, `liveReadBytesV1` (null for ENOENT/ENOTDIR). `landReadLiveBytesV1` moved there (no re-export); land's other readFileSync (stage-local/state reads) use it too, so the land file has zero shimmed identifiers.
- AP5a (12 files): module + policy/schema + law test; `land/🟦️.ts` (stacked on AP1d2's tree, `after` AP1c2,AP1d2), `🔁️recheck` (`liveDigestV1`, the import-closure reads), `📒️baseline/🔬️typecheck` (`sourceOf`, config/closure/own/script hashes), `🔁️verdict-reuse` (`VERDICT_REUSE_FILE_SYSTEM_V1.read`, which feeds the typecheck verdict keys), the sealed-read test (+3 tests).
- AP5b (12 files): every other read in the land folder: stage-run change-sync, lock, lock owners, checkout, gates, baseline, command, image, resolver, overlay, overlay slots; law scope widened to the whole `🚉️land` folder + verdict reuse.
- AP5c (6 files): readers that compose, hash or ship working-tree sources: `🛰️fleet-run`, offload `🌳️inputs`, `📜️action`, `🗺️paths`, `🔬️checkout-test/🧭️replica`; law scope widened to them.
- Not touched on purpose: remote-cache, sidecar, journals, CAS/worker blob and state-file reads (not files of the sealed image, so the shim never answers them); recorded as scope decision below.

## 3. The law (impossible to reintroduce)
`🏛️sealed/🪞️live-read/🧪️tests/🟦️.ts` + policy `🔣️.json` (schema-first: forbidden identifiers `readFileSync`/`readFile`, scopes) + schemas + Python oracle `🐍️.py`. It walks every code file of the declared scopes with the TypeScript syntax tree and fails on any identifier `readFileSync`/`readFile` (comments and strings do not count); an independent Python scanner (comment/string blanking + whole-word match) must give the same lines on 9 fixture cases and on the real files. Adding a scope = one line in the policy. To read a live path in a scoped folder you must use the live reader.

## 4. Proof
- Before (live tree, Python oracle over the scopes): 64 violating lines in 40 files. After (union of a+b+c): 0 by both scanners.
- Mock-loader tests (`land/🧪️tests/🪞️sealed-read`, now 8 tests): recheck `landChangedLiveV1`, verdict-reuse read, `landTypecheckLiveKeyV1` key independent of the captured bytes; the stub test proves the shim answers captured bytes, so these fail on the old `readFileSync` code by construction (I did not run the old code red: the overlay build is 8 min; stated honestly).
- `repo stage test` of the union (stage `u`, a+b+c merged, only for proof): 14 files, all pass (live-read 7, land 78, sealed-read 8, baseline typecheck 18, verdict-reuse 8, overlay slots, lock, checkout, change-sync, image, baseline, offload, action, replica, fleet-run). `repo stage typecheck` of a alone: passed, 65 files; of the union: passed, 135 files (16 errors elsewhere, not counted, pre-existing). b and c cannot typecheck alone on live (they need AP5a's module); a chained stage cannot, same as AP4.
- Gates run again in the landing. Stage dirs: a, b, c, `u` (proof only, not queued) under /Users/ueli/semio-wave-sp/1208/AP5.

## 5. Notes
- After AP5a/b/c land, run `SEMIO_REPO_SEAL=promote repo --help` again (they touch the tool).
- Candidate follow-up: the sealed loader's shim could be narrowed (README "Known limits"), the law only protects the scopes.
