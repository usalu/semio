# Lane loan: persistent-operation grants no longer block the loan (2026-12-14)

Root `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity`.

## Fix
Grants of `wait.persistentOperations` (e.g. `interactive-service`, the resident `dev mcp stdio`):
- do not block the loan (small non-quiet non-lent grant check),
- do not count against `alone`,
- keep their memory booked (the lane `held`/`others` sums and the full evaluation are untouched).

## Files changed
- `📏️decision/🟦️.ts`: new `hostPersistentGrantV1`; `hostPersistentMegabytesV1` reuses it; `lendHostLaneV1` uses it in the small-grant check and in `alone`.
- `📏️decision/🎫️queue/🦀️.rs`: new `persistent_grant` (pub(super)); `persistent_megabytes` reuses it.
- `📏️decision/🛤️light-lane/🦀️.rs`: `lend_lane` uses `queue::persistent_grant` in the same two places; import added.
- `🧪️tests/🎟️lane-loan/🐍️.py`: oracle ignores `persistent` grants for `running_small` and `alone` (still in `held`).
- `🧪️tests/🎟️lane-loan/🧫️fixtures/🔣️.json`: 2 new cases (persistent 320 MB grant + young 6000 MB head borrows; persistent + a 3000 MB heavy grant + young head does not borrow).
- `🧪️tests/🎟️lane-loan/🟦️.ts`, `🧪️tests/🎟️lane-loan/🦀️.rs`: grant field `persistent` maps to operation `interactive-service`.

## Results
- Python oracle on fixture: new case 1 borrower `heavy-a`, new case 2 none (as designed).
- TS `lane-loan/🟦️.ts` via `repo tools exec --light bun`: 1 pass, 0 fail. Light-lane TS test (`📏️decision/🛤️light-lane/🧪️tests/🟦️.ts`): 2 pass, 0 fail.
- Rust `lane-loan` test: NOT yet confirmed. `repo cargo --store=shared --configuration=prototype -- test -j 1 --test lane-loan` (CARGO_TARGET_DIR=/Users/ueli/t/lane-loan) sat in the capacity queue for over 10 min, held back by the very bug (the running repo binary is the old code; waiter behind `dev playground sourcing` and `dev mcp stdio`). Native cargo is refused by the compiler ingress (requires the launcher). A run is still queued, logging to `/Users/ueli/t/lane-loan-repo.log` (ends with a `done <code>` line). The Rust change is a direct mirror and compiles by inspection only until then.
- Red-before-green was not run separately (no pre-fix revert, to avoid disturbing the live tree).

## Open
- Confirm the Rust test result from the log above.
- The running repo binary needs rebuilding to pick up the fix; until then live waiters stay held back.
