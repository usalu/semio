# 🛟️ When the protection of `.cache/f/lost` takes effect, 30 December 2026, 06:45

The stage `lost-work-never-expires` is on live since 06:31. Read only, nothing was changed on a machine.

## m08
- **Next deletion by the 30-day rule: not before 14 January, 09:18.** The oldest entry is `index-1797348957270-746232c53692` (written 15 December 09:18, 45.6 MB, a git index). Then `stale-writes.jsonl`, 19 January 09:32. The oldest set-aside texts among the first 1,800 listed: 24 December, due 23 January; the listing was not finished, the missing ones are newer events.
- **What was deleted at 03:11:41:** most likely `index-1796004605567-a83db451da8d`, a git index. Its name dates it 30 November 03:10:05, so it was 30 days old 96 seconds before. m08's log named it on 29 December, today it is gone. Its size was not recorded; the newer index has 43.5 MiB, the deletion took 40.16 MiB (inferred, not proven).
- **Set-aside texts:** 1,698 rounds were listed on 29 December; 15 of them are gone. That is the number the mesh program's emergency clean-up removed that day. All 15 contents are in the store.
- **The stage does not take effect by itself.** Two own texts stand in the way:
  1. `🚉️land/🪟️overlay/🟦️.ts` (3f94bddf) lacks `landReplaceOverlayFileV1`: no new tools are promoted.
  2. `🌡️host-capacity/🧹️disk-recovery/🔌️real/🟦️.ts` (d405e3fa, 30 December 03:04, in no journal) still holds the 30-day rule. It differs from the version before the stage in one line, the path of `graphCollectorEnvironmentV1`. That path is a new unsent file of m08 (19f95a33) and does not exist on live, so the line must not be joined alone.
- **What unblocks m08** (change-sets, read in the source): a joined text on live is not enough. m08 replaces an unsent text only after a clean merge; the overlay is a conflict, so it keeps its own. Certain is only live's text written into the file on m08 itself, by its people or the user. Its own work is kept in `overlay-foreign-links-stage` (not run yet). All 911 tool files of m08: `unsent/m08-tools.tsv` in the ticket of change-sets.

## m12
Oldest entry 17 December 17:18, due 16 January 17:18 (151 entries that are no rounds, 99 rounds, both lists complete). Its sync is off, the stage does not arrive.

## The others
| State, 06:41 | Machines |
|---|---|
| Files there, new tools sealed | m01 (record of 28 December), m20 |
| Files there, tools being renewed | m02, m07, m10, m11, m14, m16, m17, m22 |
| Files not there yet | m03, m06, m15, m18, m21 |

m21 is not stuck but far behind: 19,243 entries waiting at 06:43, 16,503 at 06:48 (change-sets). The version of 05:58 its `setup.ts` needs is in that queue.
## In effect? (06:55)
- **Hub: proven, since 06:51:18.** A plan-only clean-up naming `replica-lost` gave the old answer before the renewal and the new refusal after it.
- **m17, m20: very likely.** File there by 06:41, all command versions renewed at 06:48, the new file in their store of sealed contents. The source list is over 1 MB and cannot be read over the mesh. The direct test needs an open worker: `repo fleet run cache gc --dry-run --area=replica-lost --on=<machine>`.

## Renewal of the tools after the landing (07:30)
- **Renewed after 06:45:** m02, m03, m06, m07, m11, m14, m16, m17, m18, m20, m22; m21 at 07:17.
- **NOT renewed, so without the protection and without every landing since:** m10 (commands of 00:30, seven hours old), m15 (04:34), m08, m12.
- m10: swap 13.7 GB, 116 MB/s going out; m15: keeps room for a release build or remote job. That this holds the renewal back is likely, not proven; neither reports a failure.
- The display hides it: "behind for 149 s" counts in the memory of the helper program and starts anew at each of its restarts (m10: 33). The true age is `promotedAtMs` in `current.json` of the implementation folder.
- First due by the 30-day rule: m15 on 7 January 01:37 (a git index), then 17 January; m10 on 19 January 04:45.
- **m16: proven at 07:39**, the plan-only clean-up was refused with the new text.
- **Why m10 and m15 are not renewed (07:35, their logs):** the renewal must grow to 2,048 MB; free on m15 -119 to -1,541 MB, once +266. lean-builds measured about 750 MB as the real peak on the hub and builds the cure.
