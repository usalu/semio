# FEM retirement cold-run coalescing and the host wallet (2026-12-10)

Native only, private lane `C:\t\cr` (deleted), `-j 4`. Scripts: `cr-fw.sh`, `cr-ed.sh`.

## Landed (framework, `🌱️value/♻️retirement`)
- `RetirementCursor::retire_cold_run` and `chain_work_ceiling` (default: none / the quote). Cold fields now retire several per advance, each still quoted and funded from what the effect has not spent (`grant_after`, `coalesce_cold`, `pair_cold_run`, `COLD_RUN_STEPS` = 32). A warm field ends the run before any step runs, so it is never over-funded.
- `RetirementFieldsPair` (via `Deferred::retire_cold_run`, including the pair start step), `RetirementRecord`, `OriginalRecordRetirement`, `ShellCursor` (derive shell) and the controlled frontier (`step_original` lends `chain_work_ceiling` as the child work ceiling; the admission quote stays one unit, so a one-unit wallet still progresses).
- Record fields: a cold field (quote within `COLD_RELEASE_CEILING_BYTES`) now prices only its release (`field_birth_demand`) and retires in one `Progress` step instead of admit-child plus child steps; the ordinal advances on `Progress` too.

## Law
`controlled-retirement::cold_fields_retire_in_ceil_bounded_advances_with_exact_heap_accounting_and_a_warm_field_is_never_over_funded`: eight cold Strings (ladder-wrapped): 22 steps at 1 item/turn, 11 at 4, 8 at 64; identical (born, released) in all three, released = born + sum of capacities; a record with a warm field between cold runs: 32 steps at 1 item, 26 at 64; every step fits its grant and the observed heap equals the receipt.

## Suites
- `semio-framework-value-retirement`: all binaries green (controlled-retirement 17 passed). `semio-framework-value-persistent --lib`: 25 passed.
- `persistent-builder-resident::branch_boundary_retains_each_row_...` fails (selected demand copy 4,368 > 4,096); it fails identically with the cold quote disabled, so it is not from this change (not chased).
- Editors `command_cost::`: 2D 7 passed; 3D 5 passed, 1 failed (`a_selection_pick...` 21 vs 12 turns, assigned elsewhere; identical with coalescing off).

## Measurement: no editor gain
addNode / patchNode / removeSelection 7 settle turns, 72 host turns, 504 items; setCamera 17 turns / 112 host turns / ~1,085 items (3D), identical with coalescing on and off. Probe (removed): the coalescing runs about 3,700 times in the 3D profile, but almost always with a run of one: cold fields are interleaved with warm ones.

## Host wallet attempt (reverted)
The job close (`plugin/👷️job` `close_step`) runs one quoted retirement step per advance. Chaining up to 64 steps there (digest-batching technique) livelocked the 2D settle loop (4 laws stop after 4096 turns, grant items 0: the close spent the turn's whole item wallet and starved the jobs it waits on). Capped at a quarter of the turn's wallet it passed (2D 7/7) but changed no count (72 host turns, 7 settle turns), so it was reverted. Conclusion: the 72 host turns are not bounded by retirement steps per advance; the top costs are `maintenance.store-replacement.quote` and window-config units (store/maintenance side).

## Ceilings
Tightened in the shared `⏱️command-cost/🦀️.rs` to measured +15 percent: setCamera host turns 130 -> 129, items 1,300 -> 1,250; document edit items 630 -> 585 (turns 8, host 83, bytes unchanged: already at +15 percent). Before/after measured counts are identical to the batching report.

## Files
`🌱️value/♻️retirement/🦀️.rs`, `🧱️record/🦀️.rs`, `🧱️record/🏛️original/🦀️.rs`, `🪞️shell/🦀️.rs`, `🎮️controlled/🦀️.rs`, `🎮️controlled/🧪️tests/🦀️.rs`; editors' `⏱️command-cost/🦀️.rs` (ceilings).

NOT READY: no editor turn reduction was achieved (coalescing and the chained job close change no host/settle turn count), and 3D `a_selection_pick...` still fails on another agent's change; the retirement code itself is green and safe to ship.
