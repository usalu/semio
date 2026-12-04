# Worker enrollment

- Group: `g1`. The user selected origin `g1-m18`. The live store had no directory for that origin. The first planning run targeted `g1-m17` before the correction and was never approved for enrollment.
- Host: Apple silicon Mac mini, macOS 27.2.1, 16 GiB RAM. The canonical checkout already exists at `~/Documents/semio`. The initial volume check showed 158 GiB available.
- Bonjour resolved the `g1-server` fleet service. The NFS and scheduler listeners answered, and the NFS export mounted read-only for verification. All 14 files in the server's provisioning kit passed the published SHA-256 checks.
- The standalone launcher and the native `repo` command installed successfully. Repo MCP read `repo://goals` and opened this ticket under `aioptimizedrepo`.
- macOS accepted the first administrator authorization but denied the AppleScript process access to Documents. Provisioning moved to a Terminal session using the verified kit.

## Enrollment checks

- The provisioning tool applied the fleet's sealed code to the local checkout before computing the dry run. It replaced 286 files, added 46 and matched 1,494. Previous copies of replaced files are under `.cache/f/lost/provision-code-20261204-025942/`.
- Adoption dry run compared 323,959 paths. Local and fleet heads matched at `ee3a328d0bc5`, with zero staged paths. It identified 3,039 stale paths and one conflict in the process runner. The adoption tool keeps the fleet's version and saves the local conflict in its recovery directory.
- The four new files belong to this enrollment ticket. The only other prospective published edit was a Windows shim with checkout-transformed CRLF endings. Its LF bytes matched the canonical Git blob exactly, so the local shim was normalized before enrollment.
- The NFS mount service is installed and the fleet store is mounted. The checkout comparison was made before enrolling either origin. The store still showed no enrollment for `g1-m18` immediately before launch.

- Adoption registered `g1-m18` in the store and published the four ticket paths. It published zero edits to existing paths. The actual run set aside 3,083 stale paths and five conflicts, saved the original Git index and applied the resolved files. The [adoption report](../../../../../../../.cache/f/lost/adopt-2026-12-04T02-06-45-800Z.md) records the local recovery paths.
- The provisioner stopped with exit 1 after the adoption reported outstanding replica entries. The Mac already had its identity and both generated LaunchAgents, so those agents were loaded in the user session. macOS confirmed the daemon is running and daily compaction is scheduled.
- Fleet preflight verified the identity, NFS mount and its options, a read/write probe of the store, the cache health check, the clock offset and Documents access. Its replica status, watcher and event-visibility checks timed out. Native build setup is pending.
- macOS TCC recorded a pending Network Volumes authorization prompt for the launcher. The direct shell could read and write the mounted store, while the replica reported `waiting-for-consent` when opening it.

- macOS granted the launcher's Network Volumes permission at 06:37 CET. The replica immediately regained store access and published attestations while processing the incoming backlog.
- The build sidecar initially lacked a local source module while the replica caught up. It recovered automatically around 07:09 CET, advertised the worker, published a pool heartbeat and began native readiness. The native toolchain stage finished, and the repo MCP stage was running at the next check.
- The same pinned launcher reached the scheduler endpoint from the login shell (HTTP 401 for a deliberately anonymous status probe) but failed to open the socket when run as a launchd job. The temporary launchd probe has been unloaded. The agent continues retrying. This matches the launchd Local Network failure seen during g1-m16 enrollment.

- At 07:27 CET the fleet store reported a fresh attestation with zero incoming entries for `g1-m18`. The replica's convergence receipt reported `converged`. Later shared edits briefly increased the queue again.
- A fresh preflight confirmed the daemon, mount, writable store and cache, but timed out on replica status, watcher and event visibility. It also reported the launcher Documents probe as waiting (the separately recorded running service probe passed) and found 11 tracked paths rejected by the fleet's path policy. The direct verify command exited 1 because its report validator rejected a drift record with a non-string `expected` field.
- The readiness runner completed `native` and is retrying `repo-mcp`. Its settled compile reached Rust and failed at `fleet-status/⌨️command/🦀️.rs:264` with `E0597` for `launcher`. Earlier attempts also saw source drift while the replica caught up.

- A direct replica status check subsequently exited 0 and confirmed `g1-m18` is syncing, the daemon is running and the store is reachable. The scheduler status command also answered. Its roster had 16 entries, with none for `g1-m18`. The build sidecar still reported socket-open failures.
- A later `repo-mcp` retry advanced past the earlier compile and then stopped because Rust's `cas/📋️status/🦀️.rs` source could not resolve a single file for module `observe`. The readiness runner retains its retry state.

- The missing CAS status modules arrived through replication. The next `repo-mcp` retry advanced past that missing-file failure and stopped at a separate source budget: `semio-framework-repo-cache-status` has 265,853 bytes against its 262,144-byte boundary. Its next automatic retry was scheduled. The replica attestation is still fresh with zero incoming entries, and the build agent still reports scheduler socket failures.

- The next retry built and published the `semio-build-scheduler` native helper for `darwin-arm64` from this Mac. The repo CLI build then failed on a missing `script_runtime` module, which appeared locally through replication soon afterward. The next `repo-mcp` attempt was live at 08:25 CET and waiting for its 1,638 MB memory reservation. The replica attestation showed zero incoming entries and a converged receipt. Scheduler socket retries continued.

- A longer launchd scheduler probe confirmed `FailedToOpenSocket` for repeated attempts. It was unloaded after completion. macOS treats user LaunchAgents and Terminal children differently for Local Network permission, and short-lived probes may exit before macOS can show an alert. [Apple technical note TN3179](https://developer.apple.com/documentation/technotes/tn3179-understanding-local-network-privacy)
- The readiness runner obtained a memory grant in its next attempt and reached Rust compilation. Its compiler broker closed without admitting the fleet-worker-report build script, so the attempt failed. The runner scheduled an automatic retry for 08:50 CET.

- A Network.framework probe using the same pinned launcher confirmed the exact scheduler connectivity blocker. The TCP connection in the login shell was ready. The connection under launchd reported an unsatisfied path with reason `localNetworkDenied`. The temporary probe was unloaded after completion. macOS Local Network permission is required for scheduler registration.

- The native `repo-mcp` stage finished successfully and installed the native repo command under `~/.local/bin`. The readiness runner advanced to `dependencies`. At 09:18 CET it was waiting on the dependency store lock held by the live `serve-raster-react-prototype` development run, PID 16912.

- On resumption the dependency lock holder had exited and the dependency stage had completed. The build-agent log records successful scheduler registration at 10:22 CET, re-registration after a dropped socket at 10:27, and registration following the 10:31 agent restart. An authenticated scheduler status check returned one live entry for `g1-m18` out of 13 workers. Its pool also claimed fleet work.
- The readiness runner advanced to `tools`. Attempts 6 and 7 failed before the Bun tool could be provisioned with `Actual inherited control restriction required` in the shared repository's tooling-store path. A newer revision of that provisioning code arrived after the failure. The runner scheduled its next retry for 10:55 CET.

- The next tooling run passed Bun provisioning, built Trunk, and finished with exit 0. The native readiness runner moved to `workspace`, initially waiting on the fleet cache. The local workspace stage started at 11:26 CET. At 11:39 CET the live runner was reading the project graph, and the worker pool was taking and storing fleet work.
- The latest preflight passed worktree access, mount, store writes and daemon checks. Replica status, watcher and event-visibility subchecks exceeded its 60-second timeout, and the shared worktree still contained pre-existing paths outside the fleet's path policy. A stand-alone verify report checked 727,043 paths and returned six drift records and nine refused paths. No historical ticket paths were changed as part of this enrollment.

- The workspace setup verified the project graph inputs, began publishing sealed graph slices, and moved into its build commands. At 12:31 CET its readiness process was live and the workspace stage was still running. While that ran, the fleet pool recorded 442 stored outputs from this worker in one active wave. The latest replica attestation had zero incoming entries.

- The first workspace attempt ended after 5,854 seconds. The selected Nx build failed because `cargoFrozenLockCommandV1` was missing from an imported module in that snapshot, and 186 source inputs changed during the run. The current replicated source exports the symbol. The readiness runner classified the failure as source-transient and started a second attempt.
- At 13:24 CET the new attempt had finished its graph phase and was running build commands. Its process was live, and it was first in the scheduler writer queue behind a fresh holder heartbeat. The replica attestation again showed zero incoming entries.

- The second workspace attempt passed all 11 Nx tasks in its setup build and exited 0 after 3,617 seconds. At 14:05:46 CET the runner wrote `.cache/f/native-bootstrap.done`. Local stage state contains successful native, repo MCP, dependencies, tools and workspace entries, and the fleet published `ready: true`, `state: ready`, and `refreshing: false`.
- At 14:07 CET the authenticated scheduler roster contained one entry for `g1-m18` with three running jobs. The agent log recorded successful jobs with exit 0. Replica status confirmed the daemon and synchronization were on and the store was reachable. A fresh attestation later showed zero incoming entries.
- Host `repo preflight` exited 0 with zero build graph errors or warnings. The topology preflight passed the bootstrap, daemon, mount, watcher, identity, cache and store checks. It returned exit 1 for 11 pre-existing tracked paths rejected by the fleet's path policy. These historical shared paths were recorded as a fleet finding.
- Full replica verification checked 731,292 paths and reported 12 drift records and nine over-length refusals. The store held blobs for each drift record. A repo repair request was issued for this replica at 14:12 CET.

- The repair reconciled 698 replica entries and cleared the local repair request. All seven paths reported missing by the first check were restored. Two subsequent full scans reported different sets of 19 and seven paths while the fleet was changing. No drift path persisted from one scan to the next. On recheck, the affected files had caught up to the scan's expected hash or their current bytes already existed in the fleet store. The fleet still reported the worker ready, converged and caught up. The full verify command has yet to exit 0.

- At 14:33 CET a new verify reported 129 drift records, including 124 paths that the scan saw before the store fold included them. The next verify reported ten records and repeated only five of those paths, all loose Git objects. The daemon then published those five objects. Their hashes were verified in the store.
- The daemon briefly deferred the new replica code while an NFS request was stalled, which was also observed on other origins. It reloaded automatically into the new code at about 14:38 CET. The new PID was live, the attestation reported the new digest and zero incoming entries, and the local convergence receipt returned to `converged`. The scheduler separately reported one active job on `g1-m18`.
- The scan that overlapped the reload checked 731,824 paths and found no missing or extra local files. It reported nine state mismatches and one content mismatch against a store fold taken while the fleet was updating. The three source files previously flagged for different content matched the expected bytes in this scan.

- The first scan started after the reload checked 731,853 paths and returned 39 drift records. All 12 loose objects reported missing were present on disk and in the fleet store on immediate recheck. The readiness and convergence receipts still reported ready and converged, and the fresh attestation showed zero incoming entries.

- At 14:47 CET the next full verify checked 731,965 paths and reported 24 drift records. The scan ran for 128 seconds. The distinct changes included Git objects and refs created during the scan, and source and ticket updates applied during the same interval. The local bytes of the changed framework files and the newly created Git objects were already in the fleet store on recheck. The fleet attestation still had zero incoming entries before the scan.

## Final enrollment

- Full replica verification exited 0 after checking 731,975 paths. It reported zero drift and nine paths refused by the existing fleet path policy.
- The post-verification topology preflight ran all 23 checks. The worker identity, bootstrap, NFS mount and options, store writes, cache, clock offset, worktree access, daemon, file watcher and compaction checks passed. The command exited 1 solely because 11 tracked paths in the shared repository violate the fleet path policy. Warnings covered 23.7 GiB of free disk, the time synchronization probe, existing CRLF and spelling differences, and inbound event visibility of 94 seconds at the 95th percentile over 100 samples.
- The authenticated scheduler roster contained exactly one entry for `g1-m18` on `darwin-arm64` with ten slots and a fresh heartbeat. Earlier jobs completed successfully on this worker. The fleet readiness receipt remained ready, with no refusal, and the convergence receipt reported converged. The enrollment report was verified in the fleet object store during the final checks.

