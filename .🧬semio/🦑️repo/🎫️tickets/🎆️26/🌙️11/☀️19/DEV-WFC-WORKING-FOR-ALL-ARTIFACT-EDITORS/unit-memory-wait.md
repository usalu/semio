# 🧮️ Unit memory wait: tempfail after 120 s while nobody waits for the locks

State 2026-12-23: source changed, TypeScript partly tested, Rust partly tested, nothing installed.

## Installed, 24 December 07:22: generation `95ef8ee3…`

This section is current; everything below is history.

- Binary `34a0db80f894c253…`, release mode, built from the live tree and activated with `unit-memory-activate/📜️script.ts activate` (every installer check; no daemon staging, no fleet publication by an installer, no graph service start). `.cache/b/r/m` stayed 92649592.
- **Way back:** generation `81fa7587…` is still in `~/.local/share/semio/repo/g/`; the command under "Way back" below.
- **Checked:** `capacity status` readable by the new and the old binary; `metadata` call through `wfc-frozen.sh` exit 0; `repo test-file` 1 pass; decision crate 52 of 52; cold-ceiling vector in Rust and TypeScript 1 of 1.
- **Do not** run `repo replica run` with this binary (blocker `g1-m20-475`).
- **Build command:** `SEMIO_BUILD_MODE=release` is required, without it a prototype binary is built.
- **Bug found by the case of 06:17:** Rust `lend_lane` counted the growing grant as another run holding memory and never lent the light lane to its own growth; TypeScript excludes it. Fixed, shared vector `🧪️tests/🧮️growth-from-measure` (7,480 MB available, growth 3,540 MB; admitted from 6,816 MB).
- **Limit, unchanged:** the decision does not count the part of the parent grant that is not resident yet, so available memory can fall below the floor while such a unit compiles.

## For the next installer (state 23 December, evening)

This section is current; the older "Install" sections below are history. Do not use `repo run repo-mcp:install` (it moves the build store, blocker `g1-m20-541`).

- **State:** all changes are in the shared tree and nothing of them is in a binary. TypeScript is live for new launches; the Rust side needs an install. Active generation: `81fa7587…` (published 06:31, holds the first round of this work, not the later follow-ups). `.cache/b/r/m` inode 92649592.
- **Tests passed:** Rust decision, run request and run admission 123 of 124, then the one failed fixture fixed (backing model and pressure charge 4 of 4). TypeScript pressure charge 5 of 5, growth loan 14 of 14 and the other affected files. Still failing and not from this work: blockers `g1-m20-578` (four TypeScript files), `g1-m20-523` (broker). The Rust tests of the other machines' changes that a build would take in were not run.
- **Steps:**
  1. `python3 <ticket>/unit-resolve.py` must report `0 gaps` (at 18:50 it reports two missing `companion` test crates of the framework workspace). Note `stat -f %i .cache/b/r/m`.
  2. From the checkout root: `SEMIO_LANGUAGE=en repo capacity run --memory=2457 --jobs=2 -- repo <ticket>/unit-memory-activate/📜️script.ts build`. `unit-build-when-room.sh` does the same and puts the request first in line; use it only with a go-ahead.
  3. `SEMIO_LANGUAGE=en repo <ticket>/unit-memory-activate/📜️script.ts activate`. This command has never been run. It performs the installer's checks and publishes; no daemon staging, no fleet publication, no graph service start.
  4. `repo capacity status` answers, running builds continue, a new small run uses the new calculation, the inode is unchanged.
- **Way back** to `81fa7587…`: the command under "Way back" below.
- **Why it has not passed:** blocker `g1-m20-610`. Any write to a source of the CLI or to `Cargo.lock` during the 10 to 30 minutes of the build aborts it.
- **After installing:** do not run `repo replica run` with the new `repo` (blocker `g1-m20-475`).
- **Open:** the compiler settings measurement for the large editor test parts, and an install script that does not end with a graph service start.

## All files changed in the shared tree (ticket summary)

Changed by this work (unit-memory):

- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🦀️.rs`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔁️tempfail/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧬️schema/🔣️.json`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/🔐️unit-locks/🔣️.json`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/🔐️unit-locks/🐍️.py`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/🔐️unit-locks/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/🪶️metadata-unit/🔣️.json`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/🪶️metadata-unit/🐍️.py`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/🪶️metadata-unit/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/📈️growth/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/🧱️grant-timeout/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/🌡️pressure/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🦀️.rs`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🎫️queue/🦀️.rs`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/📜️protocol/🦀️.rs`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🤲️lend/🦀️.rs`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🧭️run/policy.rs`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🧭️run/🧪️tests/cargo-tools.json`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🧭️run/🧪️tests/🦀️.rs`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🦀️cargo-grant/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🦀️cargo-grant/🦀️.rs`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🦀️cargo-grant/📈️peaks/🦀️.rs`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🦀️cargo-grant/🧬️schema/🔣️.json`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🚪️selection/learning.rs`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🚪️selection/🧪️tests/quoted-ask.rs`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/⚖️head-growth/🧫️fixtures/🔣️.json`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/⚖️head-growth/🐍️.py`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/⚖️head-growth/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/⚖️head-growth/🦀️.rs`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/📌️top-mark/🧫️fixtures/🔣️.json`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/📌️top-mark/🐍️.py`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/📌️top-mark/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/📌️top-mark/🦀️.rs`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/⛓️growth-loan/🧫️fixtures/🔣️.json`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/⛓️growth-loan/🐍️.py`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/⛓️growth-loan/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/⛓️growth-loan/🦀️.rs`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/💳️pressure-charge/🔣️.json`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/💳️pressure-charge/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/💳️pressure-charge/🦀️.rs`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/💳️pressure-charge/🐍️guarantee.py`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🗜️backing-model/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🗜️backing-model/🦀️.rs`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🎟️lane-loan/🌱️growth.test.ts`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🎢️ramp-slots/🧫️live-sample.json`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🏞️broker-spare/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/📐️elastic-largest-fit/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/📐️elastic-largest-fit/🦀️.rs`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🧾️blockers/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🧾️blockers/🧫️fixtures/placeholder-guard.json`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🪨️unit-peak/🧫️fixtures.json`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🦀️cargo-grant/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🦀️cargo-grant/selection-quote.test.ts`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🦀️cargo-grant/selection-peak.test.ts`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🦀️cargo-grant/🐍️oracle/peak-hint.py`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🦀️cargo-grant/🐍️oracle/selection-peak.py`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🦀️cargo-grant/🐍️oracle/reduced-start.py`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🦀️cargo-grant/🧫️fixtures/peak-hint-lineage.json`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🦀️cargo-grant/🧫️fixtures/selection-peak.json`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🦀️cargo-grant/🧫️fixtures/reduced-start.json`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🦀️cargo-grant/🧫️fixtures/🔣️.json`
- `🧰️framework/🔨️modules/🏃️process/🧰️tools/🏃️run/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/⌨️command/🏃️run/🦀️.rs`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛰️broker/🦀️.rs`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛰️broker/🧪️tests/🦀️.rs`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛰️broker/🧪️tests/🌱️growth/🦀️.rs`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛰️broker/🔖️attempt/🧪️tests/🔌️growth.rs`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/⏳️admit/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🔁️refused-unit/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/📜️script.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/📜️core.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧬️schema/🔣️.json`

Fetched unchanged from g1-m07 (not my work, see `taken-from-g1-m14.md`):

- `🧰️framework/🔨️modules/🧵️job/🚧️turn-verdict/🦀️.rs`
- `🧰️framework/🔨️modules/🧵️job/🚧️turn-verdict/🧬️schema/🔣️.json`
- `🧰️framework/🔨️modules/🧵️job/🚧️turn-verdict/🧪️tests/🦀️.rs`
- `🧰️framework/🔨️modules/🧵️job/🚧️turn-verdict/🧪️tests/🟦️.ts`
- `🧰️framework/🔨️modules/🧵️job/🚧️turn-verdict/🧫️fixtures/🔣️.json`

Ticket folder: `unit-memory-wait.md`, `unit-memory-activate/📜️script.ts`, `unit-build-when-room.sh`, `unit-resolve.py`, `unit-tree-watch.py`, `unit-argv-capture.py`, `unit-placement-probe.ts`; appended to `frozen-copy.md` and `taken-from-g1-m14.md`.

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

## Follow-up: compressor charge on macOS and runs that wait only for growth

### Cause
- The sampler credits no compressor page as available on darwin, but the decision still took the credited share back while pressure was normal: 750 basis points, 1228 MB on the 16 GB host. Now nothing is credited or taken back on darwin (decision in TypeScript and both Rust copies, TypeScript sampler like the Rust one). Swap above its tolerance is still charged.
- Two runs that each waited only for their own growth blocked each other. After the 120 s deadlock window one of them now keeps its booking (prioritised, else oldest); the others are booked at what they hold. Nothing is preempted or cancelled.

### Tests
- TypeScript: pressure charge 5/5, growth loan 14/14.
- Rust (decision, run request, run admission): 123 of 124; the one failure was the backing-model fixture that named darwin for a credited sample. After the fixture change backing-model and pressure charge: 4/4.

### Install without moving the build store (decided by the coordinator)
`repo run repo-mcp:install` is not used: it plans Nx storage and ends with a graph service start, and either one renames `.cache/b/r/m` while it holds no image.

1. Note `stat -f %i .cache/b/r/m` (before: 92649592).
2. In `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp`: `SEMIO_LANGUAGE=en SEMIO_BUILD_MODE=release repo ./📜️script.ts build`.
3. From the checkout root: `SEMIO_LANGUAGE=en repo <this ticket>/unit-memory-activate/📜️script.ts activate` (every check of the installer and the publish command; no daemon staging, no fleet publication, no graph service start).
4. Check: `repo capacity status` answers, running builds continue, a new small run uses the new calculation, the folder number is unchanged.

Why the build leaves `.cache/b/r` alone: the direct script launch opens no Nx storage and no runtime-entry store; the release compile takes the registered compiler image `~/.l/3f08/x/p-16c1dec9`, and the Rust partition is opened only when that image does not resolve. It resolves (`unit-placement-probe.ts`: committed and present).

### Way back
Previous generation `81fa7587a7212b3eb2ed07de3191c7e8eee03f82149bead218e8366f8e1097a1` stays on disk. To select it again (not executed):

```sh
~/.local/share/semio/repo/g/81fa7587a7212b3eb2ed07de3191c7e8eee03f82149bead218e8366f8e1097a1/repo --semio-publish-installation 9ac6b1e8d6345328fc738c203a9eb0bae25498945d636cce6cdcae5aa4893417 release 1cc07701628c951807e3faa16c89d24eb0cb308aa8ecb6c4d773ca6b5d9b1500 --user-path
```

### What the new build takes in besides these changes
Changed native sources since the installed cut, by modification time: broker (05:33, mine), five `Cargo.toml` files (05:51 to 08:04), sidecar and land schemas (09:33 to 13:56), CAS reclaim of packed objects (13:41), replica engine field `unchecked` with its use in publish (14:32). Each reads as complete; the Rust tests of those peer changes were not run.

### Build attempt, 23 December (not installed)
- `repo ./📜️script.ts build` refuses a launch by path ("Original parent Script process invocation required"). The build runs through `<this ticket>/unit-memory-activate/📜️script.ts build`: the root entry `runRepoScriptMain` with the declared caller of `repo-mcp:build`, under `repo capacity run --memory=2457 --jobs=2`. The same file's `activate` replaces step 3 above.
- The build compiled and failed: `semio-framework-replica-engine` E0124, field `unchecked` declared twice (`⚙️engine/🦀️.rs` lines 70 and 139). Unchanged from 14:32 to 15:31, also in commit `efdf149e6634`; g1-server and 13 other origins hold the same bytes, g1-m03 a different large version, g1-m04 and g1-m05 an older one. No complete newer version was found.
- A clean copy cannot be built properly: the compiler image belongs to the checkout path (`repositoryShortRootV1`), so a copy needs a second 16 GiB image (19 GB free) and new stores, or an override that lets the copy borrow those of the real checkout.
- Installed generation is still `81fa7587…`; `.cache/b/r/m` is unchanged (92649592).

### TypeScript tests after the change
- Fixtures that model a credited sample now name `linux`: pressure charge, backing model, lane loan, ramp slots, broker spare, elastic largest fit, blockers, unit peak. All of these pass, as do the other affected files.
- Still failing, with the same counts before and after that fixture change: warden hold 3 of 7, essential 1 of 10. `zz-parent-grant` and `followup` fail as well; they have no compressed memory. Whether these four failed before this work is unproven.

## Open TypeScript tests: pre-existing or not (23 December, afternoon)

Method: `git archive a654c062bcc5` (22 December 16:01, before this work) into the scratchpad, `node_modules` cloned, every link pointing into the real tree removed or repointed into the copy; run with `repo tools exec --cwd=<copy> bun -- test <file>`.

| File | Before | Result |
|---|---|---|
| essential | 9 pass, 1 fail (`dependency-ensure`) | pre-existing |
| warden-hold | 4 pass, 3 fail (same three names) | pre-existing |
| followup | 10 pass, 1 fail (`e2e run, envelope declared`) | pre-existing |
| zz-parent-grant | not run in the copy (it starts `repo cargo`) | `Compiler partition custody refused: Invalid` from the installed binary; same refusal in run 20261223T013040873Z, before the install of 06:31; the same metadata call outside test-file exits 0 |

None of the four is fixed here: none is caused by this work. Reported as one blocker.

Tree watcher for the next build: `unit-tree-watch.py` in this folder.

## Second build attempt, 23 December (not installed)

The tree was consistent at 15:57. The build queued at 15:59, was put first at 16:40:58 (after the wfc2d check, pid 49409, ended), was admitted with 2457 MB and compiled 179 artifacts. It ended with exit 1, `source-drift`: `🧰️framework/🔨️modules/🧵️job/🏭️construction/🦀️.rs` was edited (17:16) during the compile. Nothing was activated, `.cache/b/r/m` stayed 92649592, the priority ended with the request. 50 sources of the CLI closure differ from the installed cut.

## Further build attempts, 23 December evening (not installed)

- 17:28: unresolved module, `🧵️job/🚧️turn-verdict` had not arrived (fetched unchanged from g1-m07, see `taken-from-g1-m14.md`).
- 17:38: the host refused the 2457 MB grant; queued again, admitted, and failed at 17:54 in `semio-framework-job`: `🧵️job/🦀️.rs` (17:45) imports six fault injection names that `🚧️turn-verdict/🦀️.rs` does not define on any machine.
- From now on the coordinator gives the gap for the next build; no priority is set. `unit-build-when-room.sh` is not to be started unasked: it queues first in line by itself.
- Nothing is activated; generation `81fa7587…` is active, `.cache/b/r/m` is 92649592.
- 18:37 to 18:46, in the gap after the grid2d run (tree complete, put first): `Original Cargo fetched registry changed during consumption`, after 5 snapshot retries. The root `Cargo.lock` was rewritten at 18:46:46; who wrote it is not known. No rustc error. Stopped after this one attempt as agreed.

## A never measured check asked for 5,569 MiB (24 December)

**Cause.** `semio_s_artifact_stdio_pdf` (host, metadata) had no history row and no sibling row, so the broker sized it by its source: `coldBaseBytes` 614.4 MiB + `coldBytesPerKloc` 40 MiB x 123.9 kloc (the lines of the modules its root reaches) = 5,569 MiB (broker `🦀️.rs`, `estimate` and `predict_peak_bytes`). Peak hint files play no part. The largest metadata unit ever measured is 1,105 MB.

**Decision (coordinator).** The unit runs the regular way: it waits for its growth (3,521 MB) and the broker admits it once grid3d's small test frees memory, which leaves a real history row. `unit-run-unbrokered.py` is not used and was not run.

**Fix, not installed.** The cold forecast of a metadata unit is held to `headroom` (1.15) x the largest measured metadata peak, once 3 are measured (`class_ceiling_bytes`, `classCeilingBytesV1`). For this case: 1,270 MiB. Linking units are unchanged.

**Tests.** `🧪️tests/🧊️cold-ceiling` (vector, Python oracle, TypeScript): 1 pass. The Rust vector test in the broker tests is written and NOT compiled or run; the Rust change itself is not compiled either. That `estimate` and the TypeScript admission call the function is not tested.

Changed: `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/{🟦️.ts,🧪️tests/🧊️cold-ceiling/{🔣️.json,🐍️.py,🟦️.ts}}`, `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛰️broker/{🦀️.rs,🧪️tests/🦀️.rs}`.

## Direct install on 24 December: stopped, only needed if the contract changes again

From 05:17 the installed `81fa7587…` refused every `repo cargo` call (`[stale-binary-contract]`, `🧰️tools/🔣️.json`). No fleet way: none of the newest darwin green receipts matched any of the five contract digests. The author took the change back at 05:31:31, so the install was stopped. Nothing was activated; `.cache/b/r/m` stayed 92649592.

**How it is run now** (from the checkout root, `SEMIO_LANGUAGE=en SEMIO_REPO_SELF_REINSTALL=off`): the four steps under "For the next installer"; check `unit-resolve.py` first; step 2 is `repo capacity run --memory=2457 --jobs=2 -- repo <ticket>/unit-memory-activate/📜️script.ts build`.

**How far it got.** Attempt 1 (05:23 to 05:43) compiled most crates and failed in the build script of `semio-framework-repo-mcp` (`catalogue rows neither exposed nor excluded: stage quickcheck`, no machine could build repo since 00:14), with `🧰️tools/🔣️.json` also drifting. One `excluded` entry for `stage quickcheck` was added to `🔌️mcp/🖼️assets/🏗️build-surface.json` and stays. Attempt 2 was stopped. The compiled units stay in the compiler image `~/.l/3f08/x/p-16c1dec9`.

**Untested.** The Rust part of the class ceiling (`class_ceiling_bytes` and its vector test), whether the build passes after the `excluded` entry, and `activate`.

## What a `repo` build publishes (24 December, read in the code)

Every build of the native `repo` (prototype and release) ends in `shareBuiltArtifactsV1` (`💻️client/🔌️mcp/🟦️.ts`): the output is stored in the fleet under its inputs (mode, source closure, toolchain). Another machine gets it only when it builds exactly the same sources in the same mode, instead of compiling them. It is not an installable generation: that needs a signed green receipt in `v1/fleet/green/<host class>`, which only the installer of a release origin writes (`requireGreenPublicationV1`). `activate` of `unit-memory-activate` does not call it. Nothing was switched off.

## Changed since the list of 23 December (add to the ticket summary)

Also changed again: the admission `🟦️.ts` and the broker `🦀️.rs` and `🧪️tests/🦀️.rs` (class ceiling). New or newly changed:

- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/🧊️cold-ceiling/🔣️.json`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/🧊️cold-ceiling/🐍️.py`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/🧊️cold-ceiling/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🧮️growth-from-measure/🧫️fixtures/🔣️.json`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🧮️growth-from-measure/🐍️.py`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🧮️growth-from-measure/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🧮️growth-from-measure/🦀️.rs`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🛤️light-lane/🦀️.rs`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/📦️packages/🦀️rust/Cargo.toml`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⚙️operations/🗜️runtime/🔣️.json (regenerated)`

`🔌️mcp/🖼️assets/🏗️build-surface.json` is g1-m15's version, taken unchanged. The ticket list of all files is the section "All files changed in the shared tree" plus this one.

## A dead network store hung every non-local command (24 December, about 09:13 to 10:01)

**Cause.** `mesh.ensure`, run before every command that is not a local native query, calls `is_file` on `<storeRoot>/…/<origin>.json`. With the NFS server gone and the volume still mounted that call never returns. `capacity status` skips the step. Reported as blocker `g1-m20-713`.

**Fallback that works with the installed binary.** `repo --repo=<a copy without .cache/f/machine.json>`; in `wfc-frozen.sh` the switch `WFC_ROOT=copy`. Its build store is the copy's own and cold.

**Fix, written, not installed.** `📚️library/🏗️build/🌐️remote-cache/🛜️store-reach`: the server is read from the mount table (never from the store) and probed on TCP (NFS 2049, SMB 445, 500 ms). The CLI entry probes before `mesh.ensure`, prints one line in EN/DE and gives the process and its children `SEMIO_FLEET_STORE_ROOT=/dev/null/semio-store-unreachable`. TypeScript: the fleet cache refresh probes too and `fleetStoreRootV1` returns nothing under that root. The replica module is not touched.

**Tests.** Vectors and Python oracle: TypeScript 2 pass, Rust module (compiled alone) 2 pass, fleet cache tests 24 pass.

**Unproven.** The CLI entry (`⌨️cli/🚪️entrypoint/🦀️.rs`) with the new lines is not compiled. Not exercised against a dead server. That `/sbin/mount` returns while a server is dead is expected (it reads cached mount data), not shown. Native readers that take `storeRoot` from `machine.json` without the environment variable (`blockers` origin, doctor probes) are not guarded; the mesh sidecar itself is unchanged.

Changed: `⌨️cli/🚪️entrypoint/🦀️.rs`, `📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🟦️.ts`, `🛜️store-reach/{🦀️.rs,🟦️.ts,🧬️schema/🔣️.json,🧪️tests/{🟦️.ts,🐍️.py,🧫️fixtures/mounts.tsv}}`; in the ticket folder `wfc-frozen.sh` and `wfc-cargo.sh`.

## A lane handed to another source tree (24 December, evening)

**Cause.** Build lanes are shared. Cargo's unit hashes are equal for two trees of one layout, and sources outside a package folder are fingerprinted by absolute path, so a launch from tree2 found compile-health's derive macro "fresh" in lane `paeb0a` (run `20261224T174041931Z-32585-toq2in`, E0407 `field_nests`). The unit cache is not involved. `lane-roots.py` shows the roots per lane; the release lane held serve2 units only, the editor lane tree2 units only.

**Fix, not installed.** `🛤️lanes/🌳️source-root`: a tree outside the repository gets its own folder `r-<digest>` for build and target inside the lane; the repository keeps the top level. The rule test (compiled alone, 1 pass) and the Python oracle agree with the vectors. The wiring in `🛤️lanes/🦀️.rs` and `🛤️session/🦀️.rs` is not compiled, and the TypeScript lane code is unchanged.

**Left in place.** 72 units of tree2 in `paeb0a` (`unit-paeb0a-tree2-units.txt`), blocker `g1-m20-757`.

## Live stores recreated on 25 December, 00:05

`.cache/b/o` (diagnostics image, born 00:05:50) and `.cache/b/r` (born 00:05:57) are new; all build lanes and the Cargo home went with the old `.cache/b/r`, free space rose by about 28 GB. Running then: a `repo cache gc --reclaim` (00:05:46 to 00:05:55, reports 0 entries removed) and compile-health's `repo tools exec cargo check` (from 00:05:50). The warden's reclaim started only at 00:06:26, nothing escalated, and no command of any session and no script of ours removes these folders. **Who deleted the old store is not established.**

**Protection for the core release build:** a store of its own, `repo --repo=$HOME/.cache/semio-wfc/serve2` (lanes under `serve2/.cache/b/r/m`, Cargo home cloned there, metadata call passed). The live root's housekeeping does not name that store; that it never touches it is not proven.
