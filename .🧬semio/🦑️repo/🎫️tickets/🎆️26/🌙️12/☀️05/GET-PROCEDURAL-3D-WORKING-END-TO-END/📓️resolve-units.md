# Resolve units: the reply receiver spent one retained unit per command step

## Cause (the hypothesis named the wrong job)

generation3d does not run `FlowResolveJobWork` (flow plugin). Its `flowEvalResolve` is `Generation3dFlowEvalWindowWork::step` -> `PreviewEvalReceive::step` -> `FlowEvaluationReplyReceiver::step` (flow host, `📥️evaluation/🦀️.rs`). That receiver did ONE unit per call (decoder item, cache micro-step, ledger slot, index insertion) and the command work returned `Progress` after every call. The decoder step additionally forced `maximum_items:1` out of the granted budget. No per-item rescan of the session exists; the cost is the unit count itself: about 100 to 190 retained units per Dictionary entry (key and value shared-owner admission, ordered-map update cursor, retirement), growing with log N, each paid in its own step.

## Law (native, phase-tagged counts, grant 48 items)

`🧰️framework/.../🌊️flow/🖥️host/📥️evaluation/🧪️tests/⏱️reply-units.rs` (target `evaluation-reply-units` in the laws crate). Asserts steps <= 8 + 2 * items / budget and near-linear item growth.

| reply | steps before | steps after | items (unchanged) |
| --- | --- | --- | --- |
| progress (Working) | 9 | 1 | 8 |
| complete, 8 entries | 901 (phase 2: 881) | 23 | 899 |
| complete, 64 entries | 9 101 | 208 | 9 099 |
| complete, 512 entries | 98 809 | 2 260 | 98 807 |

Before: law fails (901 steps for 899 items). After: both laws pass.

## Changes

- `FlowEvaluationReplyReceiver::step` (flow host `📥️evaluation/🦀️.rs`): the decoder phase takes the whole remaining grant instead of one item (net minus 22 bytes; the host session crate sits at its 262144-byte source cap, so the loop could not live there: a first attempt failed the native build with `source.read-bytes-exceeded`).
- `funded` (generation3d editor `🛠️preview-and-flow-eval-window-command-work/🦀️.rs`): repeats the receiver step while grant and fuel pay and it moves something; used for both `flowEvalResolve` and `flowTessellateResolve`. The law mirrors this loop.
- Not edited: files in `fleet-convergence-overwrites.list` (none of these paths is listed).

## Pre-existing failures seen (not caused here)

Baseline with the original code (same failures): `evaluation_tests::concurrent_evaluation_progress_revalidates_its_index_insertion`, `original_completed_preview_evaluation_donates_dictionary_to_actual_original_paid_cache` (lib), `recorded-math-resume::captured_math_progress_rearms...` (request JSON assertion, line 102).

## Browser result (one batched rebuild: flow 55 min, generation3d chain 69 min)

Hop timeline (default example, 7 nodes, `🗑️generated/resolve-units/probe-after.out`): Vector computing until about t+25 s, ExtrudeCurve at t+31 s, all 7 Evaluated at t+58 s (before: 195 s). Guest worker still about 90 percent busy with silent `flowEvalResolve`/`flowEvalTick` units until t+68 s. The 6 s step budget is still missed.

| journey | en | de |
| --- | --- | --- |
| mount | pass | pass |
| examples | pass | pass |
| inspection | pass | pass |
| evaluate-mesh-workbench | fail (step-6-expect 6 s) | fail |
| evaluate-box-fillet | fail | fail |
| edit | fail | fail |
| undo-redo | fail | fail |
| export | fail | fail |

## Remaining cost, proven natively (phase tags of `RetainedDictionaryInput`, test `decoder_phases`)

Per Dictionary entry the decoder spends about 66 `input-bind-retire`, 26 `input-bind-update` and 6 `input-bind-value` units (n=8: 592/238/51 for 9 entries; n=64: 6116/2690/275 for 65), growing with log N. Cause: every entry is inserted with `begin_set_shared` into a persistent ordered map and the previous map version is retired step by step (`ValueRetirement::from_map(replace(pairs, result))` in `🧠️neural/⚙️engine/🧵️retirement/🦀️.rs`). Next fix (needs a rebuild): bind all entries of a frame into one map at once (collect sorted pairs and build once) or insert in place when the root is uniquely owned, so no old version is retired per entry.

## Registry teardown

Not investigated (builds had priority); `FixtureRegistryHost::close` still panics when something outside the host keeps the shared registry.

## Follow-up: per-entry law and message census

- `evaluation-reply-units` now asserts amortized O(1) units per dictionary entry. It fails first: 112.4 / 142.2 / 193.0 retire+update+value units per entry at 8 / 64 / 512 entries (bound: n=512 at most 1.25x n=8).
- Baseline publication per hop is 1218 native steps (`measure_baseline_publication_units`), so it is not the dominant unit.
- Browser message census (`g3d-message-sizes.ts`, 40 s): 762k of 774k messages are 8-byte scheduling pings (about 19k/s, the yield loop), 1.2k messages exceed 64 bytes (28 MB total). The guest is yield-spinning rather than moving data.
- Not done yet: the ordered-map batch or unique-owner in-place insert (engine macro `ordered_update_engine!`), the session crate carve with the law calling the production `funded` loop, the zero-work typed-op park, the registry teardown `expect`, and the rebuild plus 16-journey run.

## Status of the ordered-batch agent (dictionary bulk build, funded carve, flow laws)

No new cargo builds are running from this agent. The queued law build was cancelled at the capacity gate.

Verified native (built and run):
- Units per entry (receiver law `evaluation-reply-units`): n=8 40.5, n=64 26.1, n=512 24.3 (items 324 / 1668 / 12420). Before: 112 / 142 / 193. The 1.25x bound holds. `recorded-math-resume` passes (2 tests).
- Ordered crate lib tests (workspace `🧰️framework/Cargo.toml`, `-p semio-framework-value-ordered --lib`): 36 pass, including `a_sorted_bulk_build_equals_sequential_inserts`, `a_sorted_bulk_build_retires_nothing_per_entry`, `an_abandoned_sorted_build_drains_every_owner`.
- Compiled together: the sorted build stack and `begin_join_shared` (ordered), the decoder bulk binding (neural), the new crate `semio-os-flow-host-preview-status`, `funded` in the session crate re-exported through `semio-os-flow` and used by generation3d, and the law calling the production `funded`.

Edited after the last compile (uncompiled):
- Fixture `FixtureRegistryHost::close`: `.expect` on the host close, and the registry close copy grant now follows `next_copy_byte_demand().max(64)` instead of a fixed 64. The diagnosis: with 0 readers left on the registry root, the fixed 64-byte copy grant made no progress on the registry retirement. Verify with `a_coalesced_tick_parks_a_whole_wave...`.
- `📥️evaluation/🧪️tests/🦀️.rs`: both session-close loops now use a `loaned` quoted-loan helper. This did NOT fix the two `evaluation_tests` stalls. They are still failing at session close, where `retire_source_step` returns Pending with zero progress and quotes demand (40,0,0,2). They failed the same way on the original code (pre-existing).
- Temporary debug line in `⏱️eval-session/🏁️close-and-retirement/🦀️.rs` (`eprintln!("DBGTAKE ...")` in `retire_source_step`). It prints the discriminant of the session source being retired, to identify the stalling owner. REMOVE before landing.

Source cap: `semio-os-flow-host` test:lib is exactly 262,144 bytes (100.0%, 31 files). No headroom. The session crate is under cap after the carve. The ordered test:lib is 249,248 bytes.

Next, in one batched law run: `evaluation_tests::` (flow-host-laws lib) to read DBGTAKE, then `a_coalesced_tick...` (flow-host lib). Run the ordered tests with `--manifest-path 🧰️framework/Cargo.toml`, since the root workspace excludes ordered.
