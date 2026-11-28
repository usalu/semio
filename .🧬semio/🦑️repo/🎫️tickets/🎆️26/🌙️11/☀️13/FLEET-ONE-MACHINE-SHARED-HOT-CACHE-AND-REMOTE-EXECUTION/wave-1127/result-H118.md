# Result H118: one resident host per machine, host memory plan, watchdog wired everywhere (STAGED, not landed)

Stage for the landing train (H101): `/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H118/stage-H118` (41 files: 28 edits of live files with recorded bases, 13 new). Scripts: `T/🧰️scripts/H118/` (`mkrun.py`, `runt.sh`, `runall.sh`, `measure-hosts.ts`, `host-child.ts`). Land: `repo land --wave "Wave 1127" --lane H118 --title "One resident host per machine, host memory plan, watchdog wired" <stage>`.

## H115 is live
H115 landed while I worked (its files are identical to its stage). The stage therefore holds only my changes; the five H115 files I edited are staged as edits with the live base: watchdog `🔣️.json` (+`invocations`, `store.orphanKeepMilliseconds`), watchdog `🧬️schema/🔣️.json` (same), watchdog `🗄️store/🟦️.ts` (orphans forgotten after an hour; prune takes `alive`), watchdog `README.md`, machine-daemon `README.md`. Everything else of H115 is untouched.

## What changed
1. **Resident host (`🏡️resident`)**
   - Memory: new `🏛️service/🌐️host/📏️memory` maps the host (resident size less warm index, slice-worker heap+extra, clients, warm workspaces) onto H115's `planDaemonMemoryV1`. `sweep` applies it: the plan's releases are executed (idle, surplus over 8, least recently used, never one in flight); if it does not fit while nothing runs the host clears itself and retires (exit 75, restart as before); while a read runs it is not cut, the bilingual alarm `host-memory-over-plan` goes to the host log (once a minute). `HostPolicy.maximumResidentBytes` 2.5 GiB -> 1 GiB (= daemon budget, test), `maximumIndexBytes` 2.5 GiB -> 512 MiB.
   - One host per machine: for a sealed implementation (`SEMIO_SEALED_DOOR_DIGEST`) `hostEndpointsV1` drops the checkout from the identity (root empty), so a successor started from any checkout supersedes the previous digest. Hand-over is faster: `supersededGraceMilliseconds` 60 s -> 15 s, `supersededIdleConnectionMilliseconds` 300 s -> 60 s; a read in flight keeps the old host until it answers (unchanged, tested). Live digests stay one host per checkout until H94 snapshots are live (the digest of a live tree is checkout-bound; sharing it would make two checkouts supersede each other forever; test).
   - The new files are added to `HostPolicy.serviceRevisionFiles` (memory, machine-daemon, watchdog folders) so their edits change the host digest.
2. **Watchdog registrations** (new `🩺️watchdog/👁️observe`, best effort: a dead registry, `SEMIO_WATCHDOG_DIR=off`, or a test runner without its own registry never changes the operation): `repo land` (flow `ports.watch`, stages stale-bases, overlay, gates, slot-wait, locks, apply; one record per run under the lane), graph reads (`requestInvocationPlanV1`: load, resolve, publish), `repo run|run-many|affected|exec|test|cargo|typecheck|<family> run` and `test-file` (`runRepoInvocationV1`: plan, capacity-wait, execute, publish; table `invocations`), host plan requests (`daemon-request`: admit, execute, agent from the frame).
3. **Fleet status**: source `watchdog` (`readFleetWatchdogV1` reads the registry only, no write, no process), facts `watchdog`, findings `operation-stuck|slow|orphaned` with the watchdog's own bilingual sentence; schema, seeded Python oracle extended.
4. **`repo doctor`**: area `watchdog` (probe, facts, rules `watchdog.stuck` error / `.orphaned` warn / `.slow` info, EN/DE, policy `rowsShown`).
5. **Rust MCP client: not done, designed.** `🔌️mcp` (Rust) maps tool calls to CLI spawns; the host speaks only plan/status frames, not commands. Reuse needs (a) the daemon serving commands (H115 design step 4), (b) a Rust frame client (hello/capability from the key file, request, cancel, progress), (c) a cargo gate. Order: daemon `command` frame in the host first, then the Rust client, `repo mcp` keeps the CLI fallback only behind `--no-daemon`.

## Tests (tests first; run in a scratch tree `/private/tmp/h118r`, path length forced a short root)
New: watchdog observe 8, host memory 6 (table + 300 random moments vs independent Python model), machine hand-over 4 (real sockets: sealed cross-checkout supersession, in-flight read, live digests never supersede), host watch 3, land watch 5, invocation watch 5 (command table vs Python matcher; real host + real client). Edited: host-identity +1 (tag also from Python hashlib), fleet-status seeded oracle (36/36), doctor fixtures/oracle/probes (watchdog case, 25 pass). Existing suites rerun against the stage with the same results as live: host 39/39, plan 19/19, land 32/32, cancel-first 3/3, reload 12/12, revision 5/5, generation-cap/handover, cancel 37/37, doctor 17/17. Pre-existing failures identical on live (not mine): resident supersession-drain 2/7, start-identity 0/3, lost-start, late-attach, load-outlives-idle, plan-answered (spawned-service ENOENT); doctor probes capacity and storage.

## Measurement (local harness, own temp runtime, live fleet untouched; `measure-hosts.ts`)
Four real stub hosts, one new code digest every 20 s, 100 s tail:

| | before (live) | after (stage) |
|---|---|---|
| peak hosts alive | 4 | 2 |
| mean hosts alive | 2.00 | 1.27 |
| peak resident of all hosts | 304 MB | 147 MB |

Real data (`exit.log`, 16 hosts, 3 days): superseded hosts overlapped their successor for a median 129 s (min 92 s, max 7588 s while a read held it); worker heap+extra at exit median 1.6 GB, max 5.1 GB. The stage cuts the grace overlap to about 15-20 s; the worker memory is bounded only by the 1 GiB plan (an idle worker over budget retires the host), the real size of a read is still set by narrow reads (H102/H38/H56).

## Landing restarts
Host: the digest of the host files changes, so every resident host restarts once (clients follow the successor; reads in flight hand over). New `HostPolicy` values apply to the new host only. Nothing else restarts; workers' workspace stage restarts as for any build-system landing (areas resident, land, invocation, fleet-status, doctor, watchdog): land in a slot.

## Unverified
- Sealed one-per-machine is tested on real sockets but not live (no sealed digests yet); macOS file-access consent of a host serving two checkouts in different protected folders untested.
- Memory plan counts worker heap+extra, not process-tree RSS; real worker behaviour under the 1 GiB rule (host exit 75 while idle worker is large) not run against a real 2 GB graph read.
- Windows not run. `repo land check`: see below.

## Land check
Final `repo land check` (scratchpad/H118/check3.txt): debug-lines, dangling-imports and **typecheck passed** (after adding the missing declarations `probeServiceV1` and `externalTerminationOfV1`, and `"handover"` in the failure code union, in the two resident `.d.mts` files, which are staged). rust and suite-law skipped. **tests gate red on three files that are red for reasons outside this stage**:
- `🚢️fleet-status/🧪️tests/🟦️.ts` 34/36 in the overlay (bazel slot reader, offload counters read the machine's real counters). A canary stage that only appends a blank line to that test file fails the same two tests in the gate, while the file passes 36/36 on live and in my scratch tree (36/36 with my changes). 
- `🧭️invocation/🧪️tests/🟦️.ts` 8/9 ("native bootstrap...", also red in my scratch tree without workspace root).
- `🩺️doctor/🧪️tests/🔎️probes/🟦️.ts` 16/27 in the overlay; on live it is 24/26 (capacity, storage-grow), in my tree with the new probe test 25/27 (same two).
All my new tests pass in the gate (resident machine-handover, host-memory, host-watch, land watch). H101 should land with the coordinator's accepted baseline for these three files (or `--outage`-free re-check when the overlay isolates machine state); nothing else is open.

Cleanup note: scratch run tree `/private/tmp/h118r` (short path was needed: the source-revision capture refuses paths over its limit) and measurement runtimes are removable; harness output in `wave-1127/🗑️generated/H118/` (measure-before/after.json) left for the coordinator.
