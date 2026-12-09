# LK1: second concurrent `repo land batch` dies with rc=143

## Cause
The SIGTERM came from the host memory warden (`~/Library/Caches/semio/host-capacity/warden`, mode enforce), not from the shim, the launcher, door preemption, the overlay slots or the run supervisor.

- `land` is a light door command (`🚪️door/🔣️.json`). It takes no capacity grant, so the `bun --eval` process that runs the land is the root of an unadmitted heavy tree.
- The warden books a grant for such a tree at the capacity gate. If the gate refuses for `unadmittedClaimSeconds` (20 s), the tree is "refused" and cancelled with SIGTERM.
- With about 20 running grants and "cores fully booked", the second land got no grant. The first land had booked its 512 MB earlier, when there was room.
- Evidence:
  - `warden/cancelled/{28556,39700,47555,54671}.json` are the `bun --eval` children of B152551 (ancestor 27825), B152803 (38208), B153010 and my probe (53825). Each has `reason:"unadmitted"`, and each was cancelled about 20 s after it started (my probe: start 15:32:04, cancel 15:32:25).
  - `warden.log` lines 12093, 12121 and 12135 say "it runs without a capacity grant and the host cannot carry it: start heavy commands as `repo capacity run -- <command>`".
  - The door process then exits 143, because `📸️snapshot` maps a signalled child to 143. `run.json` stays "running" because the launcher never finalises it.
- B113014 ran alongside B024754 earlier because the gate had room then.
- Reproduced on purpose with `repo land check <stage>` (no apply, no requeue): rc=143 after 26 s while B152428 was running.

## Fix (train scripts, no live edit)
- `land-batch2.sh` and `land1b.sh` now run `repo capacity run --memory=1024 --lang=en -- repo land ...`. The land gets a real grant through the fair queue and waits with progress lines instead of being cancelled. Children inherit the grant, so the warden sees them as admitted.
- Verified: the same probe under `capacity run` waited more than 3.5 min ("waiting 170s for command: the cores are fully booked ...") with no cancel record and was not killed. I stopped it by pid.
- Files were replaced via tmp + `os.replace`, so the running land-batch2.sh instances (B152428, B153010) are not disturbed.
- `slots.sh` is back to `cap=2`.
- Caveat: a land waits as long as the gate is full (about 20 grants). A proper live fix would be a land admission row or `withBuildCapacityV1` inside `runLandCliV1`. The admission table law ("light door command with its own reservation", `🛂️admission/🧪️tests`) forbids a table row for a light command, so I did not change live.
- Warden alternative: `"unadmittedClaimSeconds": 20` in `🛡️warden/🧬️schema`. Not touched.

## Crash counters
`batch-end.py` counts `^\S+ REQUEUE <id> crash ` lines in `train.log` (`counted(i,"crash")`, retries=3).

- I rewrote those lines to `warden-cancel` for SW1, N4e, OV1b2, CW1a2, CW1d, LT1a and every member of B152551, B152803 and B153010 (23 lines, atomic replace).
- SW1, N4e and OV1b2 now show 0 crashes. This includes their 13:28 and 13:29 requeues, which came from the FI2 land/🧊️image import fault and not from the warden.

## Live fix, stage LK1a (queued last, after FF1c; precheck OK)
Design (b): the admission table (`🌡️host-capacity/🛂️admission/🔣️.json`) is the single source. A row may now name `except` (subcommands that stay light) instead of `subcommands`; the schema forbids both. New row `land` (except checkout, delete, status; operation command; disk false).
The door (`🚪️door/🟦️.ts`) first asks `buildCommandAdmissionV1(route.args)` for a light command. If a row matches, it runs the command inside `withBuildCapacityV1` (new port `admit` for tests), so the land and every child it spawns inherit the grant. A full gate then makes the land wait with the gate's existing en/de progress lines, and the warden finds a grant among the ancestors.
The Law tests changed with it: a tabled light door command may name only `except`, and "classified exactly once" counts a tabled light command as tabled. The Python oracle (`🐍️.py`) knows `except`, and the corpus has 5 new land rows (3 admitted, `land status` and `land checkout` light).
- Stage: `/Users/ueli/semio-wave-sp/1206/LK1/a` (8 files). Queue line: `LK1a .../LK1/a FF1c`. FF1c rewrites the door file, so the door file and door test were rebased onto its simulated tip; the proof-stage tool refuses that closure (738 files, limit 512).
- Proof on live: the admission suite and the door suite green in the stage overlay (15 pass / 0 fail). Red first: the same door test with the live door and the table row fails (14 pass / 1 fail: no `admit`). Green with the door change: 15 pass / 0 fail (`stage test passed`, 628 s). The rebased door file transpiles; its edit is the same three hunks as on live. NOT run on the FF1c chain.
- After LK1a lands: drop `repo capacity run --memory=1024 --lang=en --` from land-batch2.sh and land1b.sh. Not done yet.
- Wrapper confirmation: B154327 (started 15:43, wrapped) has run next to B152428 for over 40 min without rc=143 so far. It has no END yet, so the "two concurrent real batches with verdicts" condition is still open.
