# FEM End-to-End Status and Development Speed (2026-12-05 19:47)

## Progress

| Area | State |
|---|---|
| TypeScript and JavaScript suites | Green. FEM vitest: 62 passed, 2 skipped. SQLite snapshots: 45 tests, 791 assertions. 2D/3D bundle and declaration builds, window contracts and strict `tsc` pass for FEM files. Fixed the `supportedIndices` result-projection schema and the bun:sqlite bindings. [Report](typescript-fem-suites-2026-12-04.md) |
| Native core suites | Green. SQLite 7, 2D artifact 8, 2D engine 25, 2D session 34, 3D artifact 10, 3D engine 25, 3D session 33. The bridge builds. [Report](native-fem-suites-2026-12-04.md) |
| Native editor integration tests | 2D: 218 pass, 5 fail, 3 slow, up from 198/7/21. 3D: about 210 pass. The remaining 2D work is gumball preview retirement, mounted camera presence, `declared_verbs` verb findings, and a mesh-size fixture. [Stall report](edit-command-stall-2026-12-05.md) |
| Standalone viewers in the browser | Green on the new component. 2D 9/9, 3D 10/10. |
| Editors in the browser | Shell checks pass: 2D 13/13, 3D 15/15. The full matrices on wasm `ef4b084a` stall: 2D 127 pass with 17 stalled, 3D 136 pass with 22 stalled. The first edit or pointer command spins `more-work` and blocks every later command. A triage confirmed that none of the selection, gumball or checkpoint failures was a stale check. [Triage](selection-gumball-triage-2026-12-05.md) |

## Fixed during this pass

- **Command-stall roots in the framework.**
  - Arc-custody cold release dropped the payload instead of handing it back, so the payload never reached its granted handback.
  - The time-travel `settle` refused while issuer tickets were closing, which faulted the command.
  - Construction-failure transfer needed 4 items inside a 1-item lifecycle grant.
  - The retained-clone admission refused recorded projection answers.
  - A document replacement waited forever on an unacknowledged finished edit.
  - Reading a closed store slot panicked.
  - A peer left a fault-label array one entry short.
- **FEM.**
  - `patchSection` now runs the same plausibility guard as its diff, through the shared helper `diff_guard_fault`.
  - The gumball preview retirement spin now returns a typed refusal. Its full fix is still in progress.
  - Fixed stale test hosts: `LoadOperationDocument`, typed command dispatch, demo IDs, and a fixture UI arena held for the app's lifetime instead of per render. That last change took a law from more than 500 s to 23 s.
- **Builds blocked by peers.**
  - Completed the half-extracted `semio-plugin-reactor-extension-ingress` crate.
  - Added missing workspace entries in en1991.
  - Restored the `pack-json-core` dependency edge and the `RetainedCloneSourceAdmissionBirth` re-exports.
  - Removed a duplicate `hub/Cargo.lock` package.
  - Canonicalized the root path in the materialize script.
- **Environment.**
  - Removed corrupt `.rmeta` files after a killed build.
  - Restarted stale vite servers that were serving 404 module graphs.
  - Freed disk space on C: from 16 GB to 128 GB by deleting finished lanes and the stale `bulkchk` lane.
- **Harness.** The browser matrix now reports command stalls separately as `STALL`.

## In flight

1. **Wasm rebuild with the round-2 stall fixes.** Attempt 2 is compiling (670 units). It publishes automatically and then reruns the 2D and 3D matrices. Build and publish take about 1 to 1.5 h, and the matrices about 2 h.
2. **Sonnet agent: preview retirement across turns.** It parks unfinished preview owners and retires them in maintenance. This is the strongest candidate for the pointer-command stall. It is also fixing the mounted camera presence law.
3. **Sonnet agent: `declared_verbs` findings.** These are real verb defects, such as transforms settling with no effect and different arguments producing the same outcome.

## Expected finish

The round-3 fixes need one more wasm build and matrix after the agents land. If no new peer breakage appears, 2D and 3D should be green in the browser in about 5 to 7 h, then the ticket closes. The main risk is new defects that the stall currently hides: about 50 checks cannot run until it is fixed.

## Resource use

- CPU is at 100% on 16 threads, with 13 rustc processes. The machine has 34 of 64 GB of RAM free and 128 GB free on C:.
- Two Sonnet agents and the wasm pipeline are active. Haiku agents ran the audits and disk cleanup.
- More Rust agents would compete with the wasm build for the same CPU, so parallelism is limited by the CPU, not by the number of agents.
- The repository build tool has never left source capture. All builds therefore use native cargo, which the fleet fallback rule allows.

## Problems encountered

- Concurrent peer edits broke the shared build on about 12 of 30 attempts. Examples include half-finished crate extractions, missing workspace entries, a lock-file duplicate, and an array length mismatch.
- Two session restarts killed builds in progress, and one left corrupt metadata.
- `Cargo.lock` writes failed with os error 1224 while the replica daemon mapped the file.
- Disk filled to 2.5 GB during linking.
- Each wasm build takes 20 to 45 min, even when only FEM source changed.
- Debug native laws take minutes each when a fixture rebuilds per-render state.

## Clean, long-term speed improvements

1. **Commit-atomic source snapshots for builds.** Build from a sealed tree whose generation is published only after the whole tree compiles: a CI gate for each replica change set. A peer's half-finished refactor should never be visible to another agent's compiler. This one change removes most of the failed attempts above.
2. **A per-crate build health ledger.** Every agent's cargo result is written to a shared ledger keyed by crate and source digest. When a crate is red, the editing agent learns immediately, and other agents skip a rebuild that will fail and see the owner and the error. This replaces each agent independently rediscovering the same breakage.
3. **A shared, content-addressed Rust artifact cache that works natively.** Shared rmeta and rlib outputs keyed by input digest, using a sccache-like interface behind the repo tool. Currently every agent rebuilds the same 600 to 1,000 framework crates in its own lane, which costs hours of CPU and hundreds of GB.
4. **A fast wasm iteration path.** Link FEM as a thin component over a prebuilt framework core, through dynamic linking or a split component. Use incremental thin-LTO only in the prototype profile, so a FEM-only change relinks in minutes instead of about 40 min.
5. **Fix the repo build tool's source capture.** The tool stalls in source capture, which forces native fallbacks and per-ticket scripts. Capture incrementally, from file-system journal deltas such as USN on Windows or FSEvents and inotify on other platforms, instead of rescanning roughly 47,000 files.
6. **Lock-file ownership.** Generate one lockfile per workspace as an output of the manifest graph, with an atomic temp-plus-rename write and retries. Agents then never hand-merge it, and replica copies never hold a half-written file.
7. **Deterministic, fast test fixtures by default.**
   - The framework test kit should provide long-lived arenas.
   - Runners should apply a per-test timeout with progress detection. A stall should be reported as "no progress for N turns" with the owner's name, never a silent spin. The FEM matrix now does this.
   - Debug laws should run under opt-level 1 for dependencies.
8. **A single-file reproducible verify loop for each plugin.** One repo command builds, publishes, serves and runs the browser matrix plus the native suites for a plugin, with resumable stages and a machine-readable verdict. This replaces the ticket-local shell scripts each session rebuilds.
9. **Stall diagnostics as first-class runtime events.** The guest should emit the blocked owner and the reason when a command makes no progress for K turns. This shortens a stall investigation from hours of probes to reading one event.
10. **Write ownership for in-progress refactors.** An agent extracting a crate or changing a framework contract takes a short-lived advisory lease on that crate. Other agents see it and build against the last green generation instead of the live half-state.
