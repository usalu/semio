# Dev script memory grant, 2026-12-16

## Cause

The warden did not kill the dev driver (`bun ./📜️script.ts dev playground layout react prototype`) because it was big. It killed it because it was the only subject beyond its grant, by a small margin, while everything around it was sheltered inside its own grant.

1. **Where 1024 MB comes from.** It is an authored number. `📜️script.ts` passed `residentGrantMegabytesV1(args)` as the root grant, which read `"grantMegabytes": 1024` in `🏗️build/🌡️host-capacity/🛰️resident-servers/🔣️.json`. No measurement backed it, and the root never learned from its runs. (Run 22's 990 MB is the same grant after the gate shrank it.)
2. **What the driver holds.** The warden records the footprint of the script process alone, because the stages and compilers are separate subjects. The values are 218 MB at start (run 22), 1075 MB (run 26) and 1322 MB (run 23, during `playground:stage:generated`). Both over-grant kills were swap-ceiling kills by the memory safety law, 51 MB (5%) and 298 MB (29%) beyond the grant.
3. **Why this subject was picked.** `decideHostMemorySafetyV1` keeps every subject within its grant out of the candidates unless nothing else can clear the deficit. A subject 1 MB beyond its grant counted as "beyond", the same as one 2 GB beyond. The driver was therefore the only candidate, and its death took its stages and cargo children with it (`Process … received SIGTERM from owned execution playground:stage:boot-components (killing process 41850)`).
4. **Policy gap (question 4).** Nothing ordered a driver after its own children. Compile units and cargo rank below the script in cost, but the grant tier decided before rank and build-criticality did.

## What the driver holds (question 3): not established

I did not start the dev server, so I have no heap profile of the driver. What the evidence rules out:

- **Whole cargo JSON buffered:** not in this log. Of the 11.5 MB in `dev-server26.txt`, only 0.87 MB (711 lines) is cargo JSON. About 10.6 MB is 22,849 `[script] {...}` progress records plus 20,426 `playground:components · Reading sources` lines. The bulk of the log is progress output, not cargo output.
- **Stage output:** `runOwnedCommand` streams stage output through a pipe, and only an 8 KB `stderrTail` is kept.
- **Source admission:** the analysis cache is bounded (64 Mi characters). The per-unit maps are local to one unit.
- **One bounded path I did not change:** `🔌️plugin/🖨️describe/🏭️fresh-component` reads up to 64 MiB of cargo JSON back as one string and `JSON.parse`s every line. That could cost several hundred MB if a run produced that much. The 0.87 MB in this log shows it did not here. I left it alone for lack of evidence that it matters.

So I replaced guessing with measurement. The root now samples its own resident memory and writes its run peak into the estimate store while it lives. The next dev run therefore teaches the real number. After three runs the reservation follows the measurement. The recorded peak can be read from the `dev-playground-layout` class in `estimates.json`.

## Changes

### Grant derived from measurement (question 2)

- `🛰️resident-servers/🔣️.json`: `grantMegabytes: 1024` is replaced by `observedPeakMegabytes: 1322`, the highest measured self-footprint, plus a new `learning` block (`sampleMilliseconds` 5000, `flushMilliseconds` 30000, `stepMegabytes` 256). The schema in `🧬️schema/🔣️.json` is closed accordingly, and the old field is now rejected.
- `🛰️resident-servers/🟦️.ts`:
  - `residentRootPriorMegabytesV1` = peak × (1 + estimates margin 25%), rounded up to the step: **1792 MB** (1322 → 1652.5 → 1792).
  - `residentRootReservationV1` = the prior until the class has `minimumSamples` runs. After that it is the measured decayed-quantile peak plus margin, rounded to the step and clamped to `[estimates.minimumMegabytes, estimates.maximumPhaseMegabytes]`.
  - `residentRootLineageV1` and `residentRootLearningV1` complete the pieces. `residentGrantMegabytesV1` is removed.
- `📐️estimates/🟦️.ts`: new `recordHostRunPeakV1` upserts the sample of a live run, so one run counts once however often it writes.
- `🏗️build/🌡️host-capacity/🟦️.ts`: new `startResidentRootLearningV1` (sample, flush, stop) and a `learn` input on `withRootCommandCapacityV1`. The peak is written while the run lives, because a root the warden ends never reaches a `finally`.
- `📜️script.ts`: the root books `residentRootReservationV1` and passes `learn`.

### Warden policy (question 4)

- `🪓️memory-safety/🟦️.ts` (the law that made the kills):
  - A subject is "beyond" its grant only past the existing grant-over band, `max(grantOverMinimumMegabytes, grant × grantOverBasisPoints)`, currently 512 MB or 25%. This is the same band that already decides when the generic decision acts on an overrun. Both incidents are inside it.
  - A new victim key `driver` sorts a driver after its non-driver peers of the same tier, ahead of build-criticality.
- `🛡️warden/🟦️.ts`: `HostWardenSubjectV1.driver`, and `markWardenSubjectsV1` marks every subject with another subject below it. The generic ranking `dearer` and its covering pool also respect it.
- Oracles and fixtures follow the law: `🪓️memory-safety/🐍️.py` (band and driver key), `🧪️tests/🐍️.py` (marks), the stored mark expectation (`p100` is a driver), and one case in `🪓️memory-safety/🔣️.json`. The p2 grant there went from 2000 to 1500 so that it stays 700 MB beyond its grant, which keeps what the case tests.

The generic ladder (`dearer`, `sheltered`) keeps its strict "within grant" test. The memory safety law is what ends processes at danger, so I left the strict test alone to keep the diff small. If you want one definition of "beyond" in both places, that is a follow-up.

## Tests

All run with `repo test-file <path> --language=en`:

- New `🛡️warden/🧪️tests/🌳️driver-last/🟦️.test.ts` (4 tests): the driver marks; 1075 and 1322 MB against a 1024 MB grant are not ended; a driver beyond the band is still ended when it is the only candidate; and children are ended before the driver in both laws.
- Extended `🛰️resident-servers/🧪️tests/🟦️.ts` (12 tests): the prior against an independent Python derivation and a corpus value of 1792; the reservation (prior, fewer than three runs, measured, floor and ceiling clamps, other commands); one sample per run, highest reading, replaced on later flushes; and the live root writing its own peak before its body ends.
- Warden suite regression: 30 files, 28 passed and 2 failed on the first run. Both failures were the intended law change and were fixed in their oracle and fixtures as listed above. The affected files pass now (`memory-safety`, `victims-and-backpressure`, `driver-last`, `resident-servers`), plus `root-command` (17 tests) and `taught-command`. I did not re-run the other 26 warden files after the oracle edits (they were green before them). I ran no cargo builds and no `repo typecheck`. The edited TypeScript transpiles (`bun build --no-bundle` on `📜️script.ts` and the host-capacity gate).

## Open

- The measured peak of the dev driver is still unknown beyond 1322 MB. The next run records it. If it exceeds 1792 MB before three runs teach the class, a claim growth or another warden kill would repeat; raise `observedPeakMegabytes` from that record.
- The nested stage grants are charged inside the root's reservation (`[capacity] cargo-growth runs inside the grant of root:dev playground layout: 55 of its 1024 MB`). A 1792 MB root has more room for them, but root and stage accounting is not separated here. `native-0026-script-warden-boundary.md` already names that as a separate task.

## Follow-up: second kill (`dev-server36.txt`, pid 49486, 2392 MB against a grant of 512 MB)

### 1. Why the grant was 512 MB (fixed)

- The grant was `residentRootReservationV1`: the prior (1792 MB) until the class `resident-root/dev-playground-layout` held three samples, then `clamp(stepUp(measured), minimumMegabytes)`.
- The learner of the first fix sampled `process.memoryUsage().rss` of the driver. That is 70 to 240 MB (macOS compresses the idle driver, so `ps` shows even less), while the warden compares the footprint of the subject: the process plus every non-subject descendant, compressed memory included.
- Eleven runs (several ended early by failures) taught 98 to 240 MB. The measured peak times the margin fell below the minimum of a phase, so the grant collapsed to 512 MB.
- Fix 1, source of the reading: the learner now takes the maximum of the own resident memory and the footprint the gate observes for the grant of the run (`held`, `observedMegabytes` of the live grant), the same number `learnResidentFootprintV1` teaches resident services.
- Fix 2, no collapse: `residentRootReservationV1` never books less than the prior. Learning raises the grant; lowering it is a new measurement in `observedPeakMegabytes` of the table, not the arithmetic of short or failed runs.
- Tests (`🛰️resident-servers/🧪️tests/🟦️.ts`): short runs of 98 to 240 MB keep the prior (the incident), and the learner records the observed footprint over a smaller own reading. Both pass.

### 2. Why the warden did not spare the driver (fixed)

- The driver was the only subject beyond its band: its children (cargo, stages) were within their grants and are never candidates before a subject beyond its grant, so `driver` as a sort key had nothing to order.
- `markWardenSubjectsV1` now also marks `ancestors` (the pids of the subjects above a subject). The memory safety law, when it reaches a driver, ends the subjects below it first (largest first, within their grants or not, they free what the driver's end frees and cost the driver nothing) and the driver only when they do not cover the deficit.
- Files: `🛡️warden/🟦️.ts`, `🛡️warden/🪓️memory-safety/🟦️.ts`, the Python oracle `🧪️tests/🪓️memory-safety/🐍️.py`, `🧪️tests/🐍️.py` and its marks fixture. Test: `🧪️tests/🌳️driver-last/🟦️.test.ts` (5 tests, pass with `bun test`).
- Not measured here: whether ending the compile children would have freed 1880 MB. The cancel record shows `observed:false` for the driver, so its 2392 MB is the footprint of the tree, not a heap reading.

### 3. What the driver accumulates: NOT measured

- The run I started (log 37, then 38) could not reach boot-components: the node_modules image `.cache/b/d` was deleted at 07:17 (the directory is empty, the symlinks of `node_modules` dangle), so every `repo` command that imports packages fails.
- `repo dependencies ensure` cannot recreate it: it fails on the diagnostics image `.cache/b/o` (a `fixed.dmg` and a mount without `image.json`; after I moved it away, the recreated image stays "attached or held" for 120 s and is refused). `repo doctor --fix --only=storage` ran once and reattached it without `image.json`.
- Moved aside (not deleted): `.cache/b/o.broken-20261216`, `.cache/b/o.broken2` (64 MB images each).
- Findings from the log that remain candidates: `[cargo-provenance]` reads 42341 files and 1.68 GB of build records in the driver (hashing is chunked in `📁️filesystem/🧾️observation`, not retained); source admission keeps per-unit closures and the shared `createRustSourceAnalysisV1()`; the log has 39692 progress lines. None is proven to hold memory.
- Next step once `repo dependencies ensure` works again: run the dev command with `SEMIO_DEV_STALE_COMPONENT_POLICY=serve SEMIO_VITE_HMR=0 SEMIO_LANGUAGE=en`, `sample-tree.py` and `sample-warden.sh` (both in this folder), and `bun --heap-snapshot` style sampling of the driver at 2, 5 and 10 minutes.
- Because of this, no bound on the driver's memory was added: a cap without the measured cause would be a guess. The corrected grant (prior 1792 MB, now raised by the observed footprint) and the children-first order in the warden are what protect the driver meanwhile.
