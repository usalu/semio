# Status and Velocity, Dec 15 (14:15 CET)

## Progress against "end to end"

| Criterion | State |
|---|---|
| App boots and serves (`--source-cut`) | Launch 72 is building: it passed lane birth with a full 16 GiB lane and is now compiling native units. No launch has served yet since the Dec 14 regressions. |
| Browser journeys en + de (`run-all-journeys.sh`) | Blocked until a launch serves. |
| Sourcing TS suites | Regressions found on Dec 15 are fixed (12/12, see `ts-regressions-dec15.md`). Catalog integration is 7/3 and still needs declarations recaptured from a serving launch. |
| Sourcing Rust suites | Not rerun since Dec 14 (`rust-suites-dec14.md`); now running in parallel with the launch. |

## ETA

- **Serve:** the first serve is expected around 14:45–15:15, if launch 72 hits no new infrastructure failure. A cold build of the native units plus the 10-minute fleet-upload wait takes 45–60 min per launch.
- **Journeys:** about 30 min after the serve.
- **Close:** realistically this evening (around 17:00–18:00), if journeys need only small fixes. Each new infrastructure failure costs one more launch (about 1 h).

## Problems found and fixed today (launches 66–72)

| # | Symptom | Root cause | Fix |
|---|---|---|---|
| 1 | ENOSPC in browser-stage capture (66) | Products image full of outputs of dead source cuts | New collector `🧹️cache-gc/🪦️source-cut-products` (freed 3.3 GiB live) |
| 2 | Graph service "no progress for 120 s" (67) | MCP server rebuilds starved memory | Killed the stray MCP |
| 3 | Graph service deadlocked (68) | The daemonized service dropped its grant lineage, so the capacity override never saw it as kin of the waiting launch | Gate treats a requester descending from the sponsor as kin (`🌡️host-capacity/🎫️gate`) + test |
| 4 | `repo cache gc` crashed (69) | `cacheGcVerifiesToolsV1` missing | Implemented + test |
| 5 | Service SIGKILLed while queued for capacity (70) | Stall detector did not count "waiting for capacity" as progress | `createStartProgressV1` counts heartbeats while the admission wait is open + test |
| 6 | Storage refused, lane born at 7 GiB (71) | The idle 11 GiB lane of a stopped run was retired only when birth failed outright, not when the floor cut the birth short | Birth now retires idle lanes up to its want first (lane image tests 28/0 incl. new); verified live in launch 72 (idle lane retired, new lane 16 GiB) |
| 7 | `node_modules` dangling (71) | The fleet mesh disk collector retired the **dependency store image** `.cache/b/d` (its consumers are symlinks, never open files, so the "held" check missed it); the Dec 14 fix was not in the source anymore | Mesh policy `disk.imageKeptPartitions: ["d"]` + bilingual notice `mesh.image-store` + test; dependencies restored (`repo dependencies ensure`, exit 0) |
| 8 | Disk 19 GiB free (< 22.8 GiB floor) | CAS held 39.8 GiB (unit-cache entries 31.8 GiB plus an uncapped 35 GiB spool pin) | Spool pin capped at 8 GiB (agent, `📌️pin-plan`); `repo cache cas gc` freed 16.2 GiB → 36–38 GiB free |
| 9 | TS regressions | Owner-key length drift and completion-test drift | Fixed by an agent (`ts-regressions-dec15.md`) |

## Anticipated risks

- **Hub wasm tempfail (exit 101) on its first run:** it recurs on every launch and costs a warm rerun. It is not root-caused yet.
- **Fleet upload wait (600 s):** `native-helper:semio-build-scheduler` waits for another machine's upload even though the fleet is unreachable (the replica and mesh are booted out). It falls back to a local build but burns 10 min per launch.
- **Slabs compile errors seen in 71** (`semio-plugin-job-receiving`, `child`, `app-builder`) may have been caused by the missing dependencies. If they recur, they are real code regressions from concurrent work.
- **Mesh real-sshd e2e test** fails while the mesh agent is booted out. It must be rerun after restoring `tech.semio.fleet.mesh` and `.replica`.
- **Concurrent edits** by other agents can reintroduce removed fixes (finding 7 showed exactly that).

## Resource usage (honest)

- **CPU:** load 2–4 on 10 cores during the serial parts of a launch, so the host is *not* saturated. The critical path is serial: the launch pipeline cannot be parallelized from outside.
- **Memory:** a launch holds a 2.8 GiB grant and the graph service 1.5 GiB. A parallel cargo or test run competing for capacity is exactly what starved launches 67 and 70, so heavy parallel builds during a launch slow the critical path.
- **Agents:** while launch 72 builds, independent off-critical-path work now runs in parallel: the Rust sourcing suites and verification of the fleet uploader tests. Read-only audits go to Haiku.
- **Shared fleet:** unusable this session (replica and mesh booted out to stop deletions), so everything runs on native tools.

## Clean long-term solutions for development speed

1. **A protected-resource contract for collectors.** Every collector (mesh disk, cache gc, CAS, lanes, products) should consult one declarative registry of "in use" roots, including *symlink consumers* such as `node_modules` → deps image, before deleting anything. Today each collector reinvents its own "held" check, and findings 1, 6, 7 and 8 were all collectors that disagreed.
2. **One disk-budget arbiter instead of four floors.** The mesh trigger (28 GiB), host floor (22.8 GiB), CAS reserve (27.4 GiB) and lane birth all decide independently. A single arbiter that plans evictions by value (rebuild cost / bytes) would stop the cycle of thrash, delete and rebuild.
3. **Fail-fast launch preflight.** Before minutes of build work, check: dependency links resolve, the disk projection covers the lane want, the capacity grant is admissible, and the fleet is reachable (if not, skip upload waits immediately). This would have turned launches 69, 71 and 72's 10-minute wait into instant, actionable errors.
4. **Fleet-unreachable short-circuit.** When the fleet mesh is down, `fleetSetupOutputV1` should build locally without waiting for "the other machine's upload".
5. **Resumable launches.** Persist stage completion per source-cut digest so a relaunch after an infrastructure-only failure resumes at the failed stage instead of rebuilding wasm passes. The current cost is about 45 min per retry.
6. **Root-cause the hub wasm tempfail** so every launch does not pay a guaranteed failed attempt.
7. **Regression guards for fixes in shared, concurrently edited files.** Finding 7's fix vanished, so each infrastructure fix needs a test in the module's suite *and* a fast smoke check (`repo doctor`) that runs on every launch, so a lost fix is caught within seconds.
8. **Structured launch status.** Use a machine-readable `status.json` per launch (phase, waits, holders, ETA) instead of grepping bilingual logs. Agents spend a large share of tokens parsing log tails.
9. **Capacity-aware agent scheduling.** Let `repo capacity` expose "safe parallel slots" so coordinators can saturate the host without starving the critical path. Today saturation and starvation are guesswork.
