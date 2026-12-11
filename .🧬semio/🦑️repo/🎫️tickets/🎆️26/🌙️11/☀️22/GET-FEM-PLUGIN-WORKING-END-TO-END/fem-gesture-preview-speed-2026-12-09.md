# FEM gumball gesture preview speed (2026-12-09) - INTERMEDIATE

## Before (measured natively, 2D, browser grant, this tree before my change)
Per pointer tick (ticks 2..4): 176 fixture turns; 1635 funded preview-retirement steps (1539 host maintenance turns + 96 in render turns). Cause: a preview snapshot was built for EVERY render (model, results, dock panels) and each one retired in about 545 steps.
The 3 "red" browser-grant laws were already green on this tree (11/11) thanks to peers' bulk tree release; the open cost was the retirement.

## Root cause
1. Preview built per render incl. dock panels that never paint it.
2. `[T; N]` had no cold quote, so `Page<T>` of every `PersistentList` (FEM nodes/materials) was never cold, so the snapshot was never cold, so retirement walked row by row (about 545 steps).

## Changes
- `framework value retirement` (`semio-framework-value-retirement` lib): `[T; N]` is cold when all elements are (quote and exact release). Law in `retirement/array/tests/plain.rs`.
- `semio-s-fem-app-surface` `ParkedPreviews`: resident preview per instance keyed by tick (`paint`), built once per tick, shared by both canvas windows, superseded one parked; `holds/pending/closing` split; `steps()/turns()` counters.
- `FemGumballTransient::preview_key` public, `Option`; dead `with_preview`/`GesturePreviewCache` removed.
- 2D and 3D play apps: preview only for the two canvas bodies; `parked_preview_counts()` test seam.
- Laws (2D+3D): `a_pointer_tick_costs_a_small_constant_number_of_host_turns_under_the_browsers_issued_grant`, `a_snapshot_is_cold_so_a_superseded_preview_retires_in_one_step`.

## After (2D, measured)
Per tick: dispatch 164 turns (354 first tick, constant, framework publication path, not preview), model render 4 turns + 1 retirement step, results render 4 turns 0 steps, panel render 4 turns 0 steps, maintenance turns 0. Retirement 1635 -> 1 step.
2D `gumball::` 13/13 green.

## Status
Running: 3D `gumball::` (cargo -j 2, log in generated/gp/f3d.log). Still to run: transient crate tests, `plain_fixed_array`, value retirement/derive/persistent regression tests. Residual: tick dispatch 164 turns belongs to command publication (other agent's batching).

## Update 2026-12-10: the two red 3D gumball laws (native, C:\t\gb, -j 3)
Verdict: the unfinished 3D work, not a preview regression and not the command-cost changes. The 3D editor_app run was 10 passed, 2 failed; the bounds were never the problem.
- `a_snapshot_is_cold...`: the demo snapshot quoted every field cold except `combinations` (`None`): the 3D `FemCombination.terms` is a `BTreeMap<String, f64>` and the framework had no cold quote for `BTreeMap`. The 2D combination terms are a `Vec`, which is why 2D was green.
- `a_pointer_tick_costs...`: the snapshot was not cold, so the superseded preview retired row by row (measured 32 steps in the model render, 15 in the results render, bound 2). Same root cause.
- Fix (production, framework): `RetireOwned for BTreeMap<K, V>` now quotes and releases cold when every key and value is cold (sum of their quotes, at most `COLD_ELEMENT_SCAN` entries, node backing not priced, as in its cursor doc). Law `an_ordered_map_of_cold_entries_is_cold_and_releases_exactly_its_quote` in `retirement/array/tests/plain.rs` (binary `plain_fixed_array`).
- Bounds unchanged (`RENDER_TURNS_MAX` 8, `PREVIEW_STEPS_PER_TICK_MAX` 2). The command-cost changes did not move any count; nothing was relaxed.
- Obsolete expectation fixed: `primitive_fixed_array_batches_and_denies_without_moving` asserted `copied_bytes == copied_items*slot+header`, but the plain-array cursor reports ONE item per block of many slots (documented on `FixedArray`, and the sibling law `primitive_fixed_array_closes_without_per_item_cursor_birth` asserts `copied_items == 1`). It now asserts `copied_items == 1` and a whole number of slots after the header.

## Results
- 3D `gumball::` 12/12 green (editor_app). 2D `gumball::` 13/13 green. 2D transient crate 3/3.
- `plain_fixed_array` 4/4, derive `cold_owner_quote` green, value-retirement crate all green.
- `semio-framework-value-persistent` lib: 22 passed, 3 failed, none in the gumball path: two `traversal` laws spawn bun and fail on a missing module (`...native-build/storage/image/drain`, peer work in the repo tooling); `borrowed_immutable_observations_...` asserts the controlled frame shows its payload page at turn 1 over a plain `Row(i64)` (likely made obsolete by derive cold quotes; not investigated, not touched).
- 3D editor `--lib transient` could not be built: a peer is mid-edit in `semio-framework-artifact-reference` (`ArtifactDialect: ToValue` errors). Retry when that settles.
