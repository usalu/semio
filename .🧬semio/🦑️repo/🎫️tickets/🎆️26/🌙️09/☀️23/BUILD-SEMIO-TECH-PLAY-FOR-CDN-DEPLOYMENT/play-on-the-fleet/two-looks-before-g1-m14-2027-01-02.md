# 🔎️ Two looks before the first play job on g1-m14 (2 January 2027, 02:55, by reading only)

Folders in question, below `.cache` there: `live-tree`, `native-mcp`, `fleet-view-tests`. g1-m14 still counted all three at 02:50, after several clean-ups of its own.

## (a) Can a job, or its end, start a clean-up that reaches them? No, by the code read

| What may run | What it may take | Line |
|---|---|---|
| Making room for a new working folder | one idle working folder of the pool, under its own claim | `🛤️native/🛤️lanes/🦀️.rs:732-738` |
| End of a carried job | its own source, output and tool folders | `🧳️carried-source/…/🏃️runner/🟦️.ts:82, 98`, `🛰️remote-operation/👷️worker/🟦️.ts:149, 166, 203, 231` |
| Clearing under disk pressure (below 25 GiB) | the named stores only | `🧹️disk-watermark/🔣️.json`, `levels` |
| Disk recovery | "a folder that the ledger does not name is never deleted" | `🧹️disk-recovery/🧬️schema/🔣️.json:79` |
| `fleet collect worktree-cache` | nothing above 28 GiB; unnamed folders never | `🧺️fleet-collect/🌳️worktree-cache/🟦️.ts:70, 77` |
| `repo cache gc` | of unnamed folders only empty ones | `🧹️cache-gc/🏃️runner/🟦️.ts:527-532` |

Besides, the ledger has named exactly these three as "ignored" since 30 December, 15:25 (`🧾️ledger/🔣️policy.json`, root `native`). The tools on g1-m14 were taken over at 02:37 today and are not behind.

## (b) Is 28 still the number there? Yes

- The sync program g1-m14 runs (`e13d499a7060…`, from its own report) was read itself: `floorBytes` 25,769,803,776 (24 GiB) and `reclaimTriggerMarginBytes` 4,294,967,296 (4 GiB), together 28. Below 24 its emergency rule is 30 minutes idle and 128 MiB.
- That program has run since 25 December. Whether it already spares the names on the "ignored" list could not be seen in it. So it remains the one thing that can take the folders, and only below 28.

## Limits that follow

Start from 36 GiB, stop at 30, one piece at a time, all over by 12:00. 2 GiB lie between the stop and the clean-up. Other work on that Mac uses disk too, so the stop has to look at the whole disk, each minute or more often.
