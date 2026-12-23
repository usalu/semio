# 🧮️ Unit memory wait: tempfail after 120 s while nobody waits for the locks

State 2026-12-23: source changed, TypeScript partly tested, Rust partly tested, nothing installed.

## Cause, with numbers

- The unit history key ignored the emit kind. A `check --test` unit (`…|host|dev|lib`) was forecast from codegen `cargo test` peaks: `2d_diff` 3175 MB, `pin_slot` 3258 MB, `mut_any` 3191 MB (about 3.8 GB predicted), against a 1914 MB grant. Spare memory was -379 MB, so the growth could not be served.
- What a check needs: lib check 324 / 284 / 223 MB. The twin `grid2d_diff` test check measured 334 MB.
- `cargo-peak-hints/semio-hub-wfc.json` (6139 MB, 13 December) priced every `--workspace` run, because such a run names no package and took the largest record of the machine. This caused the 6.6 to 7.3 GB asks. It did not cause the unit refusals.
- Inside one build: sibling lib and lib-test units. One held the only compile slot while it queued at the broker for memory, the other waited 120 s for the slot. The build was alone.
- A head-of-line or prioritised waiter held back the growth of running grants.
- The three history rows of the refused units were removed by the coordinator at 03:19 (backup kept).

## Change

1. Growth of a running grant is admitted when it fits, before any waiting request, a prioritised one included (`📏️decision`, TypeScript and Rust).
2. A build gives up after 120 s only when its build directory is shared (another build can wait for its unit locks). On a pooled lane it keeps waiting and says so in EN and DE. Contract: `Policy.unitLocks`.
3. Metadata units have their own history key segment (`metadata`) and are never component finals.
4. Peak hints are kept per package and kind (`cargo-peak-hints/<metadata|linked>/`). A workspace is priced at the largest record over the packages of the `Cargo.lock` of its `--manifest-path`; without a record the subcommand default applies. Old top-level records are no longer read.

## Tests

| Test | Result |
| --- | --- |
| unit-locks (TS + Python) | 6 pass |
| metadata-unit (TS + Python) | 2 pass |
| head-growth (TS + Python) | 2 pass |
| top-mark (TS + Python) | 3 pass |
| unit-cache refused-unit | 18 pass |
| hold-and-wait / head-of-line / growth-barrier | 17 / 11 / 2 pass |
| tempfail / deadlines | 11 / 10 pass |
| admission `🧪️tests/🟦️.ts` | 19 pass, 2 fail (real Cargo, "Compiler partition custody refused") |
| cargo-grant, selection-quote, selection-peak | 25 / 2 / 2 run, no failure reported |
| peak-hint oracle | consistent |
| admission grant-timeout | rerun: 1 pass, 4 fail (see below) |
| admission growth | 19 pass, 2 fail, both shown without the change (see below) |
| admission pressure | test unit adjusted, NOT run |
| selection-peak (TS + Python, fetch keeps its measured peak) | 2 pass |
| Rust `semio-framework-capacity-decision` (head-growth and top-mark included) | 49 passed, 0 failed, exit 0 |
| Rust scheduler (embedded) / cargo-grant / capacity command | 37 / 25 / 30 pass |
| Rust broker | third run 40 pass, 12 fail, none from this change |
| Rust gate selection | third run: all pass (40 of 40 with admission) |

The peak-hint tests were written before the code, but their failing run never started (no sealed group, exit 75), so red-before-green was not observed for that part.

## Remaining failures, read against their code (no builds)

Dates are commit dates of the squashed history; `repo claim who` names nobody for the broker. "Binary" is the installed one of 12-22 10:51.

Rust broker, 13:

| Test | Expectation | Code that should meet it | Newer | Verdict |
| --- | --- | --- | --- | --- |
| `checked_growth::growth_port_requires_the_exact_owned_wrapper_birth` | row "the current Cargo process" gets no unit | `issue_unit` requires `process_tree_relation == Inside` (`🔖️attempt/🦀️.rs`); the root against itself is `Same` (`🌿️lineage`) | test and code both 12-21; the test never compiled | Test fault: its fake predicate answers yes for the root itself. Production refuses it. Code untouched by this change. |
| `warden::cold_bootstrap_and_lost_telemetry_follow_the_publication_sequence` | `🔣️warden.tsv`: a stale publication from before the broker start gives `bootstrap` | `Monitor::observe` gives `lost` | code and `🐍️warden-oracle.py` 12-20, tsv 12-17 | Stale vector: the oracle reproduces the tsv only with `--previous`. The code holds new units, which is the safe side, and is in the binary. |
| `the_embedded_admission_subset_equals_the_full_schema` | broker `available.description` is part of the admission schema | admission schema lacks the cold-bootstrap sentence | broker schema 12-21; the sentence was never in the admission schema | Same half-arrived change as above, text only. |
| `the_broker_laws_equal_the_typescript_vectors` | frozen, 0 actual, 0 budget: thaw | Rust `admission_frozen` lacks `budget > 0`; TypeScript has it | vector and TypeScript 12-17, Rust law from 12-09 | Old real gap in Rust: with a zero budget a frozen broker stays frozen. In the binary already. One-line fix, not made. |
| 9 x `growing::*` | a queue line carries `growing` or `progress` | the broker sends `{"v":1,"op":"verdict","admitted":false}`; the wrapper matches that exact line; `VerdictV1` forbids more fields | test line 12-20; no code ever had the fields | Test ahead of its protocol. The assertion is the first answer read, so what follows it is unverified. |

Admission TypeScript, 7 (grant-timeout 4 of 5, growth 3 of 21 before the fix below):

- The units now state `emitsLink: true`, so key and hint are what they were before this change. `git diff d9a463a0 -- 🟦️.ts` shows only the key segment, the hint directory and another worker's `unitOutputNamesV1`.
- grant-timeout expects measured peaks as hints; `leaveHint` has written forecasts and nothing on `done` in every commit since the test arrived (95907161, 12-17).
- Grant-timeout since rerun with the key change reverted: same 4 failures (the hint directory per kind stayed in place).

Ownership and cold bootstrap: neither is a fault that could harm running builds, and an install changes neither.

## Three growth failures, settled

Evidence: the three tests were run with my two broker changes reverted in memory (bun preload that rewrites `unitKeyV1` and `componentFinal`; `git diff d9a463a0 -- A/🟦️.ts` shows nothing else of mine that touches behaviour besides the hint directory). All three fail identically, so none comes from this change. The test text is unchanged since a4148354, and `growParent` and the room rule of `decideGrantGrowthV1` are the same in 95907161, a4148354, cb12bded and d9a463a0. Earlier history is squashed, so whether unsquashed code once passed them is unknown.

| test | finding |
|---|---|
| paid balance | real defect, not a regression: the `grown` line printed the needed size instead of the paid one (2048+560=2608 expected, 4605 printed). Booking and remainder were correct. Fixed: the line prints grant + paid. |
| unreadable host sample, wait and resume | test ahead of code. The broker never held an acquisition back for a missing sample; `room` is unlimited then and the host queue, which measures itself, decides. The growth contract (`bounds`, `growth` in the schema) asks for exactly that and names no sample rule. Not changed. |
| unreadable host sample, disconnect | same cause. Not changed. |

Growth file after the fix: 19 pass, 2 fail (the two unreadable-sample tests). The four grant-timeout failures also occur with `unitKeyV1` and `componentFinal` reverted (1 pass, 4 fail).

Freeze law: Rust `admission_frozen` now thaws at a zero budget like TypeScript (broker `🦀️.rs`). The vector test passes.

## Install

`repo run repo-mcp:install` (release build, queued with priority `top`). Do not run it before the Rust tests pass.

Running and waiting `repo` processes keep their content-addressed binary, nothing is killed, and they keep the old rules until relaunched. New launches use the new one. The graph service restarts onto it. A fleet machine's daemon keeps its binary.

TypeScript changes are already live for new launches. Until the install, the installed broker writes hints in the old layout, which TypeScript sizing (`repo capacity run`, ready stages) no longer reads.

## `test-file` reserves 2048 MB and uses about 230 MB (diagnosis only)

The 2048 MB grant is of operation `command` (`shape: fixed`, `fixedMegabytes: 2048`, `minimumMegabytes: 1024`), not `test-file` (768 / 512 MB, own history 175 to 563 MB). A fixed operation only learns upwards (`hostTaughtFixedMegabytesV1`: the larger of the flat value and the measured peak), and the class `command` mixes unrelated scripts. Not changed here.

## Unproven

- The two fixes after the first Rust run (fetch peak, broker socket test).
- `cargo fetch` keeps its measured peak through `Policy.peakHints.unitlessSubcommands`.
- 334 MB for wfc 2d test checks is taken from the grid2d twin.
- A shared build directory still gives up without seeing a real waiter.
- The Rust broker still holds the compile slot while it queues for memory.
- Workspace runs start with default units until new records exist.
- `repo test-file` could not seal at 03:46: `📡️replication/🟦️.ts` imports a `🫧️blob/🟦️.ts` that was not there (another worker's change).

## Changed files

Paths are under `🧰️framework/`.

`A` = `🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission`

- `A/🟦️.ts`, `A/🦀️.rs`, `A/🔁️tempfail/🟦️.ts`, `A/🧬️schema/🔣️.json`
- `A/🧪️tests/🔐️unit-locks/{🔣️.json,🐍️.py,🟦️.ts}` (new)
- `A/🧪️tests/🪶️metadata-unit/{🔣️.json,🐍️.py,🟦️.ts}` (new)
- `A/🧪️tests/{📈️growth,🧱️grant-timeout,🌡️pressure}/🟦️.ts`

`H` = `🔨️modules/🏃️process/🏗️build/🌡️host-capacity`

- `H/📏️decision/🟦️.ts`, `H/📏️decision/🎫️queue/🦀️.rs`
- `H/🧪️tests/⚖️head-growth/{🔣️.json,🐍️.py,🟦️.ts,🦀️.rs}`
- `H/🧪️tests/📌️top-mark/{🧫️fixtures/🔣️.json,🐍️.py,🟦️.ts,🦀️.rs}`
- `H/🦀️cargo-grant/{🟦️.ts,🦀️.rs,📈️peaks/🦀️.rs,🧬️schema/🔣️.json}`
- `H/🧪️tests/🦀️cargo-grant/{🟦️.ts,selection-quote.test.ts,🐍️oracle/peak-hint.py,🧫️fixtures/peak-hint-lineage.json,🧫️fixtures/🔣️.json}`
- `H/🎫️gate/🚪️selection/{learning.rs,🧪️tests/quoted-ask.rs}`

Other

- `🔨️modules/🏃️process/🧰️tools/🏃️run/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛰️broker/{🦀️.rs,🧪️tests/🦀️.rs,🧪️tests/🌱️growth/🦀️.rs,🔖️attempt/🧪️tests/🔌️growth.rs}`
- `🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/{⏳️admit/🟦️.ts,🔁️refused-unit/🟦️.ts,📜️script.ts,📜️core.ts,🧬️schema/🔣️.json}`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/⌨️command/🏃️run/🦀️.rs` (test call sites)

## Final Rust run and install (23 December)

Third Rust run (freeze fix included): capacity-run-request (cargo-grant) 25 of 25, capacity-run-admission (gate selection) 40 of 40, broker 40 passed and 12 failed. The 12 are the known ones: 9 `growing::*`, ownership, warden cold bootstrap, embedded schema subset. Admission pressure: 5 of 5.

Installed with `repo run repo-mcp:install` on the coordinator's go-ahead: exit 0, generation `81fa7587…` published 06:31 (before: `5030672b…`). New launches (`test-file`, `mcp`) run the new binary. Cargo processes 6544, 10032, 21004 and 64727 kept running on the old binary and stayed queued. The dashboard daemon (14997) keeps the old binary. The install ran about 50 minutes, mostly waiting for capacity. After it, the restarted graph service (pid 76058) books 1536 MB and uses about 390 MB; queued requests showed it as a holder.

The full tests 39336 (grid3d), 91615 (grid2d) and 97843 (wfc3d) no longer run: all three got SIGINT (exit 130) at 06:03:30, within 52 ms, during the install. I did not send it, and the install had not published its binary yet.

## What those three would ask now (by the formula, not measured)

Old request (read from the ledger, grid2d): 602 MB fixed + 6139 MB per job = 6741 MB; grant floor 2112 MB. New per-job part = max(class forecast, 1088 default, min(linked hint of this workspace, measured class peak plus margin)). The `linked` hint directory starts empty, so the 6139 MB is gone: the ask is about 2.1 GB (the floor) and up to about 2.7 GB if the class forecast is above the default. Once new builds leave linked hints for packages of these workspaces, it can rise again, bounded by the measured peak of `cargo:test:workspace` (samples up to 6554 MB, a class shared by all workspaces).


## Follow-up: the up-front request of a whole-workspace run (23 December, afternoon)

Cause: the sizing booked `fixed + max(class forecast, min(measured linked peak of the workspace closure, measured class peak))` and required all of it before the first unit (wfc3d 4,899 MB, grid2d 5,027 MB, bitmap 4,875 MB). The reduced start (1,647 to 2,112 MB) applied only after the head-of-line time or when the host could never hold the full size. The head of the line reserved that requirement, so smaller runs behind it waited.

No switch, variable or argument in `repo cargo` changes this. `repo capacity run --memory=<MB> -- repo cargo …` was probed and is not verified (the probe did not reach the nested Cargo within 7 minutes), so it is not written into `wfc-cargo.sh` or `frozen-copy.md`.

Change (Rust needs an install; the TypeScript paths are live):
- The measured unit peak is no longer part of the price (`unitless_peak` / `cargoUnitlessPeakV1`; a subcommand that compiles no unit keeps its measured run peak).
- A request requires only the orchestrating process plus one unit of its subcommand (`minimumMegabytes`), books more when that is free and grows per unit.
- Measured peaks stay on disk. Nothing reads them for sizing any more; the reader `peak_hint_of_lineage` / `cargoPeakHintOfLineageV1` is now used only by tests and should be removed or given a use.

Tests (vector `reduced-start.json` with Python oracle): cargo-grant TypeScript 24 pass, selection-peak 2, selection-quote 1, unfittable-request 1. Red before the change: 3 fail. Host-capacity main file 56 pass, 1 fail (Ajv strict mode, `footprintUnknown`, not touched here). `🚀️offloadable` does not load (imports `cargoOffloadAllowedV1`, which does not exist). Rust run: queued.

Not changed:
- A request whose first unit the host cannot hold even when idle is still refused after the unreachable time. Serving it would mean booking below the first unit or below the floor.
- Overtaking and its bound are the existing queue rules; with the head requiring one unit they were not changed.

Second pass of process 921: the only rerun inside one process is the retry after a warden cancel (`settle_with_retry`), which repeats the whole workspace. 7 of 960 recent runs had a second pass. The first pass shows a test failure and no compile failure, and no cancel record of it is left, so the trigger is unproven. With this change a retry asks for one unit, not the measured peak. Skipping the retry when all tests ran needs the outcome of the first pass, which the capacity command does not read; not done.
