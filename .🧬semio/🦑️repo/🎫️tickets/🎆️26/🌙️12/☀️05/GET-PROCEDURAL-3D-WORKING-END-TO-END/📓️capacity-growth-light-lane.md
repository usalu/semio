# Capacity growth in the light lane

## Live state

Running cargo grant 2571 MB reserved, 316 MB observed; waiting `cargo-growth` 729 MB, label `unit-growth` (no parent), pid 94408; 7942 MB available, spare 785 MB, light lane idle.

## Which evaluator decides

Both evaluators (TS decision, Rust `decision::evaluate`) already return `admit`, reason `light-lane`, for this exact state (TS replayed on the live ledger; `repo capacity status` shows the same decision). An unparented growth is a small request (`hostLightSmallV1` / `is_small` exclude only a growth whose parent is live), so neither decision code nor the growth-starvation change (13:50, head rule, no head here) is involved. `SEMIO_NATIVE_CAPACITY_EVALUATOR` is only a test hook.

The waiter is the native worker (`repo --hold-capacity-growth-v1`, binary `.local/share/semio/repo/g/1a96...`), so the native gate loop decides, not the TS gate.

## Root cause

`pick` in `host-capacity/🎫️gate/🚪️selection/policy.rs` accepted an admit verdict only for reasons `fits`, `reduced`, `override` (and `shrunk`). A `light-lane` or `lane-loan` admit failed that check and returned `Wait::ExactReservation`, so the request waited for ever, whatever the decision said. The TS gate admits any admit verdict, so the native gate diverged. Second gap: the native gate wrote no `admission` row, so a `lane-loan` grant would not have booked the lane.

## Fix

- `policy.rs`: `light-lane` and `lane-loan` count as normal admits; `Choice::Admit` carries `loan`, the `admission` object (reason and rule `lane-loan`, available, spare, ahead) for a loan.
- `selection/🦀️.rs`: the grant row gets `admission` when `loan` is set.
- Test `policy-sized.rs::unparented_growth_that_fits_the_light_lane_is_admitted_beside_a_running_grant` (live state through `pick`). Not compiled: no builds allowed.
- Vector `📏️decision/🧪️tests/native-cases.json` (live state) and `🧪️tests/🌱️growth-light-lane/🟦️.test.ts` (TS: light-lane admit unparented, fits with live parent): 2 pass; decision tests 3 pass.

## Live

TS needs no promotion (unchanged). The waiting worker runs the stale native binary; it is replaced only by `repo run repo-mcp:install` once cargo pid 87764 ends. Until then the growth stays stuck; killing pid 94408 makes the build retry with the same stale binary.
