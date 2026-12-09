# Status and Development-Speed Recommendations (2026-12-08 13:05 CET)

Earlier reports: [dec08 am](claude-status-and-speedups-dec08.md), [close summary](claude-close-summary-dec07.md).

## Progress

| Check | Result |
| --- | --- |
| WASIp2 component from a source snapshot (linked 07:33) | **20/20** actor invocations (2D/3D/5D editor and viewer in en/de, constrained, file picker, import cancel, renderer, translation, checkpoint). The descriptor Pack and JSON match the committed descriptor (6 apps, 288805 bytes). |
| Snapshot proof | All 11382 Cargo closure sources are byte-identical to the frozen snapshot, so the result cannot be affected by edits from other sessions. |
| Browser core | Verified on the Dec 7 19:50 build: bindings, catalog, Vite bundle, four Board sessions in Node, both painted 2D boards schema-valid. |
| Action-bus admission test | **36/36.** The test was fixed to drive the fixture's exact-quote API; no production change. |
| Capacity ledger lock race | Physical lock **2/2**, capacity ledger **32/32**, live Rust/TS cross-writer exclusion **3/3**. |
| Ticket-script audit | 15/15 data-driven cases, including the new snapshot-baseline cases. |
| Registry descriptor test | **23/23**, run directly with bun after the stale fixture labels were fixed (`repo test-file` is still blocked by stale binaries until `repo` is reinstalled). |

**Expected finish:**
- The registry verdict should arrive in about 15 to 40 minutes, depending on memory and on other sessions.
- I then clean up and close the ticket, about 30 minutes after that.
- If the registry run is killed again by another session's change, I close with it documented as an outside blocker, since everything else is verified.

## Problems today and fixes

| Problem | Cause | Fix |
| --- | --- | --- |
| Snapshot WASIp2 compile error (`Puzzle3dKindCompatibilityKey: Ord`) | Another session made `KeyOf::Key` require `Ord` (03:17) | Added `PartialOrd, Ord` to the 2D, 3D and 5D Puzzle compatibility keys |
| The post-build audit refused the snapshot build ("9285 paths changed") | On a fresh lane's first link, paths outside the watched trees had no recorded digest | Added a `baseline` of snapshot digests, test first (3 new cases), plus the independent `audit-snapshot-closure.py` |
| `repo tools exec` refused the snapshot ("exceeds the host path contract") | I had put the snapshot under the ticket's `🗑️generated` folder, against the CLAUDE.md path rule | Snapshots moved to `.cache/s/<lane>` via `snapshot_base`; the longest path is now 227 characters |
| "Bounded physical Source revision required" | `repo` started inside the snapshot loads its own TypeScript sources from there and refuses hard-linked files | Snapshot lanes call the pinned Cargo directly |
| Every `repo cargo` call refused ("ingress unavailable") | Another session edited the Cargo request contract at 06:59; the installed binary embeds the old one | Native tests run through `claude-native-tests.sh` (pinned toolchain under `repo capacity run`) |
| Capacity ledger `bad-format` roster case failed | Another session's test depended on whether PID 123 is alive on the host | Owner liveness is now explicit, with a new `bad-format-ended` case |
| The earlier action-bus fix did not hold | The refresh was not due inside the fixture's loan | The agent rewrote it on `refreshed_turn_with_decoder`; I verified 36/36 |
| Registry generate crashed (`/Users/ueli/.../trace.log`) | Another session's debug tracing, written with a hard-coded macOS path, in 8 `repo` files | Left alone while that session was investigating; removed by about 09:20 |
| Every rustup `cargo` failed ("could not choose a version") | The root `rust-toolchain.toml` was deleted from the live tree, with no replacement | Restored with the committed content (08:07) |
| Registry dependency install refused (inodes) | `/home` was at 99% of 5.97M inodes while 158 GB was still free | Deleted my finished build lanes and ran `repo clean` (82k → 449k free) |
| Host stopped admitting work ("Waiting for host recovery") | My whole-tree browser snapshot used about 298k inodes, with dependency installs adding about 72k | Stopped the browser snapshot build and deleted the snapshot (47k → 317k free); the browser stays verified by the Dec 7 build |
| Browser snapshot `semio-hub-puzzle` killed by SIGTERM | The memory guard, with memory short while the sidecar's `repo-mcp:install` was running | The retry wrapper handled it, before the build was stopped for inodes |
| `repo clean` crashed ("Original parent Script process invocation required") | Apparently another session's unfinished process-routing change | Not fixed; it had already freed data |
| Seventeen stale waiter jobs | Leftovers from finished agents | Stopped |
| My own `pgrep -f` killed my shell | Self-match | Re-ran without the pattern; the pitfall is already in memory |

## Anticipated

- More breaks in shared tooling from other sessions. Today: the contract edit, the debug tracing, the toolchain deletion, the launcher move and the routing change, roughly one every 1 to 2 hours.
- Inode pressure returning as dependency installs grow. The host is at 95% of inodes.
- Memory: 16 GB with swap full and load 22 to 24. One 5 GB compile at a time.

## Resource use

- **Memory** is the binding limit. The capacity gate admits about one heavy compile plus one or two small jobs. I serialized my suites so they would not starve each other, and ran the registry test only when admission allowed.
- **Inodes** became a second hard limit today. I freed about 530k in total.
- **CPU** is not the limit: load is 22 to 24 on 12 cores, mostly other sessions and the fleet.
- **Agents:**
  - Today: 1 Sonnet agent for the action-bus test, done in 3 minutes.
  - Overnight: 6 Sonnet and 3 Haiku agents.
  - More agents would only queue on the same memory and inode gates. No independent read-only work is left.
- **The shared work fleet** was not used. Its sidecar is busy with `repo-mcp:install` on this host, so I stayed native, as the goal allows.

## Clean long-term speedups

1. **Closure-only snapshots owned by `repo`.** The whole-tree snapshot proved the idea: a frozen, content-addressed input stops edits from other sessions from invalidating a 2-hour build. But it costs about 300k inodes, half of them directories.
   - `repo` should snapshot only the Cargo input closure: workspace manifests, the lock file, toolchain and config, and the sources in the last depfiles.
   - It should use one stable path per lane, so the Cargo cache stays warm.
   - Its own TypeScript reader should resolve against the live checkout, never the snapshot.
2. **Shared tooling that cannot be half-broken.** Five fleet-wide breaks today came from in-place edits to shared infrastructure: a contract edit without a binary update, debug tracing with a host path, a deleted toolchain pin, a directory move and a routing change.
   - Infrastructure changes should land atomically, as a code, contract and binary set.
   - A pre-land guard should reject absolute host paths and missing taxonomy-required root files such as `rust-toolchain.toml`.
3. **Contract and binary in lockstep.** The installed `repo` refuses all `repo cargo` calls the moment the live Cargo contract changes. Either the binary reads the live contract, or a contract change must ship with an automatic fleet-wide binary upgrade.
4. **Inode-aware capacity.** The capacity gate already watches memory and disk bytes. Inodes should be a first-class admitted resource per job (dependency installs, snapshots), with per-owner accounting. The current reclaim was "futile" 38 times.
5. **A flatter physical layout for generated trees.** The deep emoji taxonomy is great for authored sources, but mirrored or generated copies pay one inode per directory. Generated mirrors should use flat, content-addressed layouts.
6. **A fast scenario loop.** Rerun one named guest scenario against an existing component in minutes. Without it, every Puzzle proof costs a 2-hour compile.
7. **Hermetic tests.** Host-dependent fixtures (PID 123, `/Users/...` paths) and test-only quote paths cost hours of triage. Tests should spawn the process state they need (as the roster fix does) and use the fixtures' exact-quote APIs.
8. **Uniform retry contracts.** Exit 75 and 76, the warden's SIGTERM, "restart with the current implementation" and inode refusals should share one machine-readable "transient, retry after N" signal. Then no wrapper needs pattern matching on log text, which missed cases today.
