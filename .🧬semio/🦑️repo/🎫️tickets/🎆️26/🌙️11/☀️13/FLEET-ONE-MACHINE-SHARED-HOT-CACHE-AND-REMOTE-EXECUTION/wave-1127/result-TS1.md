not ready: TS1 stages nothing. The structural fix (check only the named files, per-file results shared through a content-addressed store) already exists in the queued stage TY1f. The blocker is queue order: TY1f waits behind TC1l, which is held (HOLD-PV2) and whose own previous land (TC1k) was refused by this very typecheck timeout.

# TS1 (12/05): where the typecheck time goes, and why the fix is not landing

## Measurements (live checkout, library project, 4 files from TG1's stage, config built as `typecheckConfigurationV1` does, nice 15, load 36-72)
| run | wall | CPU (user+sys) | Check time | notes |
|---|---|---|---|---|
| `tsc -p --extendedDiagnostics`, cold | 371 s | not captured | 306 s | 3177 files loaded, 0 errors |
| same again with the `.tsbuildinfo` the first run wrote (1 MB) | 380 s | 77 s | 321 s | warm == cold: no reuse |
| per-file driver (program + `getSemanticDiagnostics` of the 4 roots only), through proof-slot | 156 s | 19.5 s | about 30 s | 0 errors, same as tsc |
- Program size: 4 stage files load 3177 files: 53k lines of libs, 176k lines of `.d.ts` (`@types/bun`, `@types/node`, DOM), 192k lines of TypeScript, **191k lines of JSON** (`resolveJsonModule` imports). Parse 21-26 s, resolve 9 s, bind 16-17 s, check 306-321 s, 2.1 GB, 800k instantiations.
- `skipLibCheck` is already true (root `tsconfig.json`), so libs are not the cost. Libs and `@types` cost parse and bind only (about 40 s CPU).
- **The cost is the check phase**: `tsc -p` checks every file of the program, not the 4 roots. The gate then discards the errors outside the plan (`checked=false`).
- Incremental is on but useless here: the `.tsbuildinfo` lives under a cache dir keyed by a hash of the root (every land overlay is cold), is keyed by the file list (every stage differs) and stores relative paths (cannot be shared); the warm run above shows no gain even for the identical root and file list.
- Spawning: one `tsc` process per project (not per file) through `typecheckCompileV1` or the native `repo` port; flat `budgetMs` 600 s for every program regardless of size.
- CPU is 19% of wall at load 50-70: a run of 77 s CPU needs 380 s wall, which is why 30 files at load 70 exceed 600 s. Cutting CPU 4x cuts the exposure more than 4x.

## Why I did not queue a stage
- TY1f (`/Users/ueli/semio-wave-sp/1203/TY1/final`, result-TY1.md) already contains exactly the fix my measurements point to: `🧐️checker` (program once, syntactic and semantic diagnostics of the named files only), `🔭️closure` (import closure and root-independent program digest), `🗃️store` (one content-addressed store per machine, shared across overlays: the shared incremental state), `🧮️forecast` (memory sized from the closure), and it is the default engine of `runTypecheckV1`. Its own numbers (3 files: 115-172 s to 18.6 s checker, memory 4096 MB to 896 MB) agree with my driver prototype (19.5 s CPU).
- I built a second driver (root-file check behind the `compiler.script` seam, tested against stock `tsc` on a fixture where an imported file has errors: same lines for roots, the imported file's errors omitted, same exit code 2, same `--listFilesOnly`). It would only replace the legacy `--all-errors` whole-program path, duplicate `🧐️checker` and conflict in `🟦️.ts`, the policy and its schema with TY1f/TY2e. Dropped; the prototype is in `/Users/ueli/semio-wave-sp/1205/TS1/` (`work/driver.mjs`, `stage/`), not queued.

## Actual blocker and recommendation
- Queue: `TC1l after LP1b,HOLD-PV2` (held); `TY1f after TC1l`; `TY2e after TY1f,GI1g,HOLD-RS52`. TC1l's land TC1k was refused on 12:53 by this typecheck timeout, and TY1f, which removes the timeout, is queued behind it. Deadlock by order.
- result-TY1.md states TY1f carries the three-way merge of TC1b's hunks and "lands before or after TC1b with identical hunks". So `TC1l` can be dropped from TY1f's `after` (keep U1c/U3f as in its original line), then run the precheck. That lets the engine land first, and TC1l's 30-file typecheck then runs in about the time of its checker. Owner: the lane holding `HOLD-PV2` / the queue maintainer.
- Not covered by TY1f and left for a follow-up lane: the flat `budgetMs` (600 s) is still the timer of the checker child; it starts after the capacity grant, so waits do not count, but a forecast-sized deadline would be better; the overlay walk of `repo stage chain` (35 min) is outside this module and was not measured; `--all-errors`/`elsewhere` still run whole-program `tsc` (cold every time).
- Heavy runs used proof-slot (waited about 7 min for a slot once). No live file touched, no hard links; overlay `~/.l/ts1ov` deleted, no mounts.
