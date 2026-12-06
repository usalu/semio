# source.inventory.imports "stall" of the connected PDF release

## Finding

`source.inventory.imports` is not stalled. It finishes within seconds; the label is stale.

Evidence from `$TMPDIR/semio-repo/501/host-5d6d462334ac.log` (generation `4e088d9c...`, started 00:56:17, busy=1, the host both r34/r36-style waits read):

- Line 219 shows the first `[repo] still working after 5 s; last phase started: source.inventory.imports`. Line 227 (`graph-sibling-seed`) follows within the next liveness tick, so the imports pass (memoized through `capturedImports`, 0.5 s in the memo test) is over by about 10 s.
- Every later `still working after N s` line (up to 3801 s) repeats the same name because `profilePhaseV1` only records the phase started last and never says that it ended. After `source.inventory.imports` the graph pipeline reports through `[script] build:...` rows and `graph:` lines, not profile phases.
- The client wait text (`Waiting for the repo graph service (N ms); it is in source.inventory.imports.`) is read by `bootPhaseV1` from exactly that stale line, so it repeated the wrong phase for an hour.

What the host really did in that hour (line to elapsed seconds from the liveness lines):

- 0-700 s: capacity waits (`graph-plan` growing 2157 -> 7136 MB with -0.6 to -5.7 GB spare, swap crowded), closure pass of 634 owners.
- about 900-1650 s: inferring 632 projects (`build:projects`).
- about 2100-3800 s: repair rounds (`graph-repair`, "Owner registry settled from the snapshot", owner registry of child differs from parent), a SIGINT/restart cycle, repeated `build:source-admission`, `graph-owner-heavy` refusals ("memory plan leaves no room for a child of 4096 MB"), heap census 4.2 -> 9.1 GB against a 6553 MB grant, and finally the plan stage "checking the file inventory of the tree" (212k source observations). The tree moves under the run (concurrent edits), which re-opens the owner registry.

So the hour is graph planning under memory pressure and registry churn on the live 173k-file tree, mislabeled as imports. That is a separate capacity/memory problem; ordinary `repo run` is not affected because it does not hit the registry-repair path.

## Fix (diagnostic honesty at the source)

- `🏗️build/⏱️profile/🟨️.mjs`: `profileCurrentPhaseV1` now ends a phase: once every profiled phase has closed and no marker started since it returns `<phase> (done)`; progress text is cleared when its phase ends. This is what the host liveness line (`[repo] still working after N s; last phase started: ...`) and the footprint step print.
- `🏗️build/🏡️resident/🚪️client/🛰️plan/🟨️.mjs` (`bootPhaseV1`): the wait reads the newest `[script] <command> · <sentence>` report after the last liveness line, else a `(done)` phase, else the running phase. New messages `host-wait-activity` and `host-wait-done` (en/de) in `🏡️resident/🧬️schema/🔣️.json`.
- Progress and cancellation of the imports pass itself are unchanged: `nxAuthorizerImportProjectionV1` already takes a `check` hook and the compiler capture checks the issued control before and after.

## Tests

- `🏡️resident/🧪️tests/🌱️boot-phase/🧫️fixtures/🔣️.json` (language-agnostic cases, en and de) plus a new test in `🌱️boot-phase/🟦️.ts`.
- `⏱️profile/🧪️tests/🟦️.ts`: existing expectations updated to `(done)`, new test for done/progress clearing/failed phases.
- `bun test` on profile, boot-phase, door tests and footprint: 70 pass, 0 fail. Memo authorizer test (captures plus imports): 3 pass in 0.5 s.

## Not done

The slow graph planning itself (registry repair loop, 9 GB heap against the 6.5 GB grant, `graph-owner-heavy` refusals) needs its own ticket; host `5d6d462334ac` was still busy when this was written.
