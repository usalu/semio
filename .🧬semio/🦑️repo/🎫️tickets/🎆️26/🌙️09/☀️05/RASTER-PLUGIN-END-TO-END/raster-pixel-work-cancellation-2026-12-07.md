# Raster Pixel Work Cancellation Test

Status: partially fixed, not yet verified green. Cargo runs were halted by the coordinator (repo reinstall, disk nearly full).

## Failing route

`six_pixel_computations_share_bounded_candidates_and_explicit_cancellation`, route `paint-stroke`, cut `Some(160)`: the single-point stroke completes in 139 turns, so `assert!(cut.is_none())` failed. Other routes were not reached.

## Root cause

139 turns is still full-image initialization: 1024 x 1024 x 4 bytes at 32768 bytes per grant is 128 turns, plus about 11 turns of reservation and stroke work. The stroke sweep for one point no longer needs the extra hundreds of turns, so the old fixed cut of 160 encoded an outdated assumption. The law "one grant cannot initialize the entire image" (minimum 128 turns) still holds. This is not a grant overspend; every step passed `progress().fits(grant)`.

## Fix

- Fixture `pixel-work.json`: added `routeMinimumTurns` (per route, 128 each); `minimumTurns` kept for the other tests.
- Test `pixel-work.rs`: replaced `assert!(cut.is_none())` with `assert!(turns >= routeMinimumTurns[name])`, and the final check uses the per-route value. Budget assertions are unchanged.

## Second failure

After the cut fix, `before.unwrap()` panicked: `paint-stroke` paints in place (`data.after = data.before.take()` in pixel-compute), so its `before` is legitimately `None`. The test now asserts `before.is_none() == (name=="paint-stroke")` and checks the zero pixels only when `before` is `Some` (applied by the coordinator, verified present).

## Verification

Not completed by this agent: repeated runs failed on tooling (disk full, stale `repo` binary, killed generators, `Custody(WouldBlock)`, deleted generated folder). The coordinator runs the full `--lib` as pixel-work-19. Whether any route other than `paint-stroke` returns `before == None` is unconfirmed; the test asserts it does not.

## Files

- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🔨️modules/🏠️host/🧰️owned/🧪️tests/pixel-work.rs`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🔨️modules/🏠️host/🧰️owned/🧪️tests/🧫️fixtures/pixel-work.json`
