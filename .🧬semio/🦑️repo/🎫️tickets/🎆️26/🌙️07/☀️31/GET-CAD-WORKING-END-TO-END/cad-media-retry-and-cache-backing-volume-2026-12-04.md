# CAD media retry and cache backing volume evidence

The mounted Media retry moved off its predecessor wait. Repo child PID 20025 captured frozen snapshot `ca19d4629c97` over 178,476 files. It had yet to write a named test verdict. The downstream Import Progress and History retry owners remain live. Dev advanced to 151 completed owner checks with 142 restored checkpoints in its replacement attempt. The HTTP probe still refused connections.

The signed g1-server cache scan `39c55fcc235e` remained on PID 39102 and advanced to `1796400044601`. Its independent status endpoint at 15:59:45 UTC recorded zero accepted puts, 11,023 rejections and 10,641,746,165 effective free bytes, exactly its reported reserve.

For an owned sparse cache image, `measureCasPartitionV1` returns the smaller of inner free bytes and the sum of the inner reserve and the backing host's available bytes above its reserve. Once the backing host is at or below its reserve, that second term stays at the inner reserve. The remote status field therefore establishes zero write headroom, but does not tell how far below reserve the backing host is. An origin-filtered storage query timed out, so it supplied no independent backing-volume measurement. The local host CAS report is separate and cannot fill that gap.

The cache role's watermark tick already calls its bounded host-floor collectors when the effective free space is below the policy target. A precise next change should publish the inner and backing measurements together and preserve the effective admission calculation. That would identify which volume needs relief and let recovery target the raw deficit rather than guessing from the clamped value.

## Authenticated backing-volume telemetry

CAS partition measurement now retains the raw inner-image and backing-disk free bytes when both are measurable. The authenticated remote cache status carries the image free bytes and the backing disk's free and reserve bytes in its closed schema. Effective write capacity still follows the prior reserve calculation. This changes observation rather than the cache's admission or collection rules.

The new localhost HTTP test distinguishes an image with 60 GiB free from a backing disk with 1 GiB free. It verifies the unauthorized response and both schema validators, including rejection of negative backing values. The shared 96-row image measurement fixture verifies that raw values survive alongside the independent Python oracle's existing effective values. All 9 tests passed with 254 assertions. The scoped whitespace check passed.

The local production cache closure measured at `394c3c7eae175d6065025a6876d54d8d2ade180072197f11ce71e9e30bbf4549`. The fleet ledger still showed PID 39102 on `5abd23dbd955` with a different disk closure at the last sample. A read-only observer is live for the tested closure. I retired an earlier read-only observer that was waiting for a superseded local digest before any rollout observation. Neither observer sends a maintenance request.

The existing cache maintenance preview remains separate and signed on the running PID. Its last observed progress timestamp was `1796400245124`. Import Media reached the intended `cargo cargo-test` route on its held source without a named verdict. CAD Dev remains in the graph capacity queue, with no endpoint readiness evidence.

## Backing disk recovery uses the raw deficit

The cache host's bounded floor recovery now runs against the backing disk when an owned image needs additional growth room. It converts the effective image target into the backing reserve plus the needed growth above the image reserve. It reads raw backing free bytes after each existing floor collector. If the backing disk is already sufficient, the floor collectors do not run just because the image itself is full. Mountless and unmeasurable cases retain their existing handling. CAS write admission continues to use effective free bytes, with both reserves enforced.

The regression simulated a 1 GiB backing disk observation. The previous path reported 9.96 GiB and an 11.96 GiB target because the image's reserve hid the backing deficit. The corrected path reported 1 GiB free and a 76.08 GiB backing target, independently checked in SQLite. A second case verified no backing cleanup when only the image was full. All 9 disk-floor tests passed with 67 assertions. The scoped whitespace check passed.

The combined recovery and telemetry production closure measured `88882605257faa6b75aab2b7cb3aff9baea1c1b3ed79f80d96929526f340059b`. A read-only watcher awaits that deployment. It replaces the observer for the superseded telemetry-only closure. The existing maintenance scan has not been restarted or replaced. Its signed progress advanced to `1796400602510` with no terminal result.

The local Pane retry moved through its admission observer and invoked the two exact Cargo laws. Its build has yet to emit named assertions. Import Media is waiting for its local capacity reservation and Dev still reports graph admission waits.

## Fleet replica and active gates

The g1-server role ledger now reports the tested `88882605257f` cache recovery closure on disk. It still reports PID 39102 on `5abd23dbd955` as running, so replication is verified and deployment is pending. The signed maintenance request `39c55fcc235e` remained on PID 39102 with progress through `1796400803710`. Its passive observer was confirmed live.

The Dev file check still found all three selected Wasm artifact manifests and the selected fonts manifest missing. Port 6020 refused HTTP. The active Pane and Import Media jobs each waited over 300 seconds for their 1,663 MB host reservations. The current snapshot is still awaiting Cargo results on those scopes. No duplicate test jobs or maintenance requests were launched.

## Live backing disk measurements after deployment

At 16:15:14 UTC, g1-server served the tested closure `88882605257f` on PID 98633. The authenticated endpoint confirmed the new response fields. The cache image had 36,599,259,136 free bytes. The backing disk had 66,019,823,616 free bytes against a 79,573,006,745-byte reserve, a shortfall of 13,553,183,129 bytes. Effective cache write capacity remained at its 10,641,746,165-byte reserve.

At 16:17:30 UTC, the same endpoint reported 65,468,882,944 free backing bytes against the same reserve, zero accepted writes, and 2,685 rejections. Backing storage was still getting tighter after deployment. The existing cache-host signed worker exposes only the content store class. Its preview measures reclaim inside the cache store and cannot by itself establish how many bytes return to the backing disk. The automatic backing floor currently covers only bounded Wasmtime artifacts, dead staging and fleet-store staging. Those are the existing safe authorities for immediate relief.

The earlier signed scan `39c55fcc235e` continues to show its last running record from the predecessor PID 39102. The new cache process has a distinct PID. Repo has not supplied a signed worker terminal, so the passive observer remains attached to the original request and no competing preview was sent.

Pane and Import Media still report local host memory pressure. Dev reached 46 completed owner checks in the current inventory pass.

## Bounded second pass for the backing disk

The ordinary floor collectors remain first. If their remeasurement still shows a shortfall on an owned cache image's backing disk, recovery can use the repo's existing bounded collectors for idle task views, finished run records, old land overlays and quiet source snapshots. The registry admits only derivable host classes for this pass. It resolves the collector's actual root and checks that it is on the backing filesystem before running it. Unknown or different devices are skipped. The pass remeasures the backing disk after every collector, and each collector retains its existing age, liveness and lease checks.

The regression failed before the second pass existed. It now verifies that ordinary floor collectors run first, an eligible same-device run-records collector follows, and a simulated different-device overlay root is skipped. All 10 disk-floor tests passed with 70 assertions, and the scoped whitespace check passed.

The tested closure is `fb8c6336501985a704ae900aa1baa5e897c5543900284764acd1b44f9e2db1b9`. The fleet ledger already reports `fb8c63365019` on disk, while PID 98633 still runs `88882605257f`. A read-only rollout observer is live for the new closure. The earlier signed cache scan has no new worker terminal.

Pane advanced from capacity admission to Cargo workspace selection. Import Media reached the implementation-source phase. Neither has a named verdict. Dev reached 151 owner checks in the current pass, and its direct HTTP endpoint still refused connections.
