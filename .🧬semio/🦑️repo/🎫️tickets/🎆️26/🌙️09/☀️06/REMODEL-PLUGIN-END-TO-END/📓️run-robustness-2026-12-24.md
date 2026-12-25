# Run robustness: how a reconstruction run ends (track `runtime`)

Changed files are complete copies under `~/.rb/work/runtime/new/`. Nothing in live was edited, no cargo and no headless browser ran.
`S` = `E/🧵️reconstruction-session`, `U` = `S/🧪️tests/🔬️unit/🦀️.rs`, `F` = `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin`.

## Audit (read from source; the cited laws were not run in this session)

| Case | What happens today | Message | Law |
| --- | --- | --- | --- |
| Pause | framework does not step the job (`F/⏯️tool-run`, `drive_selected_tool_run`); Step drives one unit | Paused / Pausiert (`⏯️tool-run/🏷️actions-labels`) | framework `tool_run_pause_then_step_drives_exactly_one_unit_per_step` |
| Resume | same job goes on; a rebuilt job replays silently to its checkpoint | "Resumed; decisions so far" (en, de) | `U` `a_resumed_run_replays_silently_to_its_checkpoint_and_ends_with_the_same_result`; framework `tool_run_reconfigure_resumes_from_its_checkpoint_and_a_lowered_target_retracts` |
| Cancel | job returns Cancelled, also mid turn and during bundle adjustment, then retires its owners; provisional changes discarded | Aborted, nothing was changed / Abgebrochen, nichts wurde geändert | `U` `cancellation_stops_publication_…`, `a_cancel_that_arrives_during_a_turn_stops_that_turn`, `a_run_holding_the_largest_photos_is_cancelled_and_closed`, `bundle_adjustment_reports_iteration_and_error_and_cancels_within_bounded_turns` |
| Page reload | ledger and job are guest memory and vanish (contract §2.2: same as abort); the document keeps only finalized results | none (gap, framework) | none |
| Allocator refuses | engine `provide_memory` ends the run with the missing amount | `notEnoughMemory` (en, de) | engine `🔬️memory-shortage` |
| 85 % of the grant | not applied to runs: only cold document loads check it | none (gap) | none |

## Gaps closed (in `new/`)

| Gap | Change | Law in `U` (fixture `S/🧪️tests/🧠️run-ends`) |
| --- | --- | --- |
| A run kept allocating past 85 % of its grant, up to the abort of the worker | `🏃️run-job`: before each unit, at or above `guest_linear_memory_refusal_ceiling_bytes()` the run faults with the new reason `memoryCeiling` (code 49, en/de, names used and granted MB). Contract and `🔣️.json` updated | `a_run_ends_at_the_refusal_share_of_its_memory_grant` |
| A fault while a resumed run still replayed published no reason (steps are muted during replay) | `fault` makes the run live before it records its step | `a_resumed_run_that_ends_during_its_replay_still_says_why` |
| An internal error (reload of a released photo, op encoding, provisional cap, products) ended Faulted without any step | such an error now records `pipelineFailed` with the stage | `a_run_that_cannot_read_a_released_photo_again_says_in_which_stage_it_failed` |

Third-party oracle for the ceiling fixture: `S/🧪️tests/🧠️run-ends/🟦️.ts` (ajv schema, sqlite arithmetic). Ran from a scratch copy: 1 pass, 5 expectations. The three Rust laws are **not compiled or run**.

`S/📦️packages/🦀️rust/Cargo.toml` gains a path dependency on `semio-framework-trace`; `Cargo.lock` gets one edge (the ticket test script runs `cargo update --offline`; a `--locked` build needs the lock updated first).

Known limit of the ceiling: linear memory never shrinks, so after a run that reached 85 % the same worker refuses the next run even where freed space would have served it. The message therefore asks for a reload. This follows the guest refusal policy that cold loads already apply.

## Open, outside this track

- **Page reload has no message.** Needs a framework change: persist a local-only marker per document `{toolId, runId, state}` while a run is not settled, clear it on Finalized/Aborted/Faulted/Dismiss, and on instance open show a notice for a surviving marker. Suggested reason: en "The reconstruction was interrupted when the page was closed or reloaded. Nothing was changed. Start it again." de "Die Rekonstruktion wurde durch Schließen oder Neuladen der Seite unterbrochen. Nichts wurde geändert. Erneut starten."
- **Engine allocations between two units** (track `quality`, `🏭️reconstruction/🏗️engine-core`): `provide_memory` asks only the allocator. One large stage allocation can pass 85 % before the run job reads memory again. Proposed: also refuse when `guest_linear_memory_bytes() + needed > guest_linear_memory_refusal_ceiling_bytes()`, sharing the free-space limit above.

## Inspection previews stored by the run (asked by track `tools`, landing step 6)

Staged under `~/.rb/work/runtime/new/`, on top of the run changes above: `S/🔎️inspection/🦀️.rs` (new), `S/🦀️.rs`, `S/🏃️run-job/🦀️.rs`, `S/🎁️products-and-outbox/🦀️.rs`, `U`, `S/🧪️tests/🔎️inspection-store` (schema, fixture, sqlite and ajv oracle).

- Point quality is taken when the sparse cloud is complete (published points only), one depth picture per `DepthMapEstimated`, one matched pair per turn while the engine's next stage is dense stereo (before the keypoints go), and at commit one asset per turn. All three ids are always bound, without content where there is nothing.
- Laws in `U`: `a_result_binds_all_three_inspection_assets_and_names_the_empty_ones`; `the_provisional_result_applies_onto_its_base_…` now also reads the three assets back.

Not live, so this does not compile on live alone:
- io module `semio_s_artifact_remodel_remodeling_io::standards::v1::subsets::any::io::inspection` and the io crate's staged `Cargo.toml` (`~/.rb/work/tools2/new`, track `tools`; corrected: not the editor kit). The session now depends on the io crate; a manifest walk with the staged manifests finds no path from io back to the session. `Cargo.lock` gets one more edge;
- `sparse_point_quality`, `depth_view`, `matched_pair_count`, `pair_correspondences` (`~/.rb/work/quality/new`, `🏭️reconstruction/🔎️inspection`, track `quality`). The signatures differ from the request: `depth_view` takes the view index of the observation, pairs are read by index.

Merge hazard: `~/.rb/work/quality/new` holds its own `🏃️run-job` and `🧭️run-contract`, not based on the runtime copies. Quality lands first; merge live into the runtime copies before the next build.

Unverified: no Rust was compiled or run (rustfmt is not installed either). The bun oracle ran from a scratch copy: 1 pass, 5 expectations. Not measured: the turn that encodes the depth asset text (up to about 24 MB) and the single turn that computes the quality of all sparse points.
