# Sealed Door Loader Start Failure

Symptom: every `repo` start failed with "Actual single evaluated immutable loader required" and "no start report"; the pointer was never withdrawn.

## Root cause
1. A peer's uncommitted change moved the loader transport from `--eval <bootstrap>` to a content-addressed file `<digest>.loader.js` (`bun/🚚️launch/🟨️.mjs`, `bun/🟦️.ts`). The live trampoline now launches the stored loader as a file, but the promoted loader text `251eb34d...` (written 14:49) still carried the old eval-only check at line 114. Skew between the live launcher and the stored loader.
2. Heal failed: a failed start in the partition (pinned) path returned `exitCode=1` without `withdrawV1`, so the pointer stayed and the next start ran the same bad snapshot (the printed "withdrawn ... exit 75" text was untrue there).

## Fix
- `🏛️sealed/🚦️trampoline/🟦️.ts`: on "no start report", only an inherited pin keeps the pointer; an own pin now withdraws the door pointer and the pinned kernel pointers, then exits 75.
- Operational heal: `SEMIO_REPO_SEAL=promote repo show projects` (note: bare `repo` only prints help and does not promote). New loader `90e6d755...` is file-transport.

## Verification
- `repo scheduler status` works; `repo show projects` now starts the door (it then stops with the graph policy message about no whole-workspace generation, unrelated).
- Trampoline tests: 12 pass, 1 fail (`long literal operands ... overlong publication`: stale expectation of the peer's file-transport change, an overlong operand no longer overflows). Launch tests: 2 fail (`a loader beyond the command line bound still launches`: loader reads fd 3, ENXIO in the test harness), both peer in-flight.
- No test for the pinned withdrawal (needs real kernels); still open.
