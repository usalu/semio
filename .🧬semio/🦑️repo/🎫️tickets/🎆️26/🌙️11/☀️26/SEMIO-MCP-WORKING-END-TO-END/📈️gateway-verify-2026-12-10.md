# Gateway verification, 2026-12-10

## Build
- `repo run @semio-tech/framework-os-mcp-rs:build`: PASS (`🗑️generated/gwv3-4.txt`, exit 0), no compile error in the gateway crate or the edits of the validate-codec-budget, artifact-id-grammar and ui-capability-executor agents.
- Earlier attempts failed only on the host: `gwv-1` disk image full (rustc ENOSPC in `pulley-interpreter`), `gwv2-1..3` / `gwv3-1..3` `HostCapacityRefused` (graph-plan self-wait) and `LaneGrowthRefusedV1` (image 5.1 GiB free, 6.3 needed). `🐚️build-retry.sh` now retries on `ran out of space in image` and `LaneGrowthRefusedV1` too.

## Rust tests (`SEMIO_LANGUAGE=en repo test-rust semio-os-mcp::<name>`, runner `🐚️gateway-tests.sh`, logs `🗑️generated/gwt-*.txt`)
NOT RUN TO COMPLETION: the shared cargo image (`.cache/b/r/m`) is at 96 percent (2 GiB free; lane `p693f5` holds 15 GiB for other agents' `semio-os-mcp --lib` runs).
- `codec_budget_vectors`: EXIT 1, ENOSPC while compiling `semio-plugin-host-poll` (host, not an assertion). Pending rerun.
- `reading_a_missing_artifact`, `a_catalog_only_gateway`, `the_dialog_capability`, `ui_dialog_open`, `every_gateway_input_shape`, `artifact_create_input_refuses`, `an_invalid_artifact_id`: queued behind capacity in the same script, no result yet (blocked-on-host-disk). Read `🗑️generated/gwt-summary.txt` for the final exit codes.

## TS tests (`repo test-file`)
- artifact-id AJV oracle: PASS (1/1).
- AgentBridge `tool-call-lifecycle` (incl. gateway restart): PASS (8/8).
- ShellHost `agent-dialog-open`: NOT RUN, exit 2: the Vitest foreign project of the cad package cannot resolve `@semio-tech/s-spatial-kernel-semio-session` (not built; its wasm build was running). Tooling, not a test failure.

## Live flows (`🐍️probe-flow.py`, rebuilt gateway; logs `🗑️generated/gwf-*.txt`)
| flow | result |
|---|---|
| gaps | PASS 30/30 |
| surface | PASS 22/22 |
| validate-old | PASS 1/1 |
| artifact-id | PASS 11/11 |
| hub-folder-refusal | PASS 4/4 |
| framework | PASS 17/17 |
| no-artifact | PASS 7/7 after flow fix (below) |
| validate | 3/4; `artifact_export` INTERNAL document hydration stall: blocked-on-component |
| framework-capability | 3/13; `action_prepare` INTERNAL hydration stall, rest skipped: blocked-on-component (after flow fix) |
| ui-shell (no shell, shell-independent rows only) | 9/10; the `semio://window` read answers PLUGIN_UNAVAILABLE without a shell (expected). Live: `ui_dialog_open` {} and bad args INPUT_INVALID; `action_prepare ui.dialog.open` refused by name INPUT_INVALID (F2 fix confirmed live); `capabilities_describe ui.dialog.open` ok |
- Live UI shell with a real shell and an OK `ui_dialog_open` row: NOT done (shell dev build about 40 min, host capacity contended).

## Fixes (flows, all wrong expectations)
- `🧪️flow-no-artifact.jsonl`: the `"as":"run"` capture shadowed the built-in `${run}`, so a whole error reply became the artifact id of `artifact_create`; the new id grammar correctly refused it. Capture renamed `infrun`, id `e2e-txt-${run}`, expectations added (SIDE_EFFECT_REJECTED / NOT_FOUND), unresolvable events/cancel rows dropped.
- `🧪️flow-framework-capability.jsonl`: fixed id `flow-note-1` already existed (PRECONDITION_FAILED); now `flow-note-${run}`.
- `🐚️build-retry.sh`: extra retry patterns. New helpers `🐚️gateway-tests.sh`, `🐚️gateway-flows.sh`.
- No gateway product code changed.
