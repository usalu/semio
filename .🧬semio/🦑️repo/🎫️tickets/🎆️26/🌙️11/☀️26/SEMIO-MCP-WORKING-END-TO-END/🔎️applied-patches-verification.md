# 🔎️ Applied Patches Verification

Rule since the coordinator note: no direct source edits; every fix is staged as a patch in `🩹️verification-fixes/`.

## Status

| Patch set | Test | Result |
|---|---|---|
| interpreter-budgets | `semio_framework_trace::ceilings-and-diagnostics::step_budget_laws` | queued, not yet decided |
| interpreter-budgets | `semio_plugin_job` `worker_wall_laws`, reactor ops `slice_deadline_laws` | not run |
| gis-open-grants | decode-turns `ordinary_open_owns_exact_event_and_retires_its_capacity` | not run |
| generic-decoder-grants | decode-turns `generic_open_decodes_every_grant_count_under_every_profile` | not run |
| input-failure-service | `semio_plugin_host_poll_session::failure_service::input_refusal_crosses_the_failure_service_then_settles` | PASS (1 passed) |
| inference-get | `inference_get_reads_the_retained_run_result` | not run |
| stdio-export | Bun `🌉️mcp/🏠️workspace/🧪️tests/🟦️.ts` | PASS (6 pass, 0 fail) |
| stdio-export | `semio_os_mcp::workspace_quick::natural_file_apps_offer_the_native_port_before_the_archive` | running, `🗑️generated/mcpquick.txt` |
| kill-records | Bun `death-note/🧪️tests/🟦️.ts` | PASS (12 pass) |
| kill-records | Bun `termination/🧪️tests/🔭️raw-senders/🟦️.ts` | FAIL in snapshot (no git worktree there); PASS live with `--timeout 120000` (default 5 s times out at 10 to 17 s); fix 4 |
| kill-records | Bun nx `failure-tail/🧪️tests/🛰️interruption/🟦️.ts` | FAIL 2 of 6 (4 pass): stale expectations, fixes 2 and 3 |
| kill-records | Python oracles: `🧫️kill-record/🐍️.py` vs `expected.jsonl` | PASS (identical); nx `🛰️interruption/🐍️.py` runs |
| kill-records | Rust `semio_framework_process_owned_child::kill_record::tests::writes_the_lines_of_the_shared_fixture` | running |
| churn-exit-75 | Bun `owner-isolation/🧪️tests/🟦️.ts` | FAIL: import depth, fix 1 (also leaves the tests in it unrun) |
| churn-exit-75 | Python oracle `owner-isolation/🧪️tests/🐍️oracle/🐍️.py` against the fixture | PASS: equals every retry and churn case |

## Log

- First `repo test-rust` failed before any test: `Export named 'readDependencyBindingFactsV1' not found` in `📦️dependencies/♻️collection/🟦️.ts` (imported by `💾️storage/🟦️.ts:12`), a peer's in-flight edit. Not touched. A retry loaded the tooling and is queued behind the graph slice worker.
- MCP rebuild 11 log: no `^error` lines; it was still waiting for a graph slice worker.

## Notes

- Trace tests (`semio_framework_trace::ceilings_and_diagnostics::step_budget_laws::*`, module name has underscores): the crate compiles; the runs were killed by the host memory warden (SIGKILL on a bun-eval) while other runs were in flight. To rerun after the others finish.
- Full outputs: `🗑️generated/*.txt`.

- Coordinator cap: at most 2 of my runs active at once. No new run is started; the nine already queued drain. Order for any rerun: input, poll, inference, trace, rest.

- To honor the 2-run cap, the runs for `job`, `ops`, `inference`, `mcpquick` and `kill` were stopped (they were being re-asked alone after merged runs failed to decide); `input` and `poll` stay. Rerun order: inference, trace, job, ops, mcpquick, kill, as slots free.

- `input` first run used the wrong path (`decode-turns`, ran 0 tests with `--lib`); the module is `semio_plugin_actor_input::decode_turns` (declared in `📥️input/🦀️.rs`). Rerun with `decode_turns` plus the wire unit test `semio_plugin_actor_input_wire::ordinary_open::tests::*`: `🗑️generated/input2.txt`, `wire.txt`.

- `input2` (decode_turns): the run was cancelled by SIGTERM from owned execution (serde_core build script exit 143), not a test result; rerun as `input3`. `wire` (`ordinary_open::tests::*`): compile error in unchanged `lifecycle-ack.rs:225`, already fixed live meanwhile (`lifecycle-ack.rs:225` now imports from `semio_plugin_abi::actor_input_receipt`); rerun later.

## Fixes

Staged in `🩹️verification-fixes/` (README there), all dry-run clean, none applied:

1. churn test import needs 9 `..`.
2. nx status-line test uses the SIGTERM run signal case.
3. nx fixture row expects the skipped-dependents wording.
4. raw-senders test enumerates files without git (limits inventory helper), explicit 180 s timeout. It reports an untracked raw sender `🔬️test-file/🧱️prerequisites/🟦️.ts`.
5. kill-records: prerequisites test-file stop goes through the kill recorder (`5-prerequisites-kill-record.patch`).
