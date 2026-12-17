# Capacity ramp-slot rule: oracle and upgrade corpus

## The rule (confirmed complete, twins agree)

`slots = max(memory.maximumRamping, floor((total - floor(total)) / max(1, gates.cargo.megabytes)))`

- TS `hostRampSlotsV1` (`📏️decision/🟦️.ts`), used by `evaluateHostCapacityV1` (refusal `ramp`) and by `⏳️eta`.
- Rust `queue::ramp_slots(policy, cap)` with `cap = total - floor`, used by `decide_with_plan_loans` and `⏳️eta`.
- Both give 2 / 2 / 3 / 7 / 15 on 4 / 8 / 16 / 32 / 64 GB (suite `🎢️ramp-slots`, own Python model `expected.json`).
- Nothing half-done: no TS/Rust drift found; no code change needed there.

## Oracle

`🧪️tests/🔼️upgrade/🐍️oracle/🐍️.py`: `evaluate` now computes `slots` from its own `floor_mb` and the policy and refuses with `ramp` at `free_rampers >= slots` (was `maximumRamping`). Independent of TS and Rust. New `ramp_worlds` adds four deterministic edge worlds (`ramp-16384-full/free`, `ramp-32768-full/free`; 3 and 6 slots, one slot short or all held) because the old corpus no longer contained any `ramp` wait, which the blockers suite requires (`ramp:named` coverage).

## Corpus changes, each explained

Regenerated `🔼️upgrade/🧫️fixtures/🔣️.json` (only two decision rows changed, agents unchanged, all random draws identical):

- `upgrade-14` (16 GB, 3 slots now): `3jiesnv6anoi` `ramp` -> `memory` (needs 2304 MB, 1313 MB spare).
- `upgrade-21` (32 GB, 6 slots now): `83wk2w3jdj57` `ramp` -> admit (6 jobs); by cpu order `c2x6dypg7t01` gets 1 job instead of 7.
- 4 new `ramp-*` worlds.

Regenerated `🧾️blockers/🧫️fixtures/🔣️.json` from the blockers oracle (813 vectors): `upgrade-14` blockers now memory holders, `upgrade-21` row gone, 2 new `ramp:named` vectors.

`🧾️blockers/🧫️fixtures/wait-lines.json` (TS client output): `upgrade-14` row rewritten to reason `memory`, new row `ramp-16384-full` (keeps the `ramp` line covered), and a second, unrelated cause fixed (below).

## Second cause of the failing scenario

Scenario `The Host Itself Holds It Back` still failed after the ramp fix: `schema/🔣️.json` (changed today 19:06) reworded the `load` reason from "the cores are fully booked by our own running jobs" to "the cores are busy: the processes we observe use them, or our running grants book them". The 3 `load` rows of `wait-lines.json` carried the old words (en and de, waiting and again). Regenerated all 28 rows from the TS client; only those 3 rows differ, nothing else moved. `🧪️tests/🚪️gate/🟦️.ts` still mentions "fully booked" (not touched, not mine).

## Not mine

`🌤️followup` oracle `--check` reports STALE both with and without this change (`queue-order` -> `memory` rows): a different, earlier drift. Its output is identical with the old and the new ramp rule, so it was left untouched.

## Verification

Passed before concurrent breakage: ramp-slots, wait-notice, upgrade, upgrade-agents, lend; blockers feature 3 of 4 (the fourth then fixed via wait-lines.json, unconfirmed). Both Python oracles pass `--check`.

Not confirmed: the final TS re-run of blockers, wait-notice and ramp-slots, and the Rust `notice` tests. The tree is mid-edit by others: missing `hostBackingPressureMegabytesV1` export, then `fallbackTextV1`, then `../⏱️schedule/🟦️.ts` under `🎫️gate/📖️status`, and a Cargo path dependency `💿️image-detach` without manifest. Re-run once the tree loads.
