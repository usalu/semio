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
