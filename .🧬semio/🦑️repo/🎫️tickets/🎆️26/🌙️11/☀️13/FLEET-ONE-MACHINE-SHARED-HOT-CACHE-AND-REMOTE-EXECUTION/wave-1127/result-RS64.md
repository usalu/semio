ready to land: RB1a3 (19 files, after FX4b,PY1a2) then RB1b2 (7 files, after RB1a3); HOLD-RS57 removed from both in one atomic queue write; precheck prints OK for both.

# RS64 (12/05): fix the RB1 split defect

## Defect
RB1a2's `repo-native/🧪️tests/🟦️.ts` imported `../📝️recording/🟦️.ts`, which only RB1b creates, so RB1a2 failed its own tests and typecheck alone, and RB1b was blocked behind it.

## Fix: move the test, not the module
- The `📝️recording` module belongs to the installer publication (RB1b); moving it into RB1a2 would also have taken RB1a2 to 23 files.
- The whole repo-native law test (`🧪️tests/🟦️.ts`, its vectors `🔣️.json` and the independent Python oracle `🐍️.py`) moved into RB1b2. It tests verdicts, source digest, record/reading, retirement and the recording together, so splitting one file would only duplicate its setup.
- RB1a3 = RB1a2 minus those 3 files: 19 files (was 22 after RS57's fixture patches). RB1b2 = 4 files + the 3 moved = 7. The 3 moved paths are `null` bases in RB1b2 (created there).
- Ids: RB1a2 -> RB1a3, RB1b -> RB1b2. Queue lines: `RB1a3 ... FX4b,PY1a2` and `RB1b2 ... RB1a3`; no other line named the old ids.

## Proof (boot overlay of ST1, `repo stage typecheck`, through proof-slot.sh)
- RB1a3 alone, chain of 24 stages: `typecheck: passed, 27 files (17 importers)`.
- RB1b2 on its chain (RB1a3 before it): `typecheck: passed, 5 files (1 importers)`.
- Tests on the RB1b2 chain overlay: repo-native 22, tool-setup 26, links 6, step-progress 15, repo-watch 6, steps 8, land inputs 4, installation 6: all pass, 0 fail.
- Precheck (limit 200): `RB1a3 OK`, `RB1b2 OK`. Unrelated: `F3b7 chain-conflict` (en1992/en1998), not an RB1 file.

## The 3 `void | Promise<void>` errors
Not an RB1 fault and not a live red now: the step-progress test lines 149-150 on live are byte-identical to the stage's, RB1 only adds two imports and `repoNative` on one fixture line. The RS57 errors came from another member of RS57's chain; with the current live + flight + RB1a3 chain the step-progress test typechecks clean (27 files passed, 0 errors in them). Nothing to fix.

## Notes
- Overlays `boot-RS64`, `st-RB1-158dec`, `st-RB1-870878` deleted; no live file touched. Scratch in `/Users/ueli/semio-wave-sp/1205/RS64-work`.
- The Rust law of RB1b (`generation/🧪️tests/🦀️.rs`) is unchanged from RB1; not rerun.
