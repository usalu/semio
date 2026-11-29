# 📊 XLSX Editor End-to-End — Status and Speed Retrospective (2026-11-29 12:20)

## Progress

| Step | Status | When |
|---|---|---|
| gate-rs-check | ✅ | 11-28 14:56 |
| gate-ts-check | ✅ | 11-28 21:51 |
| gate-ts-test | ✅ | 11-28 22:04 |
| contract (artifact acceptance) | ✅ | 11-29 06:01 |
| gate-rs-sqlite | ✅ (20/20) | 11-29 07:26 |
| gate-rs-test | ❌ 1 test left (transitional `media_in_…_small_budget…`); 237 others pass | 11-29 08:22 |
| journey-en/de, features-en/de | ✅ on 11-28 12:33–12:52; ❌ now: every run stops at `open:formulas` after the D1 and Details-tree wasm rebuilds | — |

Feature matrix: all 27 xlsx features (F1–F27) were browser-verified in both en and de ([claude-xlsx-feature-matrix-2026-11-27.md](claude-xlsx-feature-matrix-2026-11-27.md)). The work left is regressions introduced while fixing D1, plus one native test.

### In flight

- **Open-regression agent:** finds why the workbook opens with 0 windows in the rebuilt shell or wasm, fixes it, then reruns the 4 browser suites one at a time ([claude-open-regression.md](claude-open-regression.md) when done).
- **MediaIn agent:** fixes the interactive-job producer stall (`producer-unfunded`, about 70 s against a 15 s budget) at its root, then reruns gate-rs-test ([claude-xlsx-mediain-stall.md](claude-xlsx-mediain-stall.md) when done).

### Expected finish

- Both agents: roughly 2–4 h. A native gate run takes 15–20 min of pure build on this host; a sqlite gate under contention took 2.5 h.
- Browser runs: about 8 min each, run one at a time.
- If neither fix surfaces a new regression, I expect a green verdict this afternoon or evening (CET). After that come cleanup and ticket close.

## Problems faced and fixed

| # | Problem | Fix | Report |
|---|---|---|---|
| 1 | Land overlay wrote through `node_modules` symlinks into the shared store, so builds failed with "escapes workspace" | Repointed 134 links; land gate root fix | [claude-land-overlay-node-modules.md](claude-land-overlay-node-modules.md) |
| 2 | Warden SIGSTOPped build trees and its successor never resumed them (2.5 h hang) | Suspension journal plus adoption by the successor | [claude-warden-orphaned-suspensions.md](claude-warden-orphaned-suspensions.md), [claude-warden-containment-drift.md](claude-warden-containment-drift.md) |
| 3 | rustc parallel-frontend stall | Stall watchdog; TMPDIR set to the lane's `z/` directory | [claude-rustc-parallel-frontend-stall.md](claude-rustc-parallel-frontend-stall.md) |
| 4 | Disk full from rustc temporaries | Temporaries GC (2 h staleness); manual `repo cache gc` | [claude-unit-cache-temporaries-gc.md](claude-unit-cache-temporaries-gc.md) |
| 5 | TS2322 in the snapshot subset; TS profile test fixture had no `r:id` | Explicit `Node` type; fixture builder fixed | matrix |
| 6 | sqlite gate ran 0 tests | `--tests sqlite_snapshot_` in the gate script | [claude-xlsx-sqlite-laws.md](claude-xlsx-sqlite-laws.md) |
| 7 | Stack overflow when retiring deep XML | `#[retire_owned(recursive)]`, iterative beyond 64 levels | same |
| 8 | 3 `base_io_laws` failures (one caused by #7) | Depth-bounded cold quote; missing `scope.finish`; ENTITY fixture | same |
| 9 | D1: large sheet flickered and remounted in a loop | Tree kit `seated` holds rows for unrequested ancestors | [claude-d1-large-sheet-flicker.md](claude-d1-large-sheet-flicker.md) |
| 10 | Details tree collapsed after another agent's `tree_window_indexed_rows` change | Per-row hold-back plus bounded rebuild (≤3) | [claude-details-tree-regression.md](claude-details-tree-regression.md) |
| 11 | Contract test: 37 failures from 9 stale component descriptors (label string instead of en/de object) | JSON descriptors carry the object; decode error now names the path; contract green | [claude-registry-descriptor-label.md](claude-registry-descriptor-label.md) |
| 12 | E0433 in the xlsx main-window unit test | Import from `semio_plugin::app` | D1 report |

### Known leftovers outside the xlsx gate

These do not block the xlsx gate.

- **Binary `🛂️.descriptor.semio` regeneration:**
  - logic, effect, control and math verify clean.
  - aec-energy, procedural and text still report stale. The emit is not deterministic across builds (not yet diagnosed).
  - spatial-shape and aec-structure did not emit; the build broke on other agents' in-flight edits.
- **Shared XML derive change:** the docx, pptx and svg test crates do not compile at the moment (other agents' edits), so they are unverified against it.
- **Details crate:** 2 snapshot-schema spec failures (drawing, flow, animation), unrelated to xlsx.
- **Port 6072:** the dev server is wedged (`/@vite/client` is served as HTML). Runs use 6073.

## Anticipated risks

- Builds from the shared tree pick up other agents' half-finished edits. Every wasm rebuild has picked up foreign debug output or a regression (for example `[LGUEST4-BIRTH]`). The open failure may be one of these.
- The host is 10 cores and 16 GiB. Two heavy Rust jobs already saturate it, so a third agent's build mostly queues behind the others rather than adding throughput.
- Free disk swings between 16 and 49 GiB within hours. The rust and dependency dmg images cannot return blocks above 32 GiB (`repo cache gc` warns about this).

## Resource use

- **Agents:** 2–5 Sonnet agents ran in parallel at any time. Haiku was used for audits early on. I kept heavy native work at ≤2 concurrent jobs, per the 2026-11-25 kernel-panic memory, and queued the rest.
- **CPU and memory:** load average 7–14 on 10 cores; memory pressure 30–70% free; capacity grants show work queueing (`repo doctor`). Builds are capacity-bound, not idle.
- **Bottleneck:** wall-clock time per Rust compile and test cycle (12–20 min, up to 2.5 h under contention), not agent count. More agents would only lengthen the queue.
- **Fleet:** the shared fleet restored only 3 of 581 units (`[units] 3 restored fleet, 578 compiled`). Remote reuse barely helps yet.

## Clean long-term speedups

1. **Hermetic snapshot builds instead of building the live shared tree.** Build and test from a content-addressed snapshot of only the closure the target needs, pinned at start. Foreign in-flight edits can then no longer break or poison a gate (as with the wasm debug output and the docx/pptx compile breaks). Others' edits enter only when their own gates are green.
2. **Per-owner green watermark.** Each package records its last green input hash. Consumers build against dependencies at their watermark, not their working state, which removes "someone else is mid-edit" failures from every agent's critical path.
3. **Fleet cache hit rate.** 3 of 581 restored means unit keys differ between machines. Typical causes: absolute paths, the lane-specific TMPDIR, profile `--config` flags and the nightly toolchain hash in the key. Normalise them so the key is content-only and other machines' builds count. That alone would cut 12-minute compiles to seconds.
4. **Split mega test binaries and stop fail-fast in gates.** Gates should run `--no-fail-fast` (one failure hid 224 tests) and record per-test verdicts in a schema'd result file that agents read instead of grepping 20 MB logs.
5. **Structured gate events.** Emit one JSONL line per test or step result (`{step, test, verdict, durationMs}`). Watchers then subscribe to it instead of regex-matching logs; grepping matched `DOCUMENT_LOAD_FAILED_CODE` as a failure.
6. **Deterministic descriptor emission as a build output.** Generate `🛂️.descriptor.semio` and `🔣️.json` from source in a dedicated cheap target that does not compile the whole plugin crate (a ~2.5 h build per crate today). Make emission byte-reproducible and fail the build when it is stale, instead of using a test that writes files.
7. **Browser E2E as a first-class repo target.** Make the shell server and E2E suites a `repo run` target with a managed server lifecycle, health checks and auto-restart. That ends ad-hoc ports, wedged servers (6072) and per-agent serve scripts, and the results land in the same status store as native gates.
8. **Disk: cap dmg shards at ≤32 GiB.** `repo cache gc` already says macOS cannot unmap blocks in larger images. Split the rust and dependency images so GC actually returns space.
9. **Fast feedback lanes.** Keep `cargo check` plus targeted single-test runs (under 1 min) as the inner loop, and reserve full gates for the end. Expose `repo test-file <rs test path> <filter>` so agents can run one Rust law in seconds.
10. **Scheduler visibility for agents.** Expose `repo doctor` "who waits for whom" as a cheap MCP query, so coordinators see queueing and capacity holders without shelling out.
