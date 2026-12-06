# 📈️ Progress Report (2026-12-05 Afternoon)

Follows [📈️progress-2026-12-04-evening.md](📈️progress-2026-12-04-evening.md).

## Progress

| Step | State |
| --- | --- |
| MCP server: start, `initialize`, `tools/list` | ✅ Rebuilt several times today; build 7 (receipt diagnostics) is compiling |
| Note: create, open, validate, snapshot, search, history | ✅ |
| Note: `action_prepare`, invoke, undo/redo, transactions, cancel | ⛔️ The document load never advances (see "Main blocker"). Fix candidate is in note rebuild 6, which is waiting for memory |
| Stdio component | ✅ Built (attempt 15) |
| Stdio text plugin (`s.stdio.txt`) | ✅ Built. Create and open work. ⛔️ Export hits the same document-load stall as the note action |
| GIS component | ✅ Built (rebuild 7) |
| GIS map (`s.gis.gismap`) create, inference | ⛔️ The GIS component refuses its first input. Its refusal report is rejected by the server as malformed. Server rebuild 7 prints the rejected bytes; the GIS test reruns automatically after it |
| Full [🧪️flow-e2e.jsonl](🧪️flow-e2e.jsonl) | ⏳ After the three items above |

## Main Blocker: The Document Load Never Advances

- **Symptom:** in every component (note action, stdio export), the guest's document load stays `Pending 0/1` at step 0. Each request spends about 310 M fuel (about 4 s) and the 30 s limit ends the load.
- **Ruled out:** host↔guest protocol, decoder bug, memory starvation, stale guest, and ladder starvation. The fairness fix is built and tested, but the ladder's decision log stays empty (`trail=[]`), so the ladder never runs at all.
- **Current hypothesis:** the nested cleanup step gets a fixed 2 ms time budget meant for compiled guests. On the interpreter, start-up alone outlasts it, so the step yields before the ladder runs. Fix: the budget is the larger of 2 ms and 1/16 of the remaining turn time. New gate notes record why a step yielded. Unverified until note rebuild 6 finishes.
- **Consequence:** this sits in shared framework guest code. After it is confirmed, the stdio-text and GIS components need a rebuild too.

Write-up: [🔎️note-guest-first-poll.md](🔎️note-guest-first-poll.md).

## Fixed Since the Evening Report

Each row was hit while running the real flow; most killed a build that had run for one to three hours.

| Problem | Fix | Write-up |
| --- | --- | --- |
| Nested `nx:authorizers` refused an undeclared read of `🪶️lean.json` | Companion files derive from the authority roster's captured bytes; the roster edit triggers a re-walk | [🔎️authorizer-undeclared-read.md](🔎️authorizer-undeclared-read.md) |
| Computed `bun:jsc` imports could fail a build late | Literal imports; one declared exception row for the verification module | same |
| Broken peer imports surfaced only after a 1–2 h graph read | Early import-closure gate before the graph read, sharing one closure law with the late check | [🔎️import-closure-gate.md](🔎️import-closure-gate.md) |
| Graph-read worker gave up after 3 instant restarts on a peer's half-landed import | Missing-module causes are kept whole and both message formats are parsed, so the existing settle wait applies (test not run yet: no memory) | [🔎️slice-worker-missing-import.md](🔎️slice-worker-missing-import.md) |
| `repo cargo` refused any crate with build-script generated `include!` sources | The compiler attests generated sources; the same path is used by `repo test` | [🔎️cargo-generated-input-attest.md](🔎️cargo-generated-input-attest.md) |
| "Bounded live graph reader admission required" killed the MCP rebuild after 3.5 h | Process-wide read queue (16 in flight); a closed pool's refusal now carries its first failure | [🔎️bounded-live-graph-reader.md](🔎️bounded-live-graph-reader.md) |
| GIS dependencies failed with "escapes repository" and "Retained Cargo source checkout required" | The caller's own snapshot needs no retained-checkout proof; the scheduler crate uses the caller's source root | [🔎️gis-snapshot-root-escape.md](🔎️gis-snapshot-root-escape.md) |
| The GIS guest dropped the cause of its input refusal | The receipt carries the refusal kind; the reader names the rejected header bytes | [🔎️gis-guest-input-refusal.md](🔎️gis-guest-input-refusal.md) |
| The test script retried non-retryable faults for 40 min | It stops on `retryable: false` | same |
| MCP workspace test suite did not compile after peer API changes | Updated to the current store, `DslValue` and channel APIs; 6 of 6 pass | [🔎️unverified-tests-run.md](🔎️unverified-tests-run.md) |
| Peers' broken imports (`🔬️test-file`, `💾️owner-checkpoint`) and a duplicate workspace member | Fixed the imports directly; the duplicate was gone on recheck | this report |

Tests of the session's earlier fixes: all six TypeScript files pass. The Rust broker-refusal, scheduler queue (`lock_queue`), model-roster (12 of 12) and receipt TypeScript tests pass.

## Open Items, Not Blocking the Goal

- `semio-framework-repo-cli` must be split: its test build exceeds the restored 3 MiB / 192-file limit. The plan is in [🔎️repo-cli-crate-split.md](🔎️repo-cli-crate-split.md). It is deferred because new crates restart running builds' graph reads.
- A crate's test build should take its size limit from its library row. Today it falls back to 32 files / 256 KiB, which blocks the guest-fault test in `semio-os-mcp`. Deferred for the same reason.
- Unverified, waiting for memory:
  - the slice-worker missing-import test;
  - the `repo test` attestation end-to-end run and its typecheck;
  - the guest-fault decoding Rust test.
- One workspace test was changed to wait for the shell's genesis archive (`a_headless_commit_propagates_to_a_second_host_on_the_same_folder`). This needs review if the agent was meant to create the document first.

## Expected Finish

1. Note rebuild 6 and the traced note test: 2–3 h. Memory is the bottleneck.
2. If the budget fix holds: rebuild stdio-text and GIS (about 1.5 h each, partly in parallel), with the GIS refusal fixed in the same pass.
3. Full e2e flow and wrap-up: 1 h.

Realistic estimate: **2026-12-05 late evening**, if the budget hypothesis is right. If it is wrong, each further guest-side iteration costs another 1.5–3 h of rebuild time.

## Resource Use

- **Memory is the binding limit.** The host has 16 GB, with 2–7 GB free and 7–10 GB of swap. A component build needs 5–6 GB for its final step and 6 GB for its graph read. Only one graph read runs at a time. Three or four builds queue on that, so running more would only queue them.
- **CPU** is mostly idle (load 4–9 of 10 cores), because builds wait on memory.
- **Agents.** Opus coordinates and about 15 Sonnet agents worked today, two to four at a time.
  - I deliberately held back further agents that edit repo tooling while builds run: every such edit makes the next graph read start over. Several restarts today came from that, some from my own agents.
  - No Haiku agents: the open work was diagnosis and fixes, not read-only audits.
- **Fleet.** It takes ordinary units, but no worker slot fits a component final, so finals run locally.

## Long-Term Proposals

1. **Freeze the implementation, not just the source.** The graph service and its workers load repo tooling from the live tree, so any peer's half-finished edit kills everyone's multi-hour build; this happened three times today. Each service generation should load its code from a pinned snapshot, the way commands already freeze their source.
2. **Treat transient tree states as retryable everywhere.** A half-landed schema or import gave exit 1 instead of 75 several times, so the run never retried. Every failure caused by a file that changes within the settle window should be exit 75.
3. **Cheap gates before every expensive step.** Run the manifest gate, the import gate (now including the service code), a per-crate `cargo check` and a schema-and-data consistency check before the graph read. A defect then costs seconds, not hours.
4. **Fast guest iteration.**
   - **Problem:** a one-line guest change costs a 75–90 min component rebuild per plugin, and the stall needs three rebuilds (note, stdio, GIS).
   - **Fix:** a native (non-Wasm) host harness that runs the guest's document-load and turn loop with interpreter fuel accounting.
   - **Benefit:** fixes like the step budget can be tested in minutes.
5. **Interpreter-aware budgets.** Time budgets tuned for compiled guests (2 ms steps, 30 s ceilings) break on the interpreter. Budgets should be expressed in fuel, or scaled from measured fuel per second, by one shared law.
6. **One component build for all plugins.** Note, stdio, stdio-text and GIS each rebuild the same about 1,000 framework units. Shared, cached framework units across component builds (by digest, also on the fleet) would cut each rebuild to the plugin's own crates.
7. **Fleet workers that take component finals.** A 64 GB worker that accepts Wasm finals would remove the local 6 GB bottleneck. Builds would no longer queue on one 16 GB laptop that also hosts the IDE and agents.
8. **Test units sized from their library.** A crate's test target should inherit its library's size row, so tests aren't blocked by a tiny default.
9. **Agent discipline for shared tooling.**
   - Land tooling edits in one go, and only when no long build depends on the old code.
   - Mark half-finished edits, or develop them under a new path and switch atomically.
   - `repo capacity status` should show which agent owns each build, so a coordinator can prioritise the critical path.
