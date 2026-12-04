ready to land: /Users/ueli/semio-wave-sp/1203/N7/stage (queued after U1,U3; 2 base files edited + 7 new; no stacking needed)

# Result N7: a focused request reads only its selected closure from the newest sealed generation, no graph writer

## Cause, read from the code (not from a heap profile)
- For a selected scope (`repo run <p>:<t>`, `run-many`, `affected`, literal owners) `loadBuildGraphOnceV1` went straight to `loadBuildGraphUnpinnedV1({baseline:true})`: first the verified `selected/<scope>.json` snapshot, and when that was missing or stale the graph-state custody (`withBuildGraphStateV1`, the graph writer with its optional-cache ledger and inventory) and a selected inference. The sealed generation (a per-owner fragment store) was never asked for a selected scope on that path; `loadBuildGraphSliceV1` (closure from the generation) was reachable only with `SEMIO_BUILD_GRAPH_SLICE_READ=generation` and then under policy `fresh` with builder fallback.
- That is the path that held the CAD request: writer open, optional-cache inventory, reservation growth, 360 s.

## Change (wired at the real call site)
- `🕸️graph/📥️load/🟦️.ts`: in `loadBuildGraphOnceV1` the selected branch now calls new `readSealedSelectedGraphV1` first, inside the same `withImplementationPinV1` call, and falls back to the unchanged baseline path when it answers undefined (one statement changed; N1's pin work is untouched).
- `🕸️graph/🕰️generations/🔌️load/🟨️.mjs`: `loadGenerationGraphV1` accepts `sealedOnly` with `slice` (policy `fresh`, no pin): shared reader only, closure collected through the sealed fragments (`sliceClosureV1`), only the closure's facts verified (`refreshClosure`: identity = toolchain, implementation digest, source facts, membership of the closure roots); a stale or missing cut returns `needsBuild` which `sealedOnly` turns into the typed `GENERATION_NONE_SEALED` refusal, so it never builds, never enters the builder custody, never publishes. The older `sealedOnly`+`closure`+`current` form is unchanged.
- New `🕸️graph/🔭️sealed-selection/🟦️.ts` (+ bilingual `🧬️schema/🔣️.json`): `readSealedSelectionV1` runs that load once and then verifies (a) the admission selection equals the request, (b) each selected project exists and has the registry's root, (c) a second reading of the owner registry has the same digest as the first, (d) `selectedBuildPrerequisitesV1` over the loaded closure for both compiler modes reaches only projects the closure holds. Any failure is a typed refusal (`unsealed|retired|unknown-project|unknown-external|selection-mismatch|registry-mismatch|registry-moved|closure-incomplete`) and the caller falls back: it waits for or builds a valid generation exactly as before. A cancellation always propagates; a refusal costs the old path nothing; an unexpected fault is logged (`[graph-sealed-selection] {fault}`) and also falls back.
- Skipped on purpose: `all` selections, `reuse`, `baseline`, `overlayOnly`, a bound nested pin, `SEMIO_BUILD_GRAPH_SEALED_SELECTION=off`.
- Observability: one stderr line `[graph-sealed-selection] {served|refused|fault}`.

## Tests (bun, union overlay `1203/N7/ov` = live tree symlinks + the 9 staged files; one process at nice 10, load 50-70)
- New `🔌️load/🧪️tests/🔭️sealed-slice` (5 pass, 33 expects; independent Python closure model `🐍️.py` reads the workspace files): closure equals the model and only `["a","b","c"]` was expanded; host events are exactly `["shared"]`, build log empty; an edit outside the closure keeps the cut valid; an edit inside the closure refuses with `GENERATION_NONE_SEALED`, builds nothing and leaves every file of the generation store byte-identical (stale cut refusal); missing generation and unknown project are typed refusals with no builder; an aborted signal rejects with the abort reason and starts nothing (cancellation); a peer publishing generation 2 during the read neither breaks nor enters it (concurrent generation).
- New `🕸️graph/🔭️sealed-selection/🧪️tests` (4 pass, 65 expects): language-agnostic corpus `🔣️.json` (13 scenarios: served, root project, nothing sealed, retired, incomplete, unknown project/external, other selection, missing project, moved root, registry moved, registry order, prerequisite outside closure, failing walk) equals the Python model `🐍️.py` row by row; cancellation from the load, from the walk and before start propagates; a non-refusal fault propagates; texts exist in en and de for every reason.
- Existing suites in the overlay with the modified `.mjs` (test files copied as real files so they import it): `🔌️load/🧪️tests/🟦️.ts` + `🔒️current-never-builds`: 124 pass, 0 fail.
- Typecheck: `tsc` over the new module, its test and the edited `📥️load/🟦️.ts` (overlay copies): 48 errors, all in unrelated files and all from my ad-hoc compiler options (no `findLast` lib, `noUncheckedIndexedAccess`); none in the edited or new files. Not run: `repo land check`, the whole suite, a live graph read.

## Measurement (live tree, before only; load 51-70, nice 10)
| command | before |
|---|---|
| `repo show projects` | 58 s (sealed current read; already off the writer) |
| `repo show project repo-build-reports` | 135 s (sealed closure read, almost all of it is source admission) |
| `repo run repo-build-reports:build --dry-run` | 1368 s, rc 1: 616 lines "Waiting for the repo graph service ... source.inventory.imports", then the resident service's selected read reproduced `Unknown admitted build target: repo-build-reports:build` (my target name was wrong, the wait is what counts: the focused request queued behind the service's selected inference for 21 minutes) |
- After: not measurable before landing (the CLI runs the live tree). The test counters are the measurable bound: a focused read touches the closure only (expanded `["a","b","c"]` of 6 owners), starts no builder, opens no writer and publishes nothing.
- A first sentence of the task named `repo run <small>:<target> --dry-run` as the metric; re-measure after landing with a valid target (`repo show project <p>` lists targets) and watch for `[graph-sealed-selection] {"served":true...}`.

## Not done
- "Move the optional full cache inventory off the critical path into a bounded cancellable job" is NOT done. The inventory (`optionalInventoryV1` in `📥️inputs/💾️storage/🟨️.mjs`, run on writer open and after each retirement) lives in the same file L12 (refused) edits; a focused read that hits a sealed generation no longer reaches it, but a stale or unsealed closure still pays it on the fallback path. Next: stack on L12 once it lands.
- No heap or reservation number: the reservation growth is the host-capacity grant of the graph worker; this change removes the need (no writer, bounded closure) but did not touch the sizing in `🌡️host-capacity`.
- A new selected snapshot is not published by the sealed path, so repeated focused reads each re-assemble the closure (bounded by the closure, small).
- Wiring itself (`readSealedSelectedGraphV1` in `loadBuildGraphOnceV1`) has no test of its own: its ends are covered (generation load, verification) and it falls back on any refusal or fault, so the worst case is the old path. A live check after landing is the proof.

## Process notes
- At 14:12 I edited the live `🔌️load/🟨️.mjs` for about 20 seconds by mistake (two string replacements), then reverted both exactly and re-checked by grep; the stage base hash of that file still equals live. No other live file was touched.
- Overlay boot (`landBuildOverlayV1`) took over 15 minutes under load 60+ and was killed (my pids only); I used a symlink union overlay (`1203/N7/union.py`).
