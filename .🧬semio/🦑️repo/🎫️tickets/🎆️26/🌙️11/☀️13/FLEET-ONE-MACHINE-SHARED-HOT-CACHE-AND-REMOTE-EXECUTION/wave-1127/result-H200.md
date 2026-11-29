READY: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H200/stage-A, then /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H200/stage-B (gate check pending (train); tests proven on workers; typecheck NOT run, see section 4). Land order: H164/stage-6, H151/stage, stage-A, stage-B (--rebase).

# H200: whole-graph read that can finish while landings continue
Deutsch: H200: Ein Lesen des ganzen Graphen, das beenden kann, während Landungen weiterlaufen. Kurzfassung: der Übergabewunsch "stale-code" gilt nicht mehr für ein Lesen, das einen deklarierten Anteil seiner Eigentümer fertig hat; "stalled" wird am Arbeitszähler der Ableitung (Lebenszeichen) statt am Phasenzähler gemessen; die 1700 s eines Projekts sind der Elternprozess ohne Farm (Workers 0), nicht eine quadratische Rechnung.

Stages: SP = /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad
- `SP/H200/stage-A` (13 paths, 10 modified, 3 new): door board, custody, schema, heartbeat module, tests.
- `SP/H200/stage-B` (2 paths, 1 modified, 1 new): one line in `script-inputs/🟨️.mjs` (the yield point counts a unit of work) and its test. Needs stage-A (imports `🫀️work-beat`). Land after `SP/H151/stage` (it also touches script-inputs, in other hunks): land with `--rebase`, or after H151 the stage-B base differs and must be re-checked out.

## 1. Causes, with evidence
(all read only; nothing was started on the coordinator, no process touched)

### 1a. `stale-code`
- Live already has H103: `graphReadCodeIdentityV1` (`🕸️graph/🪪️read-identity`) = digest of the import closure of host, custody and inference entries (402 files), service folders excluded. So the whole-library digest of the evidence is gone for reads started after H103 landed; pid 50389 (started 00:08) still carries the old identity, which is why it shows `freshness: older`. That is the part of the cause already fixed.
- What remains: a landing that DOES touch the 402-file closure (graph, custody, inference, generations code, which this wave lands) hands over a read at any progress: `askReasonV1` returned `stale-code` for any holder digest != current, and the holder's own check (`handover()` in custody) did the same when a conflicting claim waited.
- Decision (sound reasoning): a generation is valid for the source and code identity it was read with; the next reader judges it against ITS identity (implementation rows, edge environment) and refreshes only the owners that identity does not cover (H103 phase 1/restamp). A read that was handed over throws away its remaining wave and, because its owner records are keyed by the old code head, often cannot reuse them under the new code. So the holder that has finished a declared fraction runs on and publishes under its own identity; the newer reader waits as a waiter only until that publication and then refreshes incrementally; a holder below the fraction still hands over (cheap restart).
- Declared in the schema (`Liveness` const in `🔐️custody/🧬️schema/🔣️.json`): `staleFinishFraction` 0.1 of the `owners` phase (finish phase), `heartbeatMilliseconds` 5000. The fraction counters are kept apart in the progress document (`finishDone`, `finishTotal`) because other phases report between (the progress document holds the LAST event; a read alternates owners / inference / closures).
- Not claimed: whether 0.1 is the right number. The owner counter moves in bursts (420 of 5096 after 5000 s in the evidence), so 10 % is reached early in the first wave set. It is one schema number.

### 1b. `stalled`
- `advanceProgressV1` advanced only when the PHASE changed or `done` grew. A project whose closure derivation runs 1700 s in the parent advances neither, so the holder was asked after 600 s although it was working (log lines: the invocation published `build:closure-graph`, `build:command-source-imports`, `build:command-source-packages` about 100 times in the 1000 log lines of that period, i.e. the derivation was alive).
- Fix: a monotonic work counter `beats` (units of work of the closure derivation: one per cooperative yield point `yieldInferenceV1`, 25 call sites in script-inputs) and `beatMs` (last growth) in the progress document; idle time = now - max(advancedMs, beatMs). A holder that is alive and working is never asked; only counters that both stand still for `stallMilliseconds` are. The custody samples the counter every 5 s (`🫀️work-beat`, timer unref'd, shared cell via `Symbol.for` so two copies of the module in a process count into one) and writes it with the existing throttled progress write. The reason stays typed (`stalled` / `stale-code`, schema enum), its texts changed: `askedStalled`, `handoverStalled` and `holder` now name the work counter ("gave no sign of life for N s (no owner done, work counter stuck at B)" / de "kein Lebenszeichen ... Arbeitszähler bleibt bei B").
- A sample of a counter is not a time tick: if the thread is blocked and no yield happens, the counter does not move and the holder is asked as before (a hung derivation is still caught).

### 1c. One project 1700 s in the parent
Evidence (`.cache/f/graph-server/read.log`, read only):
- `framework-os-dev` ran about 570 s "inferring in this process", then from 634 s to at least 1916 s "resolving closure references in the parent" (`STAGE_REFS_V1`). Other projects were parked the same way (`framework-plugin` 315 s inferring in this process).
- Every wave report of the read says `"farm":{"workers":0,"projects":0,...}` (8 of 8). The code path: `observeRefsWithRetriesV1` asks a farm child for the references (`askOwnerRefsV1`) only while `farm.exists()`; with no farm it falls to `resolveClosureRefsV1(..., "hash", rowLog)` in the parent, which derives the shared command closure on the one thread ("a first derivation of a shared closure runs on the one thread"). So the 1700 s is the parent doing the work the farm should do, not a quadratic loop that I could find: I read `closureApiV1().resolve`, `sharedGroupV1` (memoised, single flight per recipe key), `mergeCommandSourceGroupsV1` (hash keyed, exact compare only on equal key) and found no n x n pass; I did not profile and did not run anything, so "not quadratic" is a reading of the code, not a measurement.
- Why no farm: the log shows `headroom of -1322 MB is below one project (256 MB), inferring one project at a time`, `the process held 4492 MB of its grant of 3072 MB; collected and shrunk to 4412 MB` every 30 s, heap managed 2.8 GB + external 1.4 GB. The gate compared the whole footprint (5.5 GB incl. native array buffers and the retained wave state) against the grant, so admission was negative for the whole read and the farm never started. That is H141's finding.
- Which stage removes it: `SP/H151/stage` (contains H141: admission by LIVE bytes, `liveBytesV1`, gate basis `live`, `headroomBytes()` follows) removes the negative headroom that keeps `workers: 0`; with a farm the references go to a child (`STAGE_REFS_FARM_V1`) and the parent resolves nothing. H200 does not duplicate it. It is only an enabler, not a proof: H151's own result says the worker-side whole read is blocked at the 3072 MB test ceiling and nothing measured the farm start, and a fresh worker also learns no owner peaks (one owner at a time until learned).
- What H200 changes for this cause: the 1700 s stretch no longer makes the holder `stalled` (1b) as long as yields happen. It does not make the derivation faster.

## 2. What changed (stage-A, stage-B)
- Schema (`🔐️custody/🧬️schema/🔣️.json`, one source): `Progress` closed with `beats`, `beatMs`, `finishDone`, `finishTotal`; new `Liveness` const; message texts en+de with identical placeholders.
- `🪧️door-board/🟨️.mjs` + `.d.mts`: `readProgressV1` closed over the new fields, `advanceProgressV1` (beats monotonic, finish counters kept apart), `idleMillisecondsV1` (advance or beat), `finishedEnoughV1`, `askReasonV1`, `DOOR_LIVENESS_V1`.
- `🔐️custody/🟨️.mjs` + `.d.mts`: initial progress, `progress({beats})` counts as moved, `handover()` (holder side) uses the same `finishedEnoughV1`, `askedStalled` carries `beats`, `handoverError` carries `beats`.
- `🛑️custody/🟦️.ts`: starts and stops the sampler beside the existing generation-progress listener.
- New `🫀️work-beat` (`🟨️.mjs`, `🟨️.d.mts`): counter, sampler.
- stage-B: `yieldInferenceV1` calls `noteInferenceWorkV1()` first (before any throw or throttle, so a refused or cancelled yield also counts).
- No compatibility layer: an old progress document without the new fields is refused by the closed reader and read as "cannot be judged" (a holder of old code is not asked for stalled, as already documented).

## 3. Tests (written first; schema first; Python oracle)
- `🪧️door-board/🧪️tests/🟦️.ts`: closed documents incl. new fields; texts same placeholders; progress/beat advance table; NEW eight-row table (stale below / at / past the fraction, no total, only the beat fresh, only the advance fresh, both old, stale past the fraction with a stopped heartbeat) computed by `askReasonV1` AND by the independent Python oracle (`🐍️oracle/🐍️.py`, extended with beat, finish and fraction); the 600 seeded random cases and 300 advances now include beats, beatMs, finish counters and compare to Python.
- `🔐️custody/🧪️tests/🚪️bounded-door/🟦️.ts`: NEW real custody test with an injected clock: a stale holder past the fraction is not asked and does not hand over, a holder whose work counter grows across three stall windows is never asked, one whose counter stops is asked `stalled` with the counter in the en/de text. Existing tests only needed the closed progress shape.
- `🛌️yield/🧪️tests/🪧️holder`: closed shape of the written progress document.
- `🫀️work-beat/🧪️tests`: counter grows by one, a second module copy shares it; sampler emits every tick, stops, survives a failing sink.
- stage-B `script-inputs/🧪️tests/🫀️beat`: a yield point counts exactly one unit, also the refused one.

## 4. Proof
Method: structure-preserving mirror overlay (`🧰️scripts/H200/make-mirror-proof.py`, from H192; modules `🕰️generations`, `🫀️work-beat`, `🧭️script-inputs`; staged files replace the live copies, every import points inside the mirror) inside the ticket folder, run through the production remote port of `repo test-file` (`offload-proof.ts`, always offload, parallel 2, retried until a worker had room). Nothing ran on the coordinator.

PROVEN on workers (second build, after the first proof found a real defect: the `Progress` schema lacked `finishDone`/`finishTotal`, fixed in the stage):
- `🪧️door-board/🧪️tests` 8 pass / 0 fail (g1-m15): closed documents, texts, advance/beat table, the eight-row ask table and the 600+300 seeded cases (Python oracle compared when the worker has Python: the test skips the comparison when `testPythonV1()` is null, so I cannot say from the result that the oracle ran on that worker; the oracle itself parses and was written to the same table).
- `🔐️custody/🧪️tests/🚪️bounded-door` 12 / 0 (g1-m15), including the NEW stale-holder-past-fraction / counter-grows / counter-stops test.
- `🔐️custody/🧪️tests` 12 / 0 (g1-m15), `🛌️yield/🧪️tests/🪧️holder` 6 / 0 (g1-m07), `🧪️tests/🫀️liveness` 2 / 0 (g1-m07).
- `🫀️work-beat/🧪️tests` 2 / 0 (g1-m07, and again after the typing edit of its dynamic import, 2 / 0), `script-inputs/🧪️tests/🫀️beat` 1 / 0 (g1-m15).
First build (before the schema fix): the same files passed except the door-board closed-document test (1 fail, the schema defect above).

TYPECHECK: NOT COMPLETED. Three cumulative typecheck windows of both stages (H189 `tc.sh`: slot, budget-table mutex, production overlay, budget table restored byte-identical every time, verified `budget-restored-identical`) ended without a typecheck result: attempts on a worker ended with "Worker ... left and no other machine can take the action" (three times), `no-idle-machine`, `queue-timeout`, and the last window with `fleet-store-full` on all four attempts (the fleet store is full: a fleet-wide finding, not mine). So no compiler ever saw the staged files. What was done instead: the files run under bun on workers (module resolution of every import of the staged modules proven), and a by-hand read of every type edge: custody `🟦️.ts` passes `{beats}` to `claim.progress` (declared `beats?:number` in the custody `.d.mts`), `DOOR_LIVENESS_V1`/`finishedEnoughV1`/`DoorProgressV1` are declared in the door-board `.d.mts`, `🫀️work-beat/🟨️.d.mts` declares the three exports, the dynamic import of the second module copy in the work-beat test goes through a variable (no TS2307 on the query string). The train's gate check must run the typecheck.

NEVER RAN: `repo land check` (gate suite law, dangling imports), the real custody on a live generation, a whole read with the staged code, the farm start, the other 25 call sites of `yieldInferenceV1` under the counter (only the function itself is observed).


## 5. Order against H112 / H151 / others
- Independent of H131/stage-H112 (resident, plan): none of my files.
- H151/stage: touches `script-inputs/🟨️.mjs` (stage-B only, other hunks): land H151 first, stage-B with `--rebase` (or re-checkout). Stage-A has no overlap with H151. H151 is also what removes the cause of `workers: 0` (1c); H200 makes a read survive until then.
- H164/stage-6 (removes `maximumStalledHandovers` from the custody schema Policy and the policy interface line of `🔐️custody/🟨️.d.mts`): no line overlap in the schema (I add new definitions and edit Progress/Messages); `🟨️.d.mts` of the custody: different line (`progress(...)`). `--rebase` merges; land H164/stage-6 first to keep it trivial.
- H103/s1 is live (read identity); s2 (component edges) is independent.

## 6. Not covered
- A read that is genuinely killed by something other than the door (the evidence: five reads ended in SIGTERM/SIGKILL "from owned execution repository:command" at 78-81 %): I did not prove which waiter or watchdog sent them, the door-board is only one candidate. The sidecar runner has its own stop reasons (`graphReadStopRowV1`: `stalled`, `too-long`, `memory-overrun`) in `🌐️remote-execution/🛰️sidecar/🕸️graph/🔭️read`, not touched; if its stall judgement uses the same phase counters it needs the same beat (not read in this lane).
- The memory over-commit and the farm start (H151/H141), the 3.5 GB slice workers, H198's image sizes: other lanes.
- The generation that a finished-stale holder publishes under its own identity is judged by the next reader; I did not run a real generation through that path.
- No live read was observed with the staged code.

## Cleanup
Proof folder `🧰️scripts/H200/proof` and `🗑️generated/H200` removed at the end of the batch; kept inputs `🧰️scripts/H200/{make-mirror-proof.py,offload-proof.ts,retry.sh}`.
