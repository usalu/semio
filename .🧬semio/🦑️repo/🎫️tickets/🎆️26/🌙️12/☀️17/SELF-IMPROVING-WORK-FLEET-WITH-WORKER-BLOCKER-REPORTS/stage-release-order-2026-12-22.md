# Order for releasing the held stages after tomorrow's promotion

State of 2026-12-22, 19:50. A proposal: nothing is released. Values come from the fleet store unless marked otherwise.

## How the hold works

`🏗️build/✋️holds/🔣️holds.json` holds `native`, `fleet-host` and `worker-status` on every fleet machine. A stage starts at the machine's next decision (polled every 5 minutes) after its `released` list names the machine. The fourth hold, `self-reinstall`, is not part of this list and stays as it is.

Two things decide the order:

- **A held stage costs more than a failed one.** m07, m13 and m15 have passed native and repo-mcp, but wait at `fleet-host` and so are not ready. m11 failed at `worker-status` and is ready, with nothing withheld. So release `fleet-host` and `worker-status` together: with only the first, the machine waits again at the second.
- **All Macs in question are the same model** (Mac16,10, M4, 16 GB). Only m21 has a larger disk (494 instead of 245 GB). "One machine per type" therefore means one per cause.

## What must be true first

For the fleet:

1. The promotion on the hub has passed, and `cargo metadata --locked --offline` loads live.
2. No landing is running, and none starts in the next two hours. Passing native runs took 21 to 94 minutes, and a changed source stops them.
3. fleet-freeze has said how to recognise a settled macOS permission, and whether `native` may run without it. **Asked at 19:36, not answered yet.** Until then, no stage on this list is released.

For each machine, read again just before its release:

| Condition | Limit | Where the number comes from |
|---|---|---|
| Free disk | At least 18.8 GB (17.5 GiB). At least 29.3 GB (27,890 MiB) if the machine has to create its dependencies image | m13's failure at 10:29; m16's fault text today |
| macOS permission | Settled, by the rule from fleet-freeze | Reason of the hold |
| Manifests | Every reverted manifest is saved or marked unreadable | Rule in `worker-recovery-0622.md` |
| Sync | Its record is less than 15 minutes old and the healer does not hold its sync off | Fleet store |

## Order

| Wave | Machine | Release | Why this one | Free disk | Reverted manifests not found in the saved lists |
|---|---|---|---|---|---|
| 1 | m15 | fleet-host, worker-status | Shortest way to a ready worker; native and repo-mcp passed | 37 GB | 0 |
| 1 | m20 | native | Failed because no finished build could be adopted. Shows whether tomorrow's release can be adopted. It already serves | 40 GB | 0 |
| 1 | m14 | native | Compile error; shows whether live compiles on a worker | 42 GB | 5 |
| 2 | m07 | fleet-host, worker-status | Same as m15 | 22 GB | 4 |
| 2 | m21 | worker-status | Only the permission is missing, so after the user's click | 178 GB | 1 |
| 2, once it is back | m10 | native | Hung for 40 minutes; most free disk of the small Macs. **Silent since 19:33**; fleet-freeze is looking into it | 68 GB | 3 |
| 3 | m18 | native | Import error, fixed on live since 07:25 | 29 GB, just under the image limit | 0 |
| 3 | m22 | native | A module was missing | 28 GB, under the image limit | 3 |
| 3 | m17 | native | Back since this evening. Its native run stalled at 19:15 | 29 GB, just under the image limit | 12 |
| 4 | m16 | native | Needs 27,890 MiB for its image and had 19,040 | 25 GB, too little | 0 |
| 4 | m02 | native | A module was missing | 19 GB, too little for the image | 1 |
| 4 | m08 | native | Operation catalogue differs from its source | 19 GB, too little for the image | 13 |
| 4 | m13 | fleet-host, worker-status | Native passed, but repo-mcp failed for lack of disk before | 15 GB at 19:44, below the lower limit: free disk first | 13 |

- **m11** needs no release now; it needs the user's click for its permission.
- **Not on the list:** m01 (off on purpose), m03 and m04 (sync held off), m05 (Windows, incomplete tree), m06 and m12 (user step first), m09 (not enrolled), m19 (retired).
- **Manifests:** the last column compares the list in `healer-reverts-to-restore-2026-12-22.md` with the JSON lists in `unpublished-edits-2026-12-22`. Copies saved elsewhere are not counted, so read the numbers as "to be checked", not as "lost". On m17, the coordinator reports 383 saved rounds.

## When the next wave may start

1. Wave 1 is through when each of its machines has ended the released stage. For m15, `ready` with nothing withheld is enough, even if `worker-status` ends with "consent-pending".
2. If one fails, stop, name the cause and fix it before wave 2. The same fault on ten machines only adds blocker confirmations.
3. After wave 1, run `repo fleet run cargo check --on=any`. It has to find a worker. The worker must also serve, which depends on `serving-fix`.
4. To take a machine out again, remove it from the `released` list. That stops the next start. By the notes for install B, it does not stop a stage that is already running.

## Read again tomorrow

The promotion brings new code. I expect that machines which passed native today will then need it again, because the stage follows its sources (inference). In that case m15, m07, m13, m21 and m11 also need `native` released, and the disk limits apply to them too. The state after the promotion decides, not this table.
