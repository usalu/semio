# Published6 Warden Timeline

Read-only persistent alarm log `/Users/ueli/Library/Caches/semio/host-capacity/warden/alarms.jsonl`, directory obtained via `hostWardenDirectoryV1()`. Times UTC on 2026-12-02; IDs identify alarm victims.

| Time | ID | Event |
| --- | --- | --- |
| 06:48:43.491 | 66462.d61da037 | Census capacity parent suspend, guard/pressure |
| 06:49:18.086 | 66462.d61da037 | Resume, calm |
| 06:51:18.571 | 66462.d61da037 | Suspend, guard/pressure |
| 06:52:29.813 | 66462.d61da037 | Resume, calm |
| 06:53:52.391 | 3737.3d3cddc4 | Cargo-category cancel, danger/compressed |
| 06:53:52.414 | 17167.1318a087 | Remote execution stage cancel, danger/compressed |
| 07:02:41.124 | 18508.946d1f38 | Preview supervisor suspend, guard/pressure |
| 07:03:43.062 | 18738.d1f2026a | Actual Vite listener resume, calm |
| 07:04:13.414 | 18513.946d1f38 | Preview capacity parent resume, calm |
| 07:04:43.561 | 18508.946d1f38 | Preview supervisor resume, overdue |
| 07:07:25.172 | 18513.946d1f38 | Preview capacity parent suspend, guard/pressure |
| 07:08:24.436 | 18513.946d1f38 | Preview capacity parent resume, calm |

The three history StreamMux errors at 07:03:21.704, 07:03:22.044 and 07:03:42.733 occurred between the supervisor suspension and listener resume; the last was 329 ms before listener resume. This is strong temporal association, not proof of cause. No direct listener suspend record in this interval, preview cancel, or wrapper 18501 alarm was found. No cancel of census parent 66462 was found; cargo 3737's generic recorded owner and census log do not establish that it was the census process, so the exact SIGTERM sender remains unproven.
