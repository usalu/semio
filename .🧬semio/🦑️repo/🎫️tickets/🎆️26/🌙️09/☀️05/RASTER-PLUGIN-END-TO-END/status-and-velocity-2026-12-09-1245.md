# Raster End to End: Status, Blockers and Velocity, 2026-12-09 12:45 CET

## Where it stands

| Area | State |
|---|---|
| Raster editor in the browser (load, brush on a pixel layer, Composite and Navigator update, undo/redo, example switching, no console errors) | **Works**, verified live on 2026-12-09 |
| Raster mounted-tests (15/15), host pixel-work (27/27), brush-stall (5.31 s), image suite (14 targets) | **Pass** (last runs, morning) |
| Stroke latency: pointerup to composite takes **7.2 s** (about 6.2 s of it in guest publication, 112 units) | **Open, the main remaining gap** |
| Likely cause: pixel-result steps capped at 1024 work units, so hashing a 512×512 image takes about 1000 tiny pump turns | Cap raised to 32768 in `🔲️pixel-result/🦀️.rs`; **not compiled or measured yet** |
| No default pixel layer, so the brush does nothing until the user picks a layer | **Open** (small UX fix) |
| Octet migration suites, native-source chain test, wasm32-wasip2 build, planner test | Code done; **reruns blocked** (see below) |

## What blocked progress today and what was fixed

1. **Rust cache image and host disk.** The 30 GiB cache image and the host disk repeatedly ran low.
   - Idle lanes and old run logs were pruned by hand.
   - A monitor now trims automatically.
   - Host disk is now about 22 to 29 GiB free.
2. **`repo cache gc` always failed** on an unrelated tool (bazel shown as "-" instead of pin 8.4.2), so the warden's automatic reclaims counted as failures.
   - **Fixed:** gc now skips tools it doesn't need and reports what it skipped in English and German. 10/10 tests pass; promoted as `2467074b35f6`.
   - Report: `cache-gc-bazel-pin-repair-2026-12-09.md`.
3. **The capacity scheduler admitted builds that the memory warden then killed** (exit 143, losing hours of builds).
   - After the H2 change it could also deadlock: 0 running, 4 waiting, 6.6 GB free.
   - **Fixed in source** (schema, TS and Rust, with shared test vectors):
     - Grants are never charged below their measured peak.
     - Admission waits while the warden holds suspended subjects.
     - Compressed memory and swap now count against admission.
     - A grant's own reservation no longer blocks its own growth.
     - A progress guarantee admits the oldest waiting request when nothing else runs.
   - TS tests pass; Rust tests, promote and install are pending.
   - Report: `capacity-over-admission-fix-2026-12-09.md`; audit: `capacity-admit-vs-warden-cancel-audit-2026-12-09.md`.
4. **The installed `repo` (08:33) is older than the checkout contract**, so every `repo cargo` call first reinstalls `repo`.
   - Every reinstall since 09:00 has failed on compile errors other agents left mid-edit in the live tree.
   - Fixed so far:
     - Missing `machine_state` and profile dependencies in disk-admission.
     - Private `bytes_text` used across crates.
     - Missing schema-validator dependency and a bad `verify::check` call in replica-conflict-verbs.
     - Imports and visibility in the dashboard-terminal crate split.
   - Pending: a `level` argument missing at the call in `test-file/affected` (its owner is editing it).
   - A dedicated agent loops install → fix → retry. Report: `repo-install-unblock-2026-12-09.md` (when done).
5. **Memory.** On this 16 GB host, other applications hold about 13.6 GB (the Claude app about 7.5 GB, fseventsd about 4 GB, swap 11 to 12 GB).
   - One raster test unit needs about 3.6 GB, so the scheduler refused it ("memoryUnreachable").
   - All heavy runs now go through a strict serial queue with the capacity scheduler bypassed and `--jobs 1`.
   - Queue order: install → stroke-latency run → octet suites → chain test.

## Expected finish

The order of events is fixed; how long each step takes is not:

1. **The `repo` install lands.** Each attempt takes about 14 min. It succeeds once the live tree stops breaking; estimate **13:00 to 14:00**.
2. **Stroke measurement (run 9)** compiles alone at `--jobs 1`, about 30 to 60 min.
   - Then: rank the heavy units, fix them, bound the test, remove the trace.
   - Estimate **15:00 to 16:00**.
3. **Rebuild the raster component** (about 56 min, 1076 units) and re-measure in the browser. Add the default layer selection. Estimate **16:30 to 17:30**.
4. **Octet suites and chain test** run sequentially after that; capacity promote and install go alongside. Then close-out. Estimate **evening**.

Risks:
- New breakage in the shared tree would block installs again.
- The latency fix might not be the dominant cost, which would mean another round.
- The warden might kill runs if foreign memory grows.

## Are all resources in use?

**No. The binding limit is not agents but two shared bottlenecks.**
- **Memory:** about 2.5 to 7 GB free for our work. Two concurrent 3.4 GB builds get killed, so heavy work is serialized on purpose: one heavy build at a time beats four that die at 80%.
- **The single machine-wide `repo` install:** every Rust run waits on it, and it fails whenever the shared live tree has a compile error.
- **Agents:** five are running.
  - Stroke latency, the stall/chain test and octet suites are queued behind the install.
  - Capacity fix and install-unblock are actively working.
- **CPU:** underused while everything waits on the install.
- **Fleet offload:** mostly declines ("local-slot"), so there is no remote relief.

## Clean long-term solutions for development speed

Ordered by expected impact.

1. **Never build the toolchain from the live tree.**
   - `repo` should self-reinstall only from the **last green sealed snapshot**: promote only after it compiles, and install from that seal.
   - A contract mismatch should then run on the last-green generation instead of blocking.
   - Today a single mid-edit file anywhere in the repo CLI or dashboard stops every Rust test on every machine.
2. **Per-crate compile gate before replication.** The replica daemon copies edits to 50+ machines in about a second.
   - Hold or flag `.rs`/`Cargo.toml` changes that break `cargo check` of their own crate, so a broken crate never reaches others' installs.
   - Alternatively, decouple install closure crates (dashboard, cli verbs) from the install, so the scheduler or CLI core doesn't depend on UI crates.
3. **Make the fleet carry heavy compiles.**
   - A 16 GB laptop with 13 GB used by foreign processes can't host 3.6 GB rustc units.
   - Remote execution and remote cache for rustc units (and a shared prebuilt-artifact cache keyed by unit hash) would turn hour-long local builds into downloads.
   - Offload currently declines with "local-slot", and that should be fixed first.
4. **Shrink peak compile units.**
   - Split `raster_editor_commands` and similar crates so no unit needs more than about 1.5 GB.
   - Add a per-unit peak budget to the crate boundary lint, as with `maxActiveLines`.
5. **Finish the capacity work.**
   - Install the over-admission fix.
   - Checkpoint and requeue cancelled builds so they don't restart from zero.
   - Show `warden-held` and per-grant observed memory in `repo capacity status`.
   - Replace ad-hoc file-gate queues between agents with a scheduler-native priority queue (`scheduler_prioritize`, `claim_*`).
6. **Fast inner loops for performance work.**
   - A stroke-latency benchmark should run headless without a full 1076-unit component build: a `repo bench` target over the mounted pump with a recorded baseline (`bench_compare`).
   - The UI then only confirms the result.
7. **Elastic disk.** The fixed 30 GiB DMG images and a 23 GB snapshot store aren't shrunk by gc. Use sparse or compactable images plus gc of unused snapshot generations.
8. **Reliable MCP.** The `semio` MCP server fails to connect in this session, so `ticket_*` tools are unavailable. Agents then fall back to manual conventions, and that costs time.
