# Flow-eval baseline sequencing and pool fairness (2026-11-30)

## Status
Baseline-capture refusal fixed in source and past in the native law (the law now runs 48 s instead of 17 s and no longer reports "original geometry membership must finish before another baseline capture"). The law still FAILS at a second, different stall (below), so the census is not read and the `requesterDelivery` bounds stay provisional.

## 1. Root cause: baseline capture without its geometry retention
- `FlowEvalSession::capture_baseline_from` (`flow/host/eval-session/baseline-tick-sync-and-eval-json`) sets `baseline_geometry_pending = previous_channels.is_some()` and refuses the next capture while it is set.
- Only a finished preview-mesh retention (`retain_preview_meshes_step`, phase 7 in `eval-session/extension-generation-and-preview-retention`) clears it.
- The only caller of the retention is `preview_tessellate_invocations` (generation3d `preview-eval/preview-geometry`), reached from `finish_tick` solely when `extension_invocations.is_empty() && !more`. It also returned early for an empty eval JSON and for a missing geometry extension address, before retaining.
- A converged tick that still owed extension answers (or hit either early return) therefore captured a baseline and never retired its geometry membership; every following tick refused the next capture. The run job retried each turn (idle "more-work" turns, about 2 M fuel each).

## 2. Fix
- `preview_tessellate_invocations(..., source, issue, effect)`: the live-roster retention always runs on a converged tick; `issue` (true only when the tick owes no extension answers) decides whether tessellate invocations are minted. Empty eval JSON skips only when no baseline membership is pending. Address lookup moved after the retention.
- `finish_tick`: calls it whenever `!more`, with `issue = extension_invocations.is_empty()` (no handle is marked pending without being requested).

## 3. Idle-ceiling starvation (step 5): real
- `drive_turn_executors` (`plugin/reactor/turn/more-work-sources-and-tracing`) pumped the process worker pool only when `!executor_deadline_work`. A run job that always has ready work at the executor hold (never idle) therefore starved every pooled worker step, among them the store initializer's `admit_pending` worker admission, until `STORE_INITIALIZER_WORKER_IDLE_CEILING_US` (30 s of wall clock) faulted it ("worker admission made no progress within its idle ceiling").
- Fix: `pool_pump_due(executor_deadline_work, &mut skipped)`; the pool is skipped for at most `POOL_PUMP_MAX_SKIPPED_TURNS = 1` consecutive turn. Law `a_saturated_executor_never_starves_the_process_pool` with fixture `turn/tests/pool-pump-fairness/fixture` (language-agnostic rows).

## 4. Law run: `a_resumable_phase_answer...` after the fix (log `🗑️generated/baseline-3.log`)
New failure (not the baseline refusal): `retained publication` in `🔬️brep-extension/🦀️.rs:210`: "original fixture settlement stopped after 4496 turns ... stage 18 ... demand capacity 919168 release 473712 ... grant maximum_capacity_bytes 17644 ... typed operation `flowEvalTick` Worker term=true ext=true".
- Reading: the `flowEvalTick` hop op is terminal but cannot be drained. The cancellation-cleanup maintenance stage 18 quotes a 919 168 B capacity step while the turn grant has only 17 644 B left (policy 16 MiB), so no turn funds it; the fixture settle loop idles to its turn ceiling.
- Open question (not yet measured): why the caller `cx` has 16.7 MB of retained capacity unreleased across hops (about 18 x 919 168, the size of one FlowHost/FlowHostRetirement). Candidates: harness (`settle_registered_typed_operation_within` renews the grant from `cx.retained_grant()` at entry instead of `original_turn_ceiling()`, so each hop starts from what the previous hop left), or a host-close intake whose capacity is never credited back. Next step: instrument `cx.retained_grant()` per hop in `drive_preview_run`.

## Census
Not available yet (law fails before it prints `[STATS] requester deliveries`). `requesterDelivery` bounds unchanged: 100000 work units, 400 turns.

## Files changed
- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️preview-eval/🧊️preview-geometry/🦀️.rs`
- `.../🧵️preview-eval/⏱️tick-and-resolve/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/🔦️more-work-sources-and-tracing/🦀️.rs`
- `.../⚛️reactor/🔄️turn/🦀️.rs` (law module)
- new `.../⚛️reactor/🔄️turn/🧪️tests/⚖️pool-pump-fairness/{🦀️.rs,🔣️.json}`

## Update 2026-11-30 (late): second stall, harness cause, run history
- Run 5 refusal message showed the caller `cx` ceiling 268 435 456 B capacity with 266 893 914 B already retained, 963 428 items copied: the whole law ran every hop on ONE caller context, so the lifetime stock was spent by the later hops and the grant left was 17 644 B, below the 919 168 B step (the host-close / cancellation-cleanup quote). Production issues each host event its own stock; the harness did not.
- Fix (harness): `drive_preview_run` (`composition/tests/generation3d/tests/brep-extension`) now calls `fixture_succeed_event_stock(cx, OriginalFixtureCaller::event_stock())` at the top of every host event of the run, the pattern the pdf and puzzle laws use. NOT yet verified by a run.
- Diagnostics still in place (remove once green): `[HOP]` eprintln in the same driver; ceiling and retained-progress fields in `typed_operation_settlement_refusal`.
- Policy (coordinator-authorised): `generation3d-app-laws` carving family measured 5850 MB, budget 6300 MB, with an expectation in `unit-ceiling/tests`.
- Runs 6 to 19: killed by the host memory warden (reason danger, trigger compressed) at 33 to 36 percent free, or aborted by tool failures that were not mine (`image.json is link` lease check, `icon_pack_digest` generated module, `semio-plugin-instance-docs` source boundary, the source snapshot kept changing). Run 19 (gated at 55 percent free) compiled 410 units in one hour and was killed again. The compile of the editor-unit target needs a calm host for roughly two hours at -j1.
