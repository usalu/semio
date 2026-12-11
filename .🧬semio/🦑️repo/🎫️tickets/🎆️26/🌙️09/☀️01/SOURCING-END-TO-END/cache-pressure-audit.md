# Cache Pressure Audit

At 23:39 UTC `repo cache status` reported the host 15.81 GiB below its 22.75 GiB free-space reserve. Rust held 31.65 GiB of host blocks, with 24.05 GiB in use and 7.60 GiB reclaimable at host level when idle; products held 20.08 GiB, with 19.36 GiB in use and 730.74 MiB host-reclaimable when idle. Products was 13.13 GiB over its current fair target and graph 1.51 GiB over. This snapshot does not establish which partition grew since 22:33 without a comparable earlier measurement.

`repo cache gc --dry-run --reclaim=5GiB` is the documented lease-aware candidate inspection; actual `repo cache gc` collects eligible retired, old and over-budget areas while excluding held and recently used entries. The command documentation says owner-kept Cargo and Bazel areas are reported rather than removed. Idle-image compaction requires an idle image and cannot be assumed safe or effective during active Rust work. An automatic collector was already owned at inspection, so no additional collector or deletion was started.

## Cache Prune Lease Boundary

`CachePruneScript` scans Cargo build and target units, incremental units, finalized stale incremental sessions, Vite and agent directories, then delegates test-evidence retention. The age and budget plan excludes held and recent units. Both normal and dry-run paths first acquire the exclusive cache-prune lease and then the exclusive Cargo store lease with `wait:true`; an active shared holder of that store delays even the scan. The separate `--stale-incremental-only --profile <profile>` branch uses profile maintenance authority, but its reclaimable bytes and profile eligibility were not measured. Fixing root cleanup child authority alone does not bypass these required leases.

## Admission and Lease Snapshot

At approximately 23:51 UTC `repo leases status --all` showed no registered held or waiting Cargo store or cache-prune lease. It did not establish that `repo-mcp:install` held an exclusive Cargo lease. The machine admission snapshot showed the 768 MB command queued behind older larger requests and a separate maintenance grant running. Repository capacity help lists cache GC as an admitted operation, so a GC dry run is not an assured queue bypass. No supported light invocation retaining the authenticated root Script authority, nor a specific safely reclaimable offline output, was established. No cleanup or process change was performed.

## Updated Partition Attribution

The later status reports Rust use rising from 24.05 to 29.23 GiB and Rust host blocks from 31.65 to 35.51 GiB since 23:39; products usage stayed at 19.36 GiB while host blocks fell from 20.08 to 19.79 GiB. Rust has 6.28 GiB and products 431.98 MiB of unused image blocks reported reclaimable at host level when idle. These are not individual old files or immediate reclaim guarantees. The authenticated Cargo prune dry run reported zero units and zero bytes. Cache GC documentation protects held, recent and pressure-pinned entries, and reports owner-kept Cargo/Bazel areas without collecting them; its idle image return requires an idle image. The ledger target is a quota goal, not proof of eligible bytes. No exact individual old output was established as safely reclaimable.

## Image Reclaim and Fleet Store

`reclaimImageIfQuiescentV1` in repository caching `♻️reset/🧰️maintenance/🟦️.ts:185` first attempts online return under a shared image lease. If online-only and ineffective it reports `compiler-active`; offline reclamation requires a nonwaiting exclusive `native-fixed-image` lease and reports explicit skip reasons including `lease-timeout`, `not-due`, `retirement-pending`, and `reclaim-failed`. The underlying `reclaimNativeImageV1` in process storage `🍎️image/♻️reclaim/🟦️.ts:32` performs a detach and UNMAP-capable attach, waits for allocation to settle, and cleans up with cancellation checks. Status shows estimated slack, not the exact current OS detach or lease blocker.

`/Volumes/semio-store` is an explicitly recognized fleet remote-store mount in `remote-cache/🛰️fleet/🟦️.ts:184`; the inspected registry did not establish it as an eligible local temporary/compiler store. No access or mutation of the network store was attempted.

## Cargo Prune Scan Scope

`scanCacheAreas` and its maintenance lease use `cargoDirectories(repoRoot)`, which resolves the Cargo environment and `.cargo/config.toml`. The current checked-in config points to default lane `.cache/b/r/m/u/l/d/b` and `.../d/t`; that lane was absent at inspection. The actual `u/l` had other lane directories and shared `u/r` had entries. Therefore the zero-unit dry result does not establish an empty shared compiler cache or measure other lanes. A safe correction must derive each actual compiler layout and its matching lease and separately respect the shared unit-cache retention authority; merely scanning more paths while keeping the default-lane lease would be unsafe. No supported exact retired-unit owner route was established in this inspection.

## Inactive Compiler Owner

`⚡️caching/🧹️pruning/🏪️budget/📜️script.ts` registers `cache-retire-inactive` with `preview`, `retire`, `preview-historical`, and `retire-historical`. It requires an authenticated Script invocation; preview writes a plan to diagnostics or an explicitly configured artifact directory. Current-store operation derives the invocation build mode and projects `b/p` plus `t/p` for prototype or `b/r` plus `t/r` for release under the compiler image. It waits for compiler writer custody and uses the authored 4 GiB retention, target-available and deletion limits. This inspected owner does not select `u/l/qeabc71`, `u/l/p59ee2` or shared `u/r`; planned logical bytes do not themselves prove recovered host blocks. The named quarantine was not found under the inspected products root. No maintenance operation or store mutation was performed.

## Detached Uploader Image Pin

The fleet uploader spawn helper in `⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/📤️uploader/🟦️.ts:66` documents avoiding a Cargo-image working directory but sets `cwd: root`; for the observed root `.cache/b/r/m/u`, that is still inside the Rust image. It spawns detached with ignored stdio and registers a spool sidecar that may restart the worker. The `fleet-upload` command invokes `drainUploadsV1` without an AbortSignal; the separate GC command installs signal handlers, but no equivalent uploader stop or suspend command was found. The drain loop has a `finally` to settle tasks, release pins and the claim when it exits cooperatively; raw signal behavior was not established as invoking it.

A focused source correction would choose a validated host or workspace cwd outside mounted images while preserving the explicit absolute spool root, and wire graceful cancellation into the uploader command and its existing signal-aware loop. A real detached-child fixture should verify cwd and clean termination with pending spool. An external cwd removes this particular persistent pin but does not replace image leases or handling of open descriptors. No process was signaled.

## Source-Cut Product Generations

At inspection product cut `0c38f394866c19752ff88348aaa8417402b7c017c8be9010582cdc8f58d6834b` contained 686 files, 1,836,618,722 logical bytes and 1,838,657,536 summed allocated file blocks. APFS sharing and the sparse image mean the allocated sum is not a host-byte recovery guarantee. The active `283f3c11863fb94311aefe7b20f3a475b5e40c338c4c6d2dd3e2c3cbde52a7f3` product root exists and was not touched. No source-cut product-specific lease-aware retirement command or eligible orphan plan was established by this source inspection. An expired source snapshot alone does not prove its product publications are unheld. Actual collection needs the publication owner and fresh lease proof; host recovery also depends on the image return.

## Native Installer Generations

`~/.local/share/semio/repo/current.json` selects prototype generation `1f40926072f29de837268e78e4e80d6b1d1a4e5121b440f66e0a1b218c825c84`; `dispatch-native.json` independently pins generation `f0ac8dcabacb2ed0943f2106dd38f8b3f5ff1cd1b0a5f56a972674a7fd23963e`. Both are explicit installer references. The nine executable files each measure approximately 219.8–221.4 MB, but block sums are not guaranteed exclusive because of filesystem sharing. The native installation generation and dispatch owners were inspected; no supported generation-retirement command was established, and the visible removal code cleans a temporary stage. Live and queued executable reachability was not independently established, so other generations cannot be declared safe to delete based on their age or pointer absence. No mutation was performed.

## Unit Cache Collector Routing

Current `repo cache gc --area=unit-cache,cargo-store` routes the first selected Cargo area through `cargoIncrementalReclaim` and `collectRustImageV1`, with a mounted image shared lease and single-flight claim (`🏗️build/🧹️cache-gc/⌨️command/🟦️.ts:207–253`). That collector runs temporaries, sessions, old runs, units and stale targets before its idle-lane stage (`⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/♻️auto-reclaim/🟦️.ts:69–88`). The direct single-flight command uses a different owner path, so the observed result does not by itself prove Warden failed to route.

The existing `u/gc.log` includes a watcher that ended quiet after 4,502 rounds and 10 collections, reporting 3,456,851,968 bytes freed, and a later watcher that ended superseded after 964 rounds and two collections with zero freed. The watcher intentionally exits on quiet, stalled, expired or superseded; compile rechecks can relaunch it. Exact incident attribution requires the matching Warden and sealed-worker logs, including claim and per-stage progress. No source fix was established from current evidence.
