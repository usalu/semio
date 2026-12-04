# Cache rollout scope for backing-volume recovery

The cache sidecar directly invokes the disk-recovery runtime when its backing volume blocks writes. Its production restart policy treated that runtime and its writer registry as foreign dependencies, with a six-hour quiet period and up to 24 hours of edit deferral. This applied to the recent bounded backing-volume collector improvement when deployed independently.

The schema now assigns the recovery entry point, core and writer policy to the cache role's normal handover window. The ownership check remains path-specific. Recovery tests and the separate disk-watermark runtime still follow the foreign policy. No reserve or collection limit was changed.

The three expected ownership cases failed against the original policy in the independent SQLite check. All five representative cases passed after the change. The managed restart-scope suite passed 32 tests and 76 assertions, including presence in the real closure and the contract that a majority of that closure remains foreign. Scoped whitespace checks passed.

The locally computed exact cache closure is `4753acec373a38a10a6776f8f5e384a0c757b69a7bf4bc9685f7ee0721f45032`. A read-only rollout watcher awaits a matching role and a fresh authenticated cache status. Its logs are under the ticket's generated folder. Before the edit, at 16:34:11 UTC, the cache accepted zero writes and rejected 10,939, with the backing volume 19,166,665,113 bytes short of its reserve. The deployed result and a successful write still need to be observed.

The existing Dev CAD, native checks and macOS fleet waiter were live. Port 6020 refused the direct check. The macOS waiter remains responsible for submitting the Pane verification once the cache and a compatible worker are ready.

At 16:52 UTC the cache host reported a new on-disk closure, `c37e398045fb`, while the authenticated endpoint and role record still identified the prior serving process. The latest local closure was `05293bf95cb4` with the same cache-owned digest as the tested change. The remote digest differed, so this is not a rollout receipt. The authenticated endpoint still reported zero accepted writes, 20,842 rejected writes and 59,540,983,808 backing bytes free. The local Cargo run was live at 914 seconds, the Dev graph retry reached 635 owner checks, and port 6020 still refused the direct check. The rollout and full History receipt observers both stayed live through the 55-second poll.

### Exact live rollout at 17:03 UTC

The published cache role switched to PID 60113 and marked running and disk closure `be62239b8b62` current. A fresh local production closure computation returned the full matching digest `be62239b8b62f48e7af4b53896fe1b9b9277d11481336185ccb19811c361b8e7`. The replica journal had already confirmed publication and server consumption of the recovery and restart-policy files. The authenticated endpoint confirmed a 17:02:23 UTC start.

The 17:03:25 UTC authenticated sample showed 66,652,835,840 bytes free on the backing volume, 7,389,417,472 bytes above the last observed old-process sample. The backing reserve remained 79,573,006,745 bytes. The sample still showed effective free space equal to reserve, zero accepted writes and 265 rejections. This proves activation of the current production closure. Capacity recovery is still incomplete.

At 17:04:46 UTC the same authenticated serving generation reported 67,459,522,560 backing bytes free, a further increase of 806,686,720 bytes. Accepted writes were still zero. The macOS Pane waiter remained live.

The local replica's broken TypeScript lane reported TS2769 in the disk-recovery image-launch test. The assertion had given the Bun matcher a union of a string and undefined. The fix preserves the two environment cases with their corresponding matchers. Scoped whitespace checks passed and the replica accepted the changed path. The focused Bun test command remained queued during a verified poll and the edit-health lane has not published a fresh result. History and Engagement both reached their real Repo Cargo routes and were held by host admission. Dev still had no listener on port 6020.

At 17:06:44 UTC the same running cache generation reported 68,930,469,888 backing bytes free, 10,642,536,857 bytes below reserve. It had accepted zero writes. The focused Bun test and macOS Pane waiter were both confirmed live over another 55-second poll. Repo's scheduler showed the CAD History and Engagement tickets active while host capacity still deferred both 1,665 MB requests. An aged 4,096 MB TypeScript edit-health request was ahead at the memory gate. The host had negative effective headroom, so changing queue order would not have admitted either CAD test at that sample. The existing Dev retry advanced to 659 owner checks and port 6020 remained unserved.

At 17:19:51 UTC the current cache epoch reported 68,449,091,584 backing bytes free and zero accepted writes. The exact observer for the superseded `4753acec373a` source cut was retired after the newer live rollout had been verified. This affected only the local read-only poller. The macOS Pane waiter and authenticated status path remain live.

The managed Dev launcher, History receipt observer and Pane waiter all remained live through the latest bounded 55-second poll. Dev was still waiting for its initial memory reservation after 511 seconds. Both managed native jobs continued reporting progress with no named verdict yet. Port 6020 still refused the direct check.


### Local fixture test terminals

The image-launch suite later completed with three tests and 39 assertions. The grouped ready-drain and fleet-collect suites completed with 38 tests and 3,512 assertions. Those are completed local test verdicts for the corrected fixtures. The overall edit-health status last observed was still the prior broken epoch, so no fresh workspace-wide TypeScript health result is claimed.
