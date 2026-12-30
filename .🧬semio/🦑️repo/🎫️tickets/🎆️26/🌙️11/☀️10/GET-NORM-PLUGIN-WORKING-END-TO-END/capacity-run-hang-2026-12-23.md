# `repo capacity run` wrapper stays alive after its command ended

Patch: `capacity-run-settle-restore.patch` (sha256 `8e07d1a0a11ca573e5ab6a4bbbbff6b7f9ee1f757fdfa62da7ba494606bc4ccf`, 11 files, second batch).

## Observed
- Run `20261223T111055884Z-246-tj03eg`: the workload printed its last line, exit code 0; door and door-kernel stayed until they were ended by hand.

## Reproduction
- `capacity run --memory=64 -- sh -c 'sleep 90 & echo workload-done'` leaves after 2 s with exit 0 and the orphan line. A background child holding stdout is therefore not the cause.

## Cause of the endless wait
- The earlier fix (ticket `12/06/ALIGN-LAYOUT-UI-WITH-THE-SEMIO-WINDOW-MODEL/capacity-run-exit-hang.md`) is only partly in the tree. The settle module and the tests landed; the wiring in the command, the front door and `📜️script.ts`, and the relay's child poll did not (`12/16/.../lost-sources.md`: never landed in store).
- So the 60 s terminal bound never starts, and any leftover handle or unsettled promise keeps the wrapper for good.
- Which handle or promise it was on 2026-12-23 is NOT identified. With the patch the wrapper names the phase and the open resources when the bound fires.

## Tests (APFS clone of the sources, not live)
- lingering-run and blocking-stdio: before 9 pass, 3 fail (one file does not load); after 26 pass, 0 fail.
- unit-cache zombie: 4 pass.
- front door startup budgets fail before and after on the same rows; `help` loads 28 modules before (limit 25) and 29 after (the settle leaf).
- other front door tests: same failures before and after (scratch tree). No `tsc` run.
