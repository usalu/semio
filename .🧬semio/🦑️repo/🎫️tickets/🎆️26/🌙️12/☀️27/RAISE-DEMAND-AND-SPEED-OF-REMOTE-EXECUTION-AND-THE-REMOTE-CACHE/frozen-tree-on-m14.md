# Can the clean-up reach the frozen tree on g1-m14? (27 December, about 22:55, by reading)

`.cache/live-tree/view`, and beside it `.cache/native-mcp` and `.cache/fleet-view-tests`: none is named in the cache ledger.

- **`repo cache gc` deletes undeclared entries below `.cache` after 7 days unused** (`undeclaredUnusedAgeMs` 604800000, `undeclaredQuietMs` 3600000, root `native` in `🧾️ledger/🔣️policy.json`; `🏃️runner/🟦️.ts:477-479`). Independent of free space. Last use = newest mtime, atime or ctime of any file, read up to an entry limit.
- It ran on m14 on 27 December, done at 22:15, 2,247,872,512 bytes freed. The tree was still counted at 22:39.
- The mesh's own rule (`undeclared-cache`, about line 1418 of `🧷️sidecars/🕸️mesh/🟨️.mjs`) is a second one, by lean-builds below 28 GiB free.
- `busy-image-is-an-answer`, `store-cap-counts-the-store` and `gc-steps-stand-alone` do not touch the rule; it runs before the steps they repair.
- Not known: the last use of the tree, so the day it would go.
- Deadline (worker-readiness): frozen on 25 December, 06:05. If nothing was read or changed since, it may go from 1 January, about 06:05. No date for `native-mcp` and `fleet-view-tests`.
- `cache-gc-unknown-stays-stage` is live on the hub since 23:27:19; arrival on m14 asked from worker-readiness. Disk recovery, `worktree-cache` and the mesh still follow the old rule when the disk is short.
- Arrival (worker-readiness): m14 has the files since 23:27:41 and its sealed tools hold them since 23:35:57; m10 23:27:48 and 23:36:44; m03 not yet (672 changes waiting, its build fails for hours). No clean-up has run there since; the line with the age is being watched for. m14 had no clean-up between 25 December and 22:12 today, so the next may take days.
