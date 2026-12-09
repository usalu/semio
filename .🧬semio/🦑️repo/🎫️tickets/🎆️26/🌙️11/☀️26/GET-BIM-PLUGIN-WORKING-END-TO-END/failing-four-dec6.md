# The four failing cycle 72 tests (2026-12-06)

Status: IN PROGRESS. The first compile-and-run of the v1 test binary is under way (log `🗑️generated/four-v1-run6.log`). No test has been executed yet.

## 1. Tooling fault found and fixed (blocked every `repo cargo` run on this tree)

Symptom (runs 1 to 3, logs `🗑️generated/four-v1-run1.log` to `run3.log`): `Internal error: Native Cargo owner preparation failed` then `error: Closed captured runtime entry command required` in `readCapturedRuntimeEntryCommandV1` (`🧰️framework/🔨️modules/🏃️process/🎛️owned-execution/📥️capture/🚪️entry/🟦️.ts`).

Root cause: a foreign, uncommitted edit of 05:42 to `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🍞️bun/🟦️.ts` (streaming snapshot reader, `streamCapturedSnapshotV1`, `capturedFileReaderV1`) grew the generated stdin loader to 35249 bytes. The closure schema allows 65536 loader bytes, but the entry schema of the process capture module capped both `Policy.maximumLoaderBytes` and the loader argument (`maxLength`) at 32768, so the captured command failed schema validation.

Fix (schema only, consistent with the closure policy): `🧰️framework/🔨️modules/🏃️process/🎛️owned-execution/📥️capture/🚪️entry/🧬️schema/🔣️.json`: `maximumLoaderBytes` 32768 to 65536 and the `arguments` item `maxLength` 32768 to 65536. After this, run 6 passed the preparation (`synchronize` complete) and started compiling.

Observed but not touched (foreign, same file): in `redirectCapturedBuiltinReadsV1` the new line `const names=[...targets.keys()].map(name=>name.replace(/[.*+?^${}()|[\]\\]/g,"\\ const names=...` shows a corrupted `$&` replacement. It still parses (a string OR a string) but does not escape the names. The owner should repair it.

## 2. Test results

Pending (see status above).

Run 6 (v1 crate, filters `history_edits_end_to_end two_plan_windows`, `--test-threads=1 --nocapture`) was still compiling at 07:34 (156 local units compiled, framework replication layer; the BIM crates with 4 to 5 GB peaks are still ahead, an estimated several hours). The process was started detached with `nohup`, so it keeps running after this agent ends. Read the result with `tail 🗑️generated/four-v1-run6.log` (a final line `exit N` marks the end). Not yet run: the gestures crate (`-p semio-s-artifact-bim-model-gestures-tests`, filter `a_wall_is_typed_through_the_entry_field`).

## 3. State of the previously claimed fixes in the tree

The history-wire fix (editor and viewer producers call `persisted_document_store_owners`, `✏️artifact-editor-trait/🦀️.rs:683`, `👁️artifact-viewer-trait/🦀️.rs:482`) is present. The gestures stall (`setView`/`engagementInput`) remains located but not fixed (`lifecycle-stall-fix.md` section 2); no new evidence was gathered because no test binary has run yet.

## 4. Gestures stall: probe landed, waiting for the combined compile

Static reading of `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📬️paged-one-item/🧬️mutation-apply/🦀️.rs` (`advance_impl`): the idle answer `Progress(default)` comes from either the early grant/demand checks (lines 366 and 369, ruled out earlier: grant copy 1 MiB, depth 4096 versus demand 194 bytes, depth 2) or a `once(...)` whose `NativeDecodeControl::with_effect_reported` returned `None` (`🧰️framework/🔨️modules/🌱️value/🛬️decode/🏭️construction/📦️effect/🦀️.rs:29`: `OriginalEffectRun::begin` did not admit the quote against the control's work budget). The latter is the leading hypothesis (a stage quote above the remaining turn work), not yet proven.

Temporary probes (to remove once the stage is known; tagged `[PROBE4`):
- in `once`: prints `quote` and `grant` for the first 6 `None` answers;
- in `advance`: prints `entered` stage, current stage, `handoff` and `recovering` for the first 8 idle turns.

Next steps, once `🗑️generated/combined-1.log` ends in `exit 0`: run `-p semio-s-artifact-bim-model-gestures-tests --lib -- --nocapture a_wall_is_typed_through_the_entry_field`, read the `[PROBE4` lines, fix the quote at its owner (not the ceiling), remove the probes, rerun both crates. The failing test is the existing gestures test (it is the regression test; no new test is needed before the stage is known).

## 5. Status after the launcher repair (08:45)

- v1 run 6 failed at 07:3x in `semio-os-vcs` (foreign half-landed `history-page-stack` crate: lib.rs imported it before the manifest dependency existed). The dependency is present in the tree now. The v1 run has to be redone.
- Gestures run 3 (`🗑️generated/gest-run3.log`, the first run of the repaired launcher that got past admission) stopped before rustc: `Rust crate semio-s-artifact-bim-model-gestures-tests exceeds its source boundary before the compiler: 24 of 32 files, 387238 of 262144 bytes` (cargo source policy `maxSourceBytes` 262144, `⚡️caching/🔣️policy.json:658`).
- Cause: the latency test module added at 06:11 by the perf work (`✏️editor/🧵️gestures/🧪️tests/⏱️latency/`: `🦀️.rs` 23 KB, `🏗️models` 12 KB, `📝️report` 3 KB, `🎞️scripts` 3 KB, `📈️stats` 1 KB, `🧫️fixtures/🔣️.json` 25 KB = 68 KB) is mounted into the same crate (`🪞️mirror/🦀️.rs:113`). Together with 22 other test files (239 KB) and the 15 KB manifest, the crate no longer fits. This also explains why cycle 72 passed (before the latency module).
- Clean fix (not done: it belongs to the perf-gestures owner, who is editing these files): move the latency module into its own test crate (`semio-s-artifact-bim-model-gestures-latency-tests`, its own manifest, registered next to the gestures-tests entries at `📦️packages/🦀️rust/Cargo.toml:270` and `:548`), and drop `latency_tests` from the mirror. Do not raise the policy.
- The stall probes (`[PROBE4`, section 4) are still in the tree and have not been read: no gestures binary has run.

## 6. Latency split and compile attempts (09:00 to 10:40)

Done (sources, locks, owners; not yet compiled as a crate):
- New test crate `semio-s-artifact-bim-model-gestures-latency-tests` at `✏️editor/🧵️gestures/🧪️tests/⏱️latency/📦️packages/🦀️rust` (`Cargo.toml` copied from the unit crate with the new name, same relative depth so every path dependency is unchanged; `🦀️.rs` wiring; `🪞️mirror/🦀️.rs` mounting `../../../🦀️.rs` as `latency_tests`).
- Dropped `latency_tests` from `🔬️unit/📦️packages/🦀️rust/🪞️mirror/🦀️.rs`. The policy is untouched.
- Registered in `📦️packages/🦀️rust/Cargo.toml` (both sections, lines 270 and 548 neighbours), `📜️script.ts` package list, `Cargo.lock` (model) and `🌎️hub/Cargo.lock` (package block plus the dependent list, sorted before `gestures-tests`), and `📋️build-owners.json`.
- Run `gest-run4.log` passed admission (no source-boundary refusal), then failed in `semio-plugin-instance-typed-ops`: a leftover diagnostic (`[DIAG-UNIT]`, `semio_framework_trace::observe_heap_allocations_on_this_thread`) in `🧰️framework/.../🧾️typed-operations/📥️staging/📬️publication/🏃️mounted-run-and-pump/🦀️.rs` used a dev-only dependency in library code. I restored the original statement (`let (receipt, unit) = cx.with_retained_loan(...)?;`) and removed the print.

Not done: no test binary has run. Runs `gest-run5.log` (636 units compiled, 1 h) and `gest-run6.log` (90 units) ended with exit 137 (SIGKILL under memory pressure) during the compile. The `[PROBE4` lines are therefore still unread, the quote fix is not made, the probes are still in `mutation-apply/🦀️.rs` and `tool-latency-results.md` has no data (no latency run executed, so no p50/p95 numbers exist; none were invented).

Next: rerun `gest-run` when memory allows (the cache keeps the finished units), read `[PROBE4`, fix, remove probes, rerun gestures, v1 and `-p semio-s-artifact-bim-model-gestures-latency-tests`.

## 7. Routing through `repo test-file` (11:00 to 12:30)

- `repo test-file --dry-run --json <🧷️app/🦀️.rs>` accepts Rust: runner `cargo-test`, selection `-p semio-s-artifact-bim-model-gestures-tests --lib`, `runsOnHost: true`, running budget 29700 s.
- `--remote-only` (`🗑️generated/gest-tf1.log`, 623 s): it dispatched to fleet machine g1-m08, which compiled for about 80 s and then refused: `remote execution required; no local run: no-idle-machine: No other machine has headroom` (this machine reported not Ready). So the fleet had no free machine for this build.
- Without `--remote-only` (`gest-tf2.log`, `gest-tf3.log`): the file is tried on a worker first and then runs here. Both runs ended `cargo-test failed (137)` (SIGKILL by the memory guard) after 223 s to 1086 s. In addition, the cargo lane `pcec8c6` reported 78 % full and removed 410 build units (3.9 GiB) it considered superseded, so compiled units are evicted between attempts and a long compile does not accumulate.
- Detached runs started with `nohup` die with 137 when the starting call blocks; runs started with `run_in_background: true` also died with 137 under the warden (`cancelled cargo ... suspended beyond the brief limit while compressed or swapped memory is high`).
- Net result: `gest-run7` to `gest-run10`, `gest-tf1` to `gest-tf3`: no gestures test binary has been produced and run. The `[PROBE4` lines are still unread; the quote fix, the probe removal, the latency numbers (`tool-latency-results.md` is not written; nothing was invented) and the v1 rerun remain open.
- The tree edits stay in place: latency crate split, `[DIAG-UNIT]` leftover removed from `mounted-run-and-pump`, entry-schema loader limit.

## 8. Run `gest-run11` (12:3x, after the admission floor change)

Killed with exit 137 before any unit compiled (about 5 minutes after start, 0 `Compiling` lines). Warden record from `repo capacity status` at 12:38:

`[warden] cancelled bun-eval pid 82943 (bun ...⚡️cache/implementation/68631c98c012525a/d8ece7c01d758a1629fb8, 680 MB): the swap in use reached its danger ceiling while the OS is under pressure or the swap-out rate is sustained (stale swap alone stops at guard): managed work is terminated, never only suspended; it held 680 MB, within its grant of 1742 MB, and was taken only because the host was in danger; host 2892 MB available (guard 1638 MB, danger 819 MB), swap 0 MB/s, pressure warn, headroom 3875 MB`

Largest consumers outside the warden's ownership at that time: Claude (34 processes, 2454 MB), the fleet entry `boot.sh` (875 MB), two `remote-execution` bun services (278 and 146 MB). Swap in use 6632 MB. So the cancel is driven by swap at its danger ceiling, not by the grant: the run was within its 1742 MB grant. Requeued once (`gest-run12`).

`gest-run12` (the single requeue) also ended `exit 137` with 0 units compiled, about 3 minutes after start. Warden state afterwards:

    Memory guard: tight (enforce), no trigger; available 6894 of 16384 MB, swap in use 6448 MB, compressed 4152 MB, pressure normal; suspended 7, resumed 7, cancelled 16
    Memory guard: last action: [warden] cancelled bun-eval pid 96426 (bun .l/3f08/s/repo-8/.🧬semio/🦑️repo/⚡️cache/implementation/f4f42a1b35aea802/d8ece7c01d758a1629fb, 555 MB): the swap in use reached its danger ceiling while the OS is under pressure or the swap-out rate is sustained (stale swap alone stops at guard): managed work is terminated, never only suspended; it held 555 MB, within its grant of 1425 MB, and was taken only because the host was in danger; host 2873 MB available (guard 1638 MB, danger 819 MB), swap 0 MB/s, pressure warn, headroom 3856 MB (guard 3440 MB, danger 2048 MB)

No further requeue was done (the instruction allowed one). Open: gestures probe read, quote fix, probe removal, latency crate build, v1 rerun, `tool-latency-results.md`.

## 9. Retry loop result and pause (Dec 7, 03:30)

- Loop `gest-run13` to `gest-run17` (5 attempts, 3 minutes apart, `--parallelism=1`, `run_in_background`): all ended `exit 137` / `killed by SIGKILL`. Most progress: run14 413 units compiled, run13 340, run16 89, run15 and run17 0 (waiting for capacity, then killed). No test binary was produced. Paused at the coordinator's request; the loop and the remaining gestures cargo processes (pids 58487, 58516) were stopped.
- Lock check (light work): the new package block `semio-s-artifact-bim-model-gestures-latency-tests` in `✏️s/.../🏢️model/Cargo.lock` has a dependency list identical to the one of `gestures-tests` (the manifest was copied with only the name changed), it sorts before `gestures-tests` in both the package list and the dependent list (line 8273), and the same holds for `🌎️hub/Cargo.lock` (23550, 24907). Not verified by cargo: `--locked` has not run on it.
- Quote fix preparation (reading only, `mutation-apply/🦀️.rs`): every idle `Progress(default)` after the early grant checks comes from a `once(...)` returning `None`, that is `NativeDecodeControl::with_effect_reported` refusing the stage quote against the turn work. The stage quotes are: Birth `retained_mutation_birth_work` (via `receive_effect`), Decide `decision_work_demand(..., EDIT_TURN_WORK)`, Source `admission.projection_stage_quote(&projection, stage).1` (line 397) and the `quote` at lines 403 to 405, Plan 1, Preflight `EDIT_TURN_WORK`, Commit `commit_retained_diff` quote (line 475), Join and Publish 1. The `[PROBE4 once-none]` line prints `quote` and the grant, and `[PROBE4 idle]` prints the stage, so the confirmation run names the stage whose quote exceeds the work the control offers. The fix belongs in that stage's quote owner (for a whole-root retained set-field the leaf quote in the diff/projection owner), never in `EDIT_TURN_WORK` or `TYPED_OPERATION_STALL_FAULT_CEILING`.
