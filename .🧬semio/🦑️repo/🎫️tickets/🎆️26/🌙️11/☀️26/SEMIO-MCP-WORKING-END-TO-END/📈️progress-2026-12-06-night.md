# 📈️ Progress Report (2026-12-06 02:45)

Follows [📈️progress-2026-12-05-afternoon.md](📈️progress-2026-12-05-afternoon.md).

## Progress

| Step | State |
| --- | --- |
| MCP server: start, `initialize`, `tools/list` | ✅ |
| Note: create, open, validate, snapshot, search, history | ✅ |
| Note: `action_prepare`, invoke, undo/redo, transactions, cancel | ⛔️ The document load now starts and decodes 117 of 118 items. It stalls on the last item, and after 30 s with no progress the load faults. Test running (see "Open Items") |
| Stdio text plugin: create, open | ✅ |
| Stdio text plugin: export | ⏳ Same document load as the note. Needs a stdio-text rebuild after the note fix |
| GIS map: create, inference | ⛔️ Root cause of the rejected guest receipt is fixed. MCP rebuild 10 and the GIS test run automatically after it |
| Full [🧪️flow-e2e.jsonl](🧪️flow-e2e.jsonl) | ⏳ After the three items above |

## Fixed Since the Afternoon Report

| Problem | Fix | Write-up |
| --- | --- | --- |
| The guest's document load never started: the cleanup job advanced one phase per host request, and admission alone needs about 6 phases, so the 30 s ceiling expired first. The earlier step-budget hypothesis was wrong | The cleanup pump repeats within a time slice that scales with the turn, also on command turns. **Verified in the real guest**: the load now runs and the ladder makes progress | [🔎️note-guest-first-poll.md](🔎️note-guest-first-poll.md) |
| The GIS guest's input refusal was rejected by the server as "invalid scalar header" | The receipt's prefix check still forbade a refusal code on kind 7 (`InputFailure`); the full reader already allowed it. The rule is aligned, and the shared corpus test now asserts that both checks agree on every row (test running) | [🔎️gis-guest-input-refusal.md](🔎️gis-guest-input-refusal.md) |
| Note rebuilds 7 and 8 failed: "test aggregate stale" | A peer inserted `test-build-test-rust` out of order in the caching `📋️project.json`; the check also compares order. Fixed the order | [🔎️aggregate-stale-snapshot.md](🔎️aggregate-stale-snapshot.md) |
| MCP rebuilds 7 and 8 failed on peers' half-finished edits | 7: settled on its own. 8: `serde_json` used at runtime in the guest codec (replaced with the framework's JSON reader, per the no-external-runtime-library rule); a destructure of a newly non-exhaustive enum variant (added `..`) | [🔎️mcp-rebuild-peer-breaks.md](🔎️mcp-rebuild-peer-breaks.md) |
| Note rebuild 9: a crate build script (`serde_core`) was killed with SIGTERM | Retried successfully (rebuild 10). The sender could not be identified: the process-group kill writes no record | [🔎️serde-core-sigterm.md](🔎️serde-core-sigterm.md) |

## Open Items

- **Note decoder stall on the last item (update 02:50):** the decoder test passed, which refutes the capacity-spend hypothesis below. The agent is now adding the decoder's demands, its yield reason and its close-path state to the stall fault, and trying a native reproduction on the real 237-byte SPR, so that the next note rebuild answers the question in one test.
- **Earlier state of the note decoder stall:**
  - **Hypothesis:** the agent's hypothesis, reasoned from the code but not observed, is that the recipient close path needs capacity the ladder pass has already spent, while the ladder's quote never widens the loan.
  - **Test:** `retained_history_decode_settles_under_ladder_passes_that_spend_one_loan_down` is compiling now; three earlier attempts never got memory or used a wrong filter.
  - **Next:** a fix, then note and stdio-text rebuilds (about 1.5–3 h each).
- **GIS:** MCP rebuild 10 (graph read waiting on the warden). If the receipt now gets through, the GIS test shows the guest's actual refusal kind, which probably needs one more guest fix and a GIS rebuild.
- **Deferred, unchanged:**
  - the `repo-cli` crate split;
  - test-unit size limits taken from the library row;
  - snapshot-checks that report churn (exit 75) instead of failure (exit 1);
  - the SIGTERM sender record.

## Expected Finish

1. **Decoder test and fix:** 1–2 h, gated on memory.
2. **Note and stdio-text rebuilds:** about 3 h. They share the graph slot, so they run one after the other.
3. **GIS:** MCP rebuild 10 plus test (about 2 h), then probably one GIS guest fix and a rebuild (about 2 h), partly in parallel with 2.
4. **Full e2e and wrap-up:** 1 h.

Realistic estimate: **2026-12-06 afternoon**. Each guest iteration costs a 1.5–3 h rebuild. Since the afternoon report, 4 of 7 rebuilds were lost to defects outside this task: peers' half-finished edits, a test target list out of order, and an unexplained SIGTERM.

## Resource Use

- **Memory is still the binding limit.**
  - Swap is 8.9 of 10.2 GB used; load is about 9.7 on 10 cores.
  - The warden is holding MCP rebuild 10's graph worker right now.
  - Small crate tests (the agent's, three times) could not get compile memory within 15 minutes.
  - More parallel builds would only queue or be held.
- **CPU:** saturated at the moment.
- **Agents.** I used fewer this period on purpose:
  - one Sonnet agent for the guest diagnosis, which found the main root cause;
  - one Haiku agent for the SIGTERM audit.
  - Every extra agent that compiles or tests competes for the same memory and slows the critical builds. Every agent that edits repo tooling restarts graph reads.
  - I did the small, precise fixes myself: test aggregate order, codec JSON, non-exhaustive destructure, receipt prefix.
- **Fleet:** it serves ordinary units (for example 7 fetched and 4 offloaded in the current test), but not component finals.

## Long-Term Proposals

The earlier proposals still stand (frozen implementation per service generation, churn as exit 75, cheap gates, a native guest harness, fuel-based budgets, shared component units, fleet finals, test units sized from their library, agent discipline). New this period:

1. **One validator per wire format.** The receipt had two independently written checks (the prefix check and the full reader) that drifted apart when a field was added. Generate both from the schema, or derive the prefix check from the full reader, and keep the shared corpus test that asserts they agree.
2. **Derived declarations are generated, not hand-edited.** The test target list is derived, but a peer edited it by hand and broke every build for hours. Either drop the stored copy and derive it at graph-read time, or reject a hand edit at save time with the exact fix.
3. **Fault text that names the decision.** The stall fault said "decoder never answered" while the decoder was never even called. Every no-progress fault should name the last phase each owner reached and why it yielded (pump phase, admission phase, loan axis). Then one test run gives the root cause, instead of one 3 h rebuild per hypothesis.
4. **Compile memory for small tests.** A 1-crate test should not wait over 15 minutes behind component builds. Reserve a small test lane (for example 1.5 GB), or let the fleet run `cargo test` for single crates.
5. **Cross-crate API changes land with their callers.** Making an enum variant `#[non_exhaustive]`, or using a dependency that a crate declares only for tests, breaks every downstream build. The import gate should be extended to a per-crate `cargo check` of the reverse dependencies of any changed public item before the edit is considered landed.
6. **Kill records.** Every SIGTERM the tooling sends should leave a line naming the sender, the target and the reason. One lost rebuild this period could not be explained.
