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

Pending Local Network permission, release of the dependency store lock, scheduler registration, successful end-to-end verification and completion of the native readiness runner.
