# 🔎️ Graph Plan Ceiling Too Low

Read-only diagnosis, 2026-12-03. Paths are relative to `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/`. Line numbers are of the live files at diagnosis time (re-read before editing; the tree is shared). Nothing was run that restarts the graph read.

## 1. Where the number comes from

The text is the schema template `host-slice-owners-cut` (`🏡️resident/🧬️schema/🔣️.json:2140` en, `:2306` de), rendered from a progress decision `{key:"cut", used:level, budget:cutPolicy.levels, kind:currentMegabytes, limit:limitMegabytes}`. Placeholders: `{kind}` = worker tree MB (2322), `{limit}` = **`error.limitMegabytes`**, `{used}/{budget}` = cut level 6 of 6. The wording "MB a plan may take" is a label; the value is whatever `limitMegabytes` the failing error carried. It is NOT the plan limit.

The three emitters of key `cut` in `🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs`:

| line | error code | `limitMegabytes` is | on a 16 GB host |
|---|---|---|---|
| 142 -> 259 | `plan-cut` (guard verdict refuse) | `planLimitMegabytes` (line 43 default: `sliceCeilingMegabytesV1` = min(8192 maximum, 40% of host)) | 6553 MB |
| 258 (`cutDeeper`, line 188) | `plan-grant` readmitted too often, then `unfundable()` (line 224) | `capSeen` = **`granted()`**, the capacity-broker reservation (+grown) | varies |
| 264 | `memory-budget`/`memory-pressure`/`slice-killed` via `graphCutAfterV1` | kernel/service headroom (`headroom()`, lines 162, 165) | cgroup only, none on macOS |

1871 is not 6553, so the emitter is the **plan-grant path (258/224)**: 1871 MB is the broker grant held at that moment (`granted()`, line 107 `granted=()=>reservation.megabytes+grown-shrunk`, grant from `reserveGraphPlanCapacityV1`, `🌡️host-capacity/🟦️.ts:294`, wired in `⌨️command/🌐️host/🟦️.ts:33` `reserve:`).

## 2. Why 1871 right now: reserved-versus-observed, a shrinking broker grant

Not a static fraction, not the warden. `.cache/f/ready/workspace.log` shows the grants the broker handed this slice:

- granted 2965 / 5003 / 5047 / 4830 / 5316 / 5612 MB "(6553 MB requested)", and the reservations the worker is then held to: 2965, 2813, 2033, **1838**, 3869 MB. The worker used 3583, 3237, 2474, 2139, 4490 MB against them: "attempt 1..5 of 6" (`growth.maximum` = `maximumReadmissions`, line 258).
- The reservation is re-booked from what the host shows free at that second (`sliceBookingV1` `🧱️limit/🟨️.mjs:23`, `sliceAdmissionV1` :60, `serviceLeftMegabytes`), so it follows momentary free memory, not what the learned peak or the minimal slice needs. The live peak of this read is 4.5 GB (log) and the worker pid 97763 is at 3.28 GB RSS now.
- Live broker (`repo capacity status`): host 16384 MB, **available 5254 MB, floor 2048 MB, spare -361 MB**, swap 4847 MB used, compressed 4572 MB, pressure normal. The graph-plan job: 2436 MB reserved, 2268 observed, then **"growing: wants 1 job, 7536 MB, since 127 s"**. A minute later 1527 MB observed and 0 waiting.
- `memory_pressure` "61-69% free" counts reclaimable/compressed pages; the broker's `available` after the floor is 5.2 GB, not 10 GB, and the Claude app (3.3 GB), fleet boot.sh (1.1 GB), git fsmonitor (0.7 GB), 40+ bun processes sit beside it. The broker is therefore partly right that the host is tight; the defect is how the pool reacts to it.

So the "ceiling" is a **transient broker grant**, worked out from sampled free memory minus floor minus other reservations, shown under a label that says it is a plan limit.

## 3. What happens after step 6 of 6

`cutDeeper` (188) caps `level` at `cutPolicy.levels`. At level 6:
- line 258: `plan-grant` with `regrants > maximumReadmissions` or `needed(peakSeen) > sliceCeiling`: `goAlone()` (190-201) is tried; it needs `runAlone!==undefined`, `level==levels`, and `sliceRunAloneV1` (`🧱️limit/🟨️.mjs:37`, policy `sliceRunAlone` reserve 2048, ceiling 90%, headroom 115%, schema `🏡️resident/🧬️schema/🔣️.json:1865`) to say `alone`. If it says no (other loads running, or peak + reserve above 90% of host) the code reaches **`throw failure`** (the "unfundable" error, exit 75, `host-slice-grant-unfundable`). That is a refusal.
- `regrants=0` is reset only on a successful run-alone (198), and `cuts` keep re-emitting the same cut line each heartbeat (about 2 s) because `level` cannot grow: `squeezed` (264) returns undefined at max level only when `graphCutAfterV1` says so; `plan-cut` (259) sets `level=error.cutTo` and loops. So the observed log is a **loop of re-admission at max cut level**, each time with a freshly shrunk reservation, that ends in refusal if `goAlone` is denied.
- Convergence: it cannot converge while the worker needs more than the momentary grant. A minimal slice needs about 2.3 GB, rising to 4.5 GB, and the broker re-books 1.8 to 3.9 GB. Cuts reduce projects per wave, not the fixed cost of the parent (the lean plan counts parent 3200 MB, `🧠️memory/🪜️plan-stage/🟨️.mjs`, `leanSliceV1`), so deeper cuts cannot make it fit under 1871.

## 4. Root cause

1. **Booking from instantaneous free memory**: the grant for a slice is derived from the host sample at admission/re-admission (`sliceBookingV1`, `sliceAdmissionV1`, the `reservation.grow` path at 106-112 and `grow` ask clamp line 108) instead of from the measured peak of this very worker (`entry.treePeakMegabytes`, `learned`). A worker already measured at 4490 MB is re-admitted at 1838 MB.
2. **The 115% over-grant trigger** (`overGrantBasisPoints` 11500, line 134) kills the worker (`plan-grant`) whenever usage exceeds grant by 15%, even though the growth request is still pending ("growing, wants 7536 MB, since 127 s"): the pool kills the load instead of letting it wait while suspended (`pause("SIGSTOP")` at 110 exists only for the in-pool grow path, not for the over-grant kill).
3. **Cut and re-admit both treat a transient grant as a ceiling**: `cutDeeper` (188, 258) converts "the broker has no memory this second" into "do less work", discarding `peakSeen`, `capSeen` and `readmitMegabytes` (line 188 resets them to 0), so the next attempt learns nothing.
4. **Mislabelled message**: `host-slice-owners-cut` says "a plan may take" for a grant value, hiding the cause.
5. **Final fallback is a refusal** (258 `throw failure`, exit 75) rather than wait/grow/run alone. Violates the rule "every gate waits, grows or runs alone and never refuses while the host can satisfy it".

## 5. Fix plan (no compat layer, handcrafted)

All edits in `🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs` and `🧱️limit/🟨️.mjs` unless noted; policy values in `🏡️resident/🧬️schema/🔣️.json` (`sliceGrantGrowth`, `sliceRunAlone`), no new constants in code.

1. **Measured booking floor** (`sliceBookingV1`, `🧱️limit/🟨️.mjs:23`): add input `measuredPeakMegabytes` (the largest `treePeakMegabytes` seen in this `execute`, i.e. `peakSeen`, plus the learned peak). The booking and any re-admission **never go below `ceil(measured*measuredBookingBasisPoints/10000)`**; the admission waits for that amount (it is below the host's reachable amount: `sliceAdmissionV1` already clamps to what the host can ever give). Lower shrink targets (`shrink`, 134 area) the same way.
2. **Wait, do not kill, on over-grant** (lines 133-134): when usage exceeds the grant and a grow can be asked, ask `max(measured*headroom - granted, minimum)`, `pause("SIGSTOP")` like `grow` (106-112), and resume on grant. `plan-grant` becomes only "the broker refused for good" (growth denied after `waitMilliseconds` and `cooldown`).
3. **Keep what was learned across a cut** (`cutDeeper`, line 188): do not zero `peakSeen/capSeen/readmitMegabytes`; a cut triggered by `plan-grant` (grant-limited, not plan-limited) must raise `readmitMegabytes` to `peakSeen*headroom` so the next admission asks for the measured amount and waits for it.
4. **Terminal state = run alone or wait, never throw** (258, 224): replace `throw failure` by: wait in the queue (the existing `alone-waiting` beat, 193-195) until `sliceRunAloneV1` is satisfiable; if the host can never satisfy it (peak + reserve above host * ceiling), only then fail with the existing unfundable message, naming the machine's real ceiling and the measured peak. Add a bounded, progress-reporting wait (`growth.admissionWaitMilliseconds`) so cancellation works.
5. **Honest message** (`host-slice-owners-cut` en/de): split the template by cause: `host-slice-owners-cut` (plan limit, `limit` = `planLimitMegabytes`) and a new `host-slice-owners-cut-grant` whose text says "the capacity grant of {limit} MB (the host has {available} MB free)"; the emit sites 258/259/264 choose the key by `error.code`.
6. **Do not cut below one wave at max level**: `cutDeeper` at `level==levels` must not re-emit; emit once per level and then print `alone-waiting` heartbeat instead of the same cut line every 2 s.
7. **Broker side** (`🌡️host-capacity`): a graph-plan job that has a measured peak gets its growth ahead of newly arriving quiet/idle requests (`quiet` 512 MB reserved is fine); count compressed/swap-backed pages the same way for floor and available so spare -361 is not reported while pressure is normal; keep the 50% per-session budget but let a lone interactive session take the whole host above the floor.

### Tests (test first)

- `🏡️resident/🧪️tests/✂️cut-load/🟦️.ts` extend: a pool with a fake broker whose grants are 2965, 2813, 2033, 1838, 3869, 4290 MB and a worker that uses 4490 MB: expect no `plan-grant` kill below the measured peak, no refusal, completion after the broker reaches 4.5 GB, at most one cut line per level.
- New `🏡️resident/🧪️tests/🧷️grant-floor/🟦️.ts`: `sliceBookingV1` never returns less than `measured*1.15` when the host can give it; returns the host-reachable maximum when it cannot; shrink never goes below measured.
- New `🏡️resident/🧪️tests/🏃️run-alone-wait/🟦️.ts`: at level 6 with `sliceRunAloneV1` initially false then true (other load ends), the pool waits (cancellable, progress beats) and runs alone; it throws unfundable only when the peak can never fit.
- Schema/message test: both templates render for en and de with every placeholder, and the key follows the cause (`plan-cut` -> plan limit, `plan-grant` -> grant).
- **Language-agnostic fixture** `🏡️resident/🧪️tests/🧷️grant-floor/📋️cases.json`: a list of `{hostMegabytes, availableSeries:[...], grantSeries:[...], workerPeak, level, expect:{booking, action}}` rows with the logged numbers above (16384 host, grants 2965..5612, peak 4490, expected booking >= 5164 = 4490*1.15, action "wait" never "refuse"). Computed independently in a Python oracle (`🐍️oracle.py`, plain integer arithmetic) and in the TypeScript test, same as the existing `plan-funding` oracle pattern (`🌐️remote-execution/🛰️sidecar/🚦️ready/🧮️plan-funding/🧪️tests`); a third-party check: `hyperfine`-free, the oracle's numbers are cross-checked against the cgroup/`vm_stat` fixture of `🧠️memory/🦶️footprint/🧪️tests`.

## 6. Live state (read-only)

- `ps`: slice worker pid 97763 (bun, `-- ...`) RSS 1.74 GB at first look, 3.28 GB a few minutes later, up 3:47; pid 2000 (service/graph plan, RSS 68 MB-270 MB, up 1:21 h) holds the graph-plan grant (V4alkDWfAK1achcPfwCXNg), 2436 MB reserved, observed 2268 then 1527 MB; a second quiet request of 512 MB is held by pid 39364 (this agent).
- `memory_pressure`: 61% free (reclaimable counted); `repo capacity status`: available 5254 MB of 16384, floor 2048, spare -361, swap 4847 MB, compressed 4572 MB, load 4.59; 2 agent sessions, each budget 50%.
- Memory guard: calm; largest foreign consumers Claude 3.3 GB, fleet boot.sh 1.1 GB, git fsmonitor 0.7 GB.
- Not verified: the exact moment 1871 was logged (older line rotated out of `.cache/f/ready/workspace.log`); the attribution to `granted()` follows from the code paths and the logged reservation series (2033, 1838 MB), not from a captured 1871 line.

## Fix

Paths relative to `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/`.

Changed files:
- `🏗️composition/🌐️host/👷️slice-pool/🧱️limit/🟨️.mjs` (+ `🟨️.d.mts`): new `sliceMeasuredFloorV1`; `sliceBookingV1` takes `measuredMegabytes`/`measuredBasisPoints` and never books (or accepts as minimum) below peak x 1.15, bounded by what the host can ever give and the service limit.
- `🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs`: (1) `peakSeen`/`capSeen` kept across cuts, `cutDeeper` raises `readmitMegabytes` to the measured floor and strict admission minimum is that floor; (2) over-grant within the plan limit pauses (SIGSTOP) and waits for a pending growth, even past `growth.maximum`, and ends the worker only when growth is disabled or the broker denied it; (3) terminal `throw failure` replaced by run-alone, and refusal only when the measured need exceeds the run-alone ceiling (`refused`, naming that ceiling); (4) `cutDeeper` emits one line per level under the new key `cut-grant`.
- `🧬️schema/🔣️.json`: `host-slice-owners-cut-grant` (en, de) naming the grant; `host-slice-owners-cut` keeps the plan limit.
- New tests: `🧪️tests/🧷️grant-floor/🟦️.ts`, `📋️cases.json` (language-agnostic fixture with the logged numbers), `🐍️oracle.py` (independent Python oracle).

Tests: grant-floor (5), cut-load, grant-growth, slice-run-alone, booking, and 29 slice/cut/plan files passed with direct bun runs; final `repo test-file` result below.

Follow-ups (not done, out of scope): broker spare/compressed-memory accounting (`🌡️host-capacity`), priority of measured graph-plan growth over new quiet requests, and the `memory-budget`/`slice-killed` cut (line ~264) still uses the `cut` key with the kernel/service limit.

`repo test-file` on grant-floor, cut-load, grant-growth, slice-run-alone and booking: 5 passed, 0 failed.

### Fix 2: the shrinking reservation in the live build (gw-component-build20.txt)

Exact path from the log: every re-admission asked the broker for 6553 MB with minimum 6553 MB ("queued for 6 s") and was granted 3899 MB, 2567 MB, ... below that minimum. The cause is not `peakSeen` and not `cutDeeper`: the pool sent `floorMegabytes` = the generic 2048 MB with `queuedSinceMs`, and the broker (`🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts:447`, `relaxedOf`) relaxes a request's minimum to its floor after the head-of-line wait (60 s) or at once when the drained room is below the minimum. So any room above 2048 MB was granted, and the worker, measured at 3.7 to 4.6 GB, was over-grant killed again, restarting the read ("0 s, expected 600 s"). The broker rule is right for unmeasured loads and stays unchanged; the pool must not give a measured load a floor below its measured need.
- `🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs`: re-admission floor and minimum are `max(demanded, floorOf(peakSeen))` bounded by what the host can give (`retryFloor`, landed from a concurrent edit and verified here against the six logged numbers). New: an over-grant within the plan limit now parks the worker stopped through up to `sliceGrantGrowth.patientDenials` (3, schema) denied growths, retrying after each cooldown, instead of ending it; so waiting for capacity no longer restarts the read.
- `🧬️schema/🔣️.json`: `sliceGrantGrowth.patientDenials`.
- Tests: `🧪️tests/🧷️grant-floor/🟦️.ts` replays the six logged pairs (3712/2379, 4622/3899, 1999/1733, 2710/2264, 2259/1892, 3313/1875) from `📋️cases.json` `replay`, expected floors 4269, 5316, 2299, 3117, 2598, 3810 computed by `🐍️oracle.py`; the ask minimum and floor of each re-admission must reach them. `📈️grant-growth` deadlock test sets `patientDenials:0` for its kill-after-denial contract.
- Broker (`🌡️host-capacity`, `📏️decision`): not changed; spare/quiet accounting is not the cap here.
- Tests: direct bun run of grant-floor (6), cut-load, grant-growth, slice-run-alone, booking: all pass. `repo test-file` passes cut-load, grant-growth, slice-run-alone and booking; for grant-floor it ran against a stale snapshot copy (the repo-3 snapshot kept the old oracle.py, cases.json and schema json, so 3 tests fail there), not a code failure.
