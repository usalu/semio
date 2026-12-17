# Double admission of `repo capacity run` (adbl31)

## Finding
Two budgets admitted one job:
- Scheduler (`🗓️scheduler/🟦️.ts` decideTick `fits`): budget = total - floor; live check `reserve + 512 <= availableMegabytes` (raw MemAvailable).
- Gate (`🌡️host-capacity/📏️decision`): spare = available - light lane - floor - pressure charge - reserved-not-yet-resident.
The scheduler ignored the light lane and the charge and the unresident reservations of its own running jobs, so it started jobs the gate then held ("short by 502 MB"), and two admitted jobs could both wait at the gate. The gate handover (`🎫️gate/🤝️handover`) is restart-only (parked grants), not a scheduler-to-gate grant, so it was not the right seam.

## Fix (one budget model; scheduler counts exactly what the gate gives out)
- New pure module `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧮️scheduler-room/🟦️.ts`: `hostSchedulerRoomV1(policy, {total, available})` -> `budgetMegabytes` (total - floor - light lane) and `spareMegabytes` (decision's own `hostSpareTermsV1`). Policy comes from the one build policy (`hostCapacity`).
- `🗓️scheduler/💾️store/🟦️.ts` `defaultSchedulerHostV1` uses it (budget and available = gate spare).
- Tick (TS `🗓️scheduler/🟦️.ts`, Rust `⏱️tick/🦀️.rs`, Python oracle `🧪️tests/🐍️.py`): a job fits only if `unresident + reserve + headroom <= spare`, where `unresident` = reservations of running jobs started less than `residentGraceMs` ago (the gate's "reserved but not yet resident").
- Schema `🗓️scheduler/🧬️schema/🔣️.json`: `availableHeadroomMegabytes` 512 -> 0 (spare already carries the margins), new `residentGraceMs` 120000.
- No new user messages (en/de not needed). No decision/light-lane/loan-hold files of acap29 touched.

## Tests
- `🧮️scheduler-room/🧪️tests/🟦️.ts` + `🔣️.json` (language-agnostic cases, e.g. 15845 total / 9203 avail -> spare 4498, budget 11140; 10203 avail -> spare 5498).
- Scheduler corpus `🧪️tests/🧫️fixtures/🔣️.json` +3 scenarios: admitted job within spare starts at 0; two jobs (5000+3000, spare 6000) never both start (second at 1000); 3000+2000 start together. (File was reindented by the JSON writer.)
- Updated the budget test (independent Python now also subtracts the light lane).
- `repo test-file` scheduler tests: 43 pass (incl. seeded Python oracle); scheduler-room test: 1 pass.

## Caveats
- A lone job larger than the spare still starts alone at the scheduler (deadlock guard `running.length===0`); the gate then honestly waits (5000 MB with 4498 MB spare is real shortage, the light lane is by design off limits to heavy jobs). With available 9203 MB / lane 1536 / floor 3169 a 5000 MB job cannot start until 502 MB more are free.
- Rust tick change not compiled (no heavy builds); mirrors TS/Python. Reaches commands via SEMIO_REPO_SEAL=promote.
- Small hosts: the decision caps the lane deduction in spare (case `small-host-lane-capped-by-the-decision`) while budget subtracts the full lane.

## Rust tick (follow-up)
- Test: `🗓️scheduler/🧪️tests/⏱️tick/🦀️.rs` `extra_planning_admission_matches_scenarios` reads the same shared fixture `🧪️tests/🧫️fixtures/🔣️.json` as TS and Python. I added the three new scenario ids to its id filter and made it pass each scenario's `availableMegabytes` (default 16384) to `tick::apply` (it was a fixed 16384, which would have ignored the spare).
- Crate: `🧪️tests/🧿️companion/📦️packages/🦀️rust` (semio-framework-repo-scheduler-tests). Command: `eng13-test-ret.sh 🗑️generated/adbl31-rust.log 3000 --manifest-path <that Cargo.toml> extra_planning_admission`.
- Status: NOT yet run to completion. After about 20 minutes the run is still "Queued in the scheduler at position 1" (log has no `exit ` line), so the Rust change is uncompiled and untested. Rerun the command above once the queue drains.
