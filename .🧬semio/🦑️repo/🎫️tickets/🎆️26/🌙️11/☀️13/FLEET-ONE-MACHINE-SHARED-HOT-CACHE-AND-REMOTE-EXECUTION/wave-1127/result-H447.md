ready to land: /Users/ueli/semio-wave-sp/1201/H447/stage (typecheck and touched tests proven on the coordinator, train checks the rest; land after H445 or with `--rebase`: it shares three files with H445/rebase (units ts, units schema json, units tests ts) in other hunks; no file shared with H384; part (b) is staged as decision table only, not wired into a gate yet, see "Not done")

# H447: measured per-kind predictions (a) and grow-or-wait gates (b)

Evidence: unit-cache miss rows of the coordinator (`.cache/b/r/m/u/x/*.jsonl`, 31092 rows with `peakRssBytes`, newest peak per crate = 1963 rustc units), `.cache/f/gate-peaks` (175 test files), scripts `SP/H447/work/measure.py`, `measure2.py` (SP = /Users/ueli/semio-wave-sp/1201/).

## 1. Inventory (a): predictions that multiply or sum worst cases

Measured distribution of one rustc unit on this host: median 184 MB, p75 229, p95 402, p99 780, max 2368, mean 205. Test file gate peaks: median 420, p95 672, p99 722, max 5104 (sum of the 175 newest peaks 77072 MB; the undeclared-file class need is 2304 each, i.e. 403 GB for the same 175).

| Site | What it did | Verdict | Numbers |
|---|---|---|---|
| `host-capacity/cargo-grant` `cargoUnitsFittingV1` | the largest rustc classes (2150, 1450 MB) plus 1088 MB (the maximum of the other units) for every further unit, summed | CHANGED | grant above the fixed block 1764 MB (8 GB host): 1 unit before, 6 now; 5632 MB (16 GB share): 3 before, 27 now; 1000 units cost 184596 MB predicted, not 1000 x 780 |
| `cargo-grant` `boundCargoRequestV1` | every job priced at least 1088 MB (worst case of the typical unit) | CHANGED | an unmeasured class is priced at the median unit (never above its declared guess), a class that learned its own peaks keeps them above the median; the largest unit's excess over the median (596 MB) is added once to the fixed block of an unmeasured class only |
| `capacity/units` `compileUnitMegabytesV1` | p75 of the newest unit peaks times every planned unit | CHANGED | median instead of p75 (229 -> 184; the authored 256 MB minimum still wins at today's data, so no visible change until units shrink) |
| `capacity/units` `planCompileUnitsV1` reservation limit | `cargoUnitsFittingV1` worst case | CHANGED through the above | on 4 cores 2 units stay, on 20 cores a 1764 MB reservation now allows 6, was 1 |
| `host-capacity/📐️estimates` `estimateHostRatioV1`, `measuredHostPeakV1` | decayed quantile + margin of whole-run peaks of one class | KEPT | one measurement per run of one tree, not a sum of units; already decayed (half-life) and trust-blended |
| `capacity/units` `planFleetJobsV1` `lightUnitMegabytes` 96 | about twice the maximum (51.4) of 19 samples, times up to 48 remote jobs | NOT CHANGED | median 48: 4608 MB reserved vs 2304 MB; one small hunk, left for the lane that owns the fleet-jobs oracle |
| checkout-test client `checkoutTestNeedV1` (H355) | learned peak x 1.15 per file; classes 3600/6144/2304 as fallback | KEPT, prior added | `test-file` prior (median 420, largest 722) is in the new store for the fallback; the client is in the files H355/H410 stack, not touched |
| slice pool plan booking (`learnedPeak x 11500`) | one tree, not a sum | KEPT | |
| scheduler `placementFreeIn` (H355) | sums the measured peaks of the running actions of a worker | KEPT | measured, per run |

Predicted vs observed (what the change claims), concurrent rustc units of one lane, observed = sum of the recorded peaks of the units running at the same instant (an upper bound of the true tree: the peaks of units do not coincide). Prediction: n x median + (p99 - median); old: 2150 + 1450 + 1088 x (n-2).

| n units | observed median | observed p95 | observed max | old worst case | new prediction | share of instants the new prediction covers (sum-of-peaks) |
|---|---|---|---|---|---|---|
| 1 | 178 | 427 | 2368 | 2150 | 780 | 99.3 % |
| 2 | 381 | 924 | 3025 | 3600 | 964 | 95.7 % |
| 4 | 941 | 2611 | 4086 | 5776 | 1332 | 72.9 % |
| 8 | 1636 | 4768 | 7332 | 10128 | 2068 | 69.1 % |
| 12 | 2372 | 7087 | 10473 | 14480 | 2805 | 67.8 % |
| 16 | 2872 | 5156 | 8150 | 18832 | 3541 | 76.0 % |

Reading: the old figure was 2 to 5 times the observed median and above the observed maximum for every n up to 16 (it priced 3.3 GB at one unit); the new one sits just above the observed median, with a tail: at 8 units the p95 of the summed peaks is 2.3 times the prediction. Units that run together are longer than average (length bias: the duration-weighted median is 176 MB, p75 297, p99 1361), so the sum of peaks overshoots the prediction in a third of the instants. Because the sum of peaks over-counts simultaneous memory, the true coverage is higher; no per-instant tree measurement exists to prove how much. The backstop for an overshoot is the existing elastic ledger (observed megabytes above the reservation block later admissions) and the new check below: every finished cargo run now records predicted against observed in the per-host store, `describeKindReportV1` prints it (en/de). If the covered share falls under what is acceptable, `aggregateQuantileBasisPoints` in `kind-predict/schema` is the one knob (not a ratchet: it only moves the quantile).

## 2. Inventory (b): gates that can refuse for resources

| Gate | Refuses when | Verdict now | Numbers / action |
|---|---|---|---|
| host-capacity gate `memoryNeverFits` | least need above (total - floor) x budget | CONFORMANT (refuse only above an idle machine), message carries total, floor, capacity, needed | keep |
| `memoryStarved` / `memoryWaitedOut` | only an infeasible request (above the idle-machine budget) that waited `starvedMilliseconds` | CONFORMANT | keep |
| `memoryUnreachable` | foreign memory leaves `possible` under the least need for `unreachableMilliseconds` | VIOLATES (the machine is not idle: foreign memory is transient) | decision `alone`/`exclusive` of the new table applies; hunk in `🎫️gate/🟦️.ts` lines ~415-417; the gate file is in H445/rebase, so not edited here |
| `ancestorHolds` | enclosing command holds memory and waits for this one | VIOLATES (parent could grow/yield) | same file, same reason; follow-up: shrink the parent grant instead of refusing |
| `attaches` 32 cap, `files`, `pressure-warn` (soft reasons) | never refuses, waits without bound and without escalation | VIOLATES the bound: 19:00 to 01:13 stall on 32 images | wait must carry a typed bound and reclaim leaked images (H440/sweep) before a long wait; table gives the bound (120 s) and the exclusive step |
| `notAdmittedAtOnce` (`immediate`) | deliberate non-queuing probe | KEEP | not a resource refusal for work |
| slice pool `plan-grant-unfundable` | graph cut ladder exhausted, `alone` tried | CONFORMANT (grow, cut, alone, then refuse above the host cap) + H416 funding wait | keep |
| land tests gate (`grantWait` 120 s) | file waited 120 s for a grant | H384 turns it into `expired` -> unverified -> retry later (exit 3), never a failure | conformant for wait and retry; no exclusive re-run inside the same landing (the train re-queues it) |
| test-file `capacityWaitMs` 900000 (H384) | wait expired | row `not-run (capacity)`, exit 3 | conformant |
| land slots (3) `T/🧰️scripts/land-slot/run.sh` | none, waits forever, no progress, no memory awareness | operational script, not product code | left |
| checkout-test offload (H355 stage 2) | never refuses: waits only on a predicted end within 60 s, else runs here | CONFORMANT | |
| cargo image headroom (`🍎️image/📈️grow`) | grows images | CONFORMANT (grow exists) | |

## 3. What the stage contains (21 files, 10 new)

(a) `host-capacity/📊️kind-predict` (new): schema-first (`🧬️schema`): policy (half-life 7 days, aggregate quantile 5000 bp, largest 9900 bp, 8 effective samples, bounds 512/32/64/256 KiB), measured priors (rustc 184/780, test-file 420/722, sources in the schema), store, outcome, report texts en/de. `kindAggregateV1(plan)` = sum of medians + the single largest unit's excess, `kindUnitsFittingV1`, `recordKindPeakV1`, `recordKindPeaksSinceV1` (each unit learned once), `recordKindOutcomeV1`, `kindReportV1`, `describeKindReportV1`, per-host store file `kind-distributions.json` (atomic replace, bounded, damaged = empty). Python oracle (`🐍️.py`, numpy cross-check for equal weights). 8 tests, 1433 expects: hand-computed cases, decay, 300-case seeded grid against the oracle, inverse property of the fitting, bounded store, report in both languages.
(a) wired: `cargo-grant` (new `CargoKindsV1`, `CARGO_PRIOR_KINDS_V1`, constants `unitPeakClassesMegabytes`/`typicalUnitMegabytes` and their source text deleted), `tools/run` (reads the store, bounds with `estimate.samples > 0` as learned flag, records predicted vs observed after every learnable run), repo `host-capacity` (reads the store for the planned cargo bound), `capacity/units` (median footprint, `learnCompileUnitKindsV1` teaches the store from the compile history, `readCompileUnitKindsV1`). Tests, fixtures and oracles of cargo-grant and units updated (no compatibility path).
(b) `host-capacity/🧗️grow-or-wait` (new): `growOrWaitV1(ask)` returns admit / grow / wait / exclusive / alone / refuse with typed progress (waited, bound, need, room, idle capacity, others) and the retry time; refuse only when need > idle capacity; wait bound 120 s (the land grant bound), poll 15 s; past the bound `exclusive` while others run, `alone` with the least need once nothing else of ours runs. `describeGrowOrWaitV1` en/de. Python oracle, 5 tests (600 + 12 cases against the oracle, 2000 random asks proving "refuse iff need > idle capacity", a wait always has an end, texts).

## 4. Proof (what ran where)

All on the coordinator (load 55 to 67, one process at a time), in an APFS clone overlay `SP/H447/proof` of `🧰️framework` with the stage copied over it (no link into live; `node_modules` cloned); python 3.12 for the oracles (the machine default is 3.9 without `tomllib`).
- kind-predict 8/8, grow-or-wait 5/5.
- cargo-grant: 15 of 17 pass; the 2 failures fail identically on the untouched live files in the same overlay (toolchain test: `RUSTUP_TOOLCHAIN` not set in this sandbox; the jobs test: same missing variable). Findings fixed on the way: the first version added the largest-unit excess to a learned class (heavy crate then asked 4971 MB on a host that gives 4804 MB, wait forever, test timeout): learned classes no longer get the excess.
- units: 15 of 16 pass; "the live host is read" times out under load on live too.
- Typecheck (repo tsconfig, strict, `tsc` over the 10 staged .ts files and their closure in the overlay, one process, 17 min under load 60+): 0 errors in staged or touched files; 1 error in an untouched file (storybook `engines` imports `.storybook/...`, absent from the partial overlay).
- Never ran: the land gates, the train, a worker proof, the fleet; Windows/Linux (no platform code in the change).

## 5. Not done and why

1. (b) is not wired into a gate. The three violating sites (`memoryUnreachable`, `ancestorHolds`, soft-reason waits) are in `🎫️gate/🟦️.ts`, which H445/rebase rewrites (typed waits): wiring now would conflict with the lane that is landing it. Next step after H445 lands: in the gate loop call `growOrWaitV1` with need = `hostLeastMegabytesV1`, idle capacity = (total - floor) x budget, room = `evaluation.headroomMegabytes`, others from the ledger; map `exclusive` to the existing preempt/queue-order barrier and `alone` to the existing `lone` admit.
2. The `lightUnitMegabytes` 96 and the test-file class needs (3600/6144/2304) still use authored numbers; the `test-file` prior is in the store for them.
3. Nothing reads `kind-distributions.json` for wasm32 units separately (one `rustc` kind); per-target kinds are a one-line change in the kind name once telemetry rows carry the target.
