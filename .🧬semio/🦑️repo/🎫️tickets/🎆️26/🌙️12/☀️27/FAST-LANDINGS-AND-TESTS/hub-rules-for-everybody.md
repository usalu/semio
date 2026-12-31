# 🧭️ Working on the hub: what starts where (31 December 2026, 00:36)

By word of the main session, for every session on `g1-server`.

| What | Where | How |
|---|---|---|
| Tests of a stage | light line, three turns | `parallel-stage-test.sh <stage> <test file>...` (ticket FIT-EVERY-BUILD-STEP…), page `light-stage-test.md` |
| Types of a stage | outside the slot, one at a time | `types-row.sh <stage>...` (this folder); counts only with exit 0 and the three zeros |
| Types of a batch, official compiler | slot 1, beside a compile | joint check, ask "Fast landings and tests" |
| would-promote | outside the slot, one at a time | `promote-row.sh <stage>...` (this folder) |
| Compiles, `stage cargo`, `stage lock` | slot 0, one at a time | `hub-slot.py <session> <command>` |
| `repo cargo`, `repo test-file`, `repo test`, `repo run`, `repo run-many`, `repo typecheck` on LIVE | only through the slot, never by hand beside it | they can clone a whole snapshot lane in one call: 225,035 files, 120 s, the sync's beat 8 s old (30 December, 22:20) |

- Disk: below 28 GiB free no new compile and no new pool copy; stop at 25.
- A run clears its own copy when its result is written; lasting copies (`turn-<digit>`) stay.
- Slot 1 closes by itself when the sync's beat is older than 5 s (`hub-slots/pool-slot` becomes `pool-slot-closed`).
- Priority is `nice -n 19` alone, never `taskpolicy`.
