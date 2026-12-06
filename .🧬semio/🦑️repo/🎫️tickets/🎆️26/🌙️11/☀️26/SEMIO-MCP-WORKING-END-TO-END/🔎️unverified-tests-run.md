# Unverified Tests Run

Logs: scratchpad `tests-ts*.txt`, `tests-rerun.txt`, `tests-rs-*.txt`.

## Passed (`repo test-file`, one at a time)
- admission `🧪️tests/🪆️parent/🟦️.ts` (broker livelock): 8 pass.
- admission `🧪️tests/🧯️available/🟦️.ts`: 6 pass.
- admission `🧪️tests/🐕️watchdog/🟦️.ts`: 11 pass after the fix below.
- admission `🧪️tests/⌛️deadlines/🟦️.ts`: 10 pass (first run cancelled by me while waiting for host capacity, not a test result).
- `🕸️graph/📥️load/🧭️registry-follow/🧪️tests/🟦️.ts` (owner registry self-settle): 15 pass; `🏗️build/🧪️tests/🕸️graph/🧭️registry-follow/🟦️.ts`: 12 pass.
- `🔌️nx-plugin/📤️arguments/🧪️tests/📥️native-caller/🟦️.ts` (Nx installation path): 18 pass.
- Rust `repo cargo ... test -p semio-build-scheduler refusal`: `reports_a_refusal_as_the_brokers_answer_not_as_attempts`, `waits_through_refusals`, `decodes_terminal_admission_refusals` pass.

## Fix made
- Watchdog test "a timed-out forecast retains memory evidence only for matching local compiler inputs" failed: the broker's `headroom` reply now carries `predictedBytes` (the `previewBytes` change in `🎟️admission/🟦️.ts`), the test expected the exact old object. The three assertions now use `expect.objectContaining`, the matching case also asserts `predictedBytes == ceil(1.15 * 6000 MiB)`.

## Not verified
- Scheduler lock-queue fixture (`semio-framework-repo-cli`, `lock_queue_decisions_match_the_neutral_fixture`): `repo cargo` refuses the crate before compiling ("reads generated input, which only the compiler can attest" for `repo-cli/🚪️entrypoint/🦀️.rs`); policy gate of that crate, not caused by the `command` field change.
- `guest_fault_decodes_…` (`semio-os-mcp-workspace`): the lib test target does not compile, 5 errors, all in `🏠️workspace/🧪️tests/🔬️long/🦀️.rs` (committed 2026-12-04 10:51; not touched by us): `ProbeStore::new` now takes `(envelope, actor: ActorId)`, `DslValue` compared with `&str`/integer, `&mut PluginArtifactChannel: ArtifactChannel` unsatisfied (peer API changes). Not chased (store rebuild about 1.5 h); the `🔬️quick` guest test needs this target to compile.
- `lane_edit_ids_from_spr`: no unit test of its own; `cargo check --tests -p semio-os-store-codec-registry` passes (exit 0).
- `cargo check --tests -p semio-os-mcp-plugin-runtime`: fails in dependency `semio-framework-value-snapshot-read` (`RetainedCloneSourceAdmissionBirth` missing in `semio_framework_value::retained_clone`), a peer's in-flight edit in `🌱️value`, not ours.
- Siblings (`dispatch`, `port`, `server`, `tools-gateway`, `wire`) `--tests` checks: queued in scratchpad `run-check.sh`, results in `tests-chk-summary.txt`; not complete at the time of writing.
- Model roster test: not run.

Note: the sibling checks (`run-check.sh`) were still running at 01:35; read `tests-chk-summary.txt` in the scratchpad for later results.

## Model Roster

`repo test-file …/🌉️mcp/📡️stdio/📦️component-models/🧪️tests/🟦️.ts`: 12 pass, 0 fail (2026-12-05).

## Workspace long test
- `semio-os-mcp-workspace` test build now compiles and `repo cargo ... test -p semio-os-mcp-workspace` passes 6/6 (`workspace_long`, incl. `a_long_history_document_loads_through_polls_and_a_cancel_restores_the_previous_document`). All test modules (`🧪️tests/🔬️long`, `🔬️quick`) are one lib target, so the build covers them; no further breakage.
- Test fixes in `🏠️workspace/🧪️tests/🔬️long/🦀️.rs`: `ProbeStore::new::<ArtifactSnapshotPublication>(envelope, ActorId("shell"))`; `DslValue` comparisons via `.as_str()` / `.as_u64()` (no `PartialEq` with literals); `document_witness`/`history_stamp` pass `channel` (already `&mut PluginArtifactChannel`) instead of `&mut channel`. `PluginArtifactChannel` does implement `ArtifactChannel`; no production change needed.
- Behaviour drift: `a_headless_commit_propagates_to_a_second_host_on_the_same_folder` failed deterministically (`artifact shared-doc changed in its folder`) because the shell actor now persists its genesis archive at open, so the agent's `create_archive_if_absent` loses. The test now waits for that archive before the agent's `ensure_probe_artifact`, so the agent commits on top of the shell's genesis.
- Blocker fixed in passing: `semio-plugin-host-shard` failed to compile (`ledger_owner` private, called from sibling module `shard-loop-registry-and-pump`); made it `pub(crate)` in `🎬️shard-loop-frame-turns-and-job-control/🦀️.rs`.
- `guest_fault` / `lane_edit_ids` tests do not live in this crate (matches in the `plugin` crates and the store codec); not run here.
