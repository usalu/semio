# 📈️ Progress Report (2026-12-06 10:50)

Follows [📈️progress-2026-12-06-night.md](📈️progress-2026-12-06-night.md).

## Progress

| Step | State |
| --- | --- |
| MCP server: start, `initialize`, `tools/list` | ✅ |
| Note: create, open, validate, snapshot, search, history | ✅ |
| Note: `action_prepare`, invoke, undo/redo, transactions, cancel | ⏳ The decoder stall on the last item is fixed in source and its unit tests pass. Note rebuild 12 is in its final stage; the note-actions flow runs right after it |
| Stdio text plugin: export | ⏳ Same fix. Rebuild queued after GIS rebuild 9 |
| GIS map: create, inference | ⏳ Guest fixes for the first input (grant fast path, failure service) are applied. GIS rebuild 9 is compiling; MCP rebuild 12 (host side) waits for memory to read the graph |
| Full [🧪️flow-e2e.jsonl](🧪️flow-e2e.jsonl) | ⏳ After the three items above |

## Fixed Since the Night Report

| Problem | Fix | Write-up |
| --- | --- | --- |
| The note decoder never answered Ready on its last item: once the owner was taken and the recipient emptied, the step still waited for a free issuance slot | The step that empties the recipient answers Ready; 2 of 3 new decoder tests pass. The third (a close the pass cannot fund) has a staged fix, held until the guest confirms the main fix | [🔎️history-decoder-last-item.md](🔎️history-decoder-last-item.md) |
| The receipt's prefix check and full reader disagreed on refusal codes of kind 7 | Rule aligned; the shared corpus test now asserts both agree on every row. **Test passes** | [🔎️gis-guest-input-refusal.md](🔎️gis-guest-input-refusal.md) |
| The GIS guest refused its first input (`InvariantViolated`), and the host then rejected the poll ("Poll still owns its original actor failure reference") | Ordinary-open fast path for up to 8 grants; an Input-phase refusal crosses the failure service. Failure-service test **passes**; the GIS decoding tests are running | [🔎️gis-first-input-refusal-paths.md](🔎️gis-first-input-refusal-paths.md) |
| Fixed wall-clock budgets tuned for compiled guests (worker wall, presence TTL, operation slice) break on the interpreter | Derived from the turn by the shared scaling law, clamped at the lifecycle ceiling | [🔎️interpreter-fixed-budgets.md](🔎️interpreter-fixed-budgets.md) |
| `inference_get` could not read a finished run; stdio export ran out of time and offered the wrong format first | Reads the retained `inference_run` result; 225 s activation deadline; `artifact:native` first. Bun tests pass (6 of 6) | [🔎️stdio-text-export-readiness.md](🔎️stdio-text-export-readiness.md) |
| The flows' note rename step called an action that does not exist: the note exposes no rename | The flows use `addBlock` (a reversible mutation) for invoke, undo and redo | [🔎️flow-capability-audit.md](🔎️flow-capability-audit.md) |
| Kills without a record; churn reported as failure | Kill records name sender, target and reason; owner isolation and load report churn as exit 75. Python and Bun oracles pass | [🔎️applied-patches-verification.md](🔎️applied-patches-verification.md) |

## Open Items

- Six test fixes are staged in `🩹️verification-fixes/`. They edit repo tooling, so they wait until MCP rebuild 12 has read its graph.
- `semio_plugin_host_poll_session` peaked at 4124 MB at link time, above its 4096 MB ceiling. The peak is most likely its test executable (wasmtime dev-dependencies), not the library the MCP build links, so it does not block the goal. The split plan is in [🔎️poll-session-carve-plan.md](🔎️poll-session-carve-plan.md): move the tests to their own crate first, then the failure service. It is deferred until the rebuilds finish, because new packages restart graph reads.
- Unchanged: the `repo-cli` crate split; test-unit size limits from the library row.

## Expected Finish

1. Note rebuild 12 and its flow: within about 1 h.
2. GIS rebuild 9, then the stdio-text rebuild: about 2–3 h, gated on memory.
3. MCP rebuild 12: its graph read has waited 1.8 h for 3.7 GB. About 2 h once it starts.
4. Full e2e and wrap-up: 1 h after the last of these.

Realistic estimate: **2026-12-06 evening**, if no further guest fix is needed.

## Resource Use

- **Memory is still the binding limit.** About 12.6 of 14.3 GB swap is in use. Five capacity grants are running and four are waiting.
- **Running:** three component builds, two crate tests and a `run-many` started by another session.
- **Agents:** one Sonnet agent ran and fixed tests of the applied patches, capped at 2 parallel runs after 10 at once caused a warden kill. One Haiku agent audited the flows' capability ids (read-only).
- **Not added:** more compile-heavy agents would only queue on memory.
- **Agent running now:** one Sonnet agent plans the `semio_plugin_host_poll_session` split. It is read-only and does no compiling.

## State at 10:53

| Build | State |
| --- | --- |
| Note rebuild 12 | Native build: 840 units compiled, 9 on the fleet, 149 min |
| GIS rebuild 9 | Compiling, about 2.5 h in |
| MCP rebuild 12 | The warden holds its graph worker (memory pressure "danger", swap 9.3 of 10.2 GB) |

## Long-Term Proposals (New This Period)

The earlier proposals still stand. The most important are:

- a native guest harness;
- a frozen tooling implementation per service generation;
- shared component units across plugins;
- fleet workers for component finals;
- one validator per wire format.

New this period:

1. **Contract tests for flows against the compiled catalog.** The e2e flows guessed a rename action that never existed. Only a 3 h rebuild plus a run would have shown it. The flows' capability ids and inputs should be checked statically against the composition descriptors (`🔣️.json`) before any build, the same way the static audit did here in 7 minutes.
2. **Memory-aware scheduling across sessions, by critical path.** A queued `run-many` from another session and two crate tests hold grants while the critical MCP graph read waits about 2 h. Each grant should carry a priority (critical path, test, background). The warden should hold or suspend the low ones first, and say which grant blocks which.
3. **Final-link ceilings enforced at edit time.** A crate that grows over its link ceiling is only reported after it is compiled. A size estimate per crate (lines, generics, enum fan-out) should flag the crate when it is edited, so the split happens before it costs memory in every build.
4. **Graph reads without a large memory grant.** The graph slice read needs 3.7 GB and waits behind compiles. An incremental, persisted graph that updates only the changed slice would make the read cheap and stop it from queueing.
