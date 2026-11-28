# App laws green run, 2026-11-27 / 28

Target: `@semio-tech/s-composition-laws-rs:test-generation3d-app-laws` via `app-laws-retry.sh`.

Each row is one failure found in the compile chain, with its root cause and fix.

| # | Failure | Root cause | Fix |
|---|---------|-----------|-----|
| 1 | `SequenceMainWindowConfigMutation: OpBinaryReceiving` not satisfied | Sequence plugin was not migrated when `OpBinaryReceiving` was introduced. `OpBinary` there is a canonical JSON codec, so the authored codec is the only wire decoder. | `original_decoded_operation_receiving!` and `artifact_persisted_encoded_binary_operation!` for the config mutation in `…/📽️main/🎚️config/🦀️.rs`; `SequenceMutation` already had both. Round-trip test `sequence_main_window_config_original_receiving_round_trips_every_mutation` (admit, step, take, funded close) in `…/🎚️config/🧪️tests/🔬️window/🦀️.rs`, with the `semio-framework-value-testing-admission` dev-dependency in the editor crate manifest. |
| 2 | `semio_plugin::tool_contract` is private | Module made private; the public path is `semio_plugin::app`. | `🎹️app/🦀️.rs` and `🎞️import/🦀️.rs` now use `semio_plugin::app::{ArtifactReservedWork, admit_reserved_work}`. |
| 3 | `ValueRetirement::close_step` / `push_dictionary` / `RegistryRetirement::close_step` take a funded `RetainedAllocationEffect`, not a grant | The neural retirement API became effect-based. The Sequence persistent and retained owners still drove it with `RetainedCloneGrant`. | `release_one` is now `release_one(effect) -> SequenceRelease`; the helpers `sequence_poll_step`, `sequence_drain_retirement`, `sequence_push_pending`, `sequence_push_params` and `sequence_unit` are effect-based. Registry supervisor close folded into the Run state. Both jobs close via `close_original_retained_effect_step`. Files: `🔁️persistent/🦀️.rs`, `🧵️retained/🦀️.rs`. |
| 4 | Import job against the new construction, receiving and emission API | `admit_original_construction` is now `admit_original_construction_settled` with a resident `OriginalConstructionAdmission`; `with_native_receiving` takes an outcome slot; `JsonGrammarCursor::step` needs an effect; the admission and receiver `take_output` / `advance` / `close_step` are effect-based; `prepare_child_original` takes the `StepContext`. | `🎞️import/🦀️.rs` rewritten on `OriginalPackReceiving<Dictionary>::admit_value / advance / take / close_step` (plugin job-receiving toolkit), settled construction with its failure custody and retirement, effect-based `close_turn`, `close_original_effect_step`. New path dependency `semio-plugin-job-receiving` in the sequence crate manifest. |
| 5 | Stale composition test support (generation3d law targets) | Facade no longer glob-exports `widget_id` and `create_generation3d_app`; `ActionMeta.view_state` is `Option<Arc<ViewModel>>`; `PluginApp::pending_effects`, `settle_framework_reserved_admission`, `owe_attached_previews`, `with_host`, `with_host_session`, `FlowEvalSession::tick` and `close_step` gained a context, grant or `Result`. | Test-only fixes under `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧊️generation3d`. Shared imports (`widget_id_for as widget_id`, `manifest::create_generation3d_app`), `Arc::new` view state, `fixture_pending_effects`, `tick_cold`, `close_step_cold`, `with_host(...).expect(...)`, `with_host_session(..., TURN, ...)`, `preview_eval` alias, `owe_attached_previews(..., TURN)`. |

## Environment notes

- Several runs failed with ENOSPC or an unrelated host failure (corrupt rlib after a full disk; `repo cache cas gc` fixed it).
- Two runs were stopped by concurrent edits by other agents (a missing private Nx engine import, a mid-edit `l3d_blockers` probe); both cleared by waiting and rerunning.
- One run was SIGTERMed by the host.

## State at hand-off (2026-11-28 ~12:00)

The target is not green yet. The last run (`test-generation3d-app-laws-1.log`, run 33) got past every compile error from rows 1 to 5. It then stopped on a framework derive mismatch outside the sequence and law-fixture files:

`error[E0271]: type mismatch resolving <Generation2dTransient as SnapshotProjection>::Output == Generation2dTransient`

It is reported at `generation2d/…/✏️editor/🫧️transient` (`🧬️schema/🧬️mutations/🦀️.rs:9`, `dsl::Mutations` / `CanonicalJsonTree`). `semio_framework_value_derive/🧬️retained-clone` and `semio_framework_job` were edited by other agents within the last 90 minutes, so this looks like an in-flight framework change, not a stale migration in the files above. No law has executed yet, so there are no test counts.

Other agents' in-flight edits that stopped earlier runs (each cleared by waiting and rerunning): `l3d_blockers`, `begin_supersede` / `supersede_epoch`, `SPAWN_RETRY_PULLS`, `zero_why`, `abandoned_by`, `with_native_retirement_receiving` closure arity.

Each law run needs 45 to 70 minutes (the cargo step alone is about an hour), and a run killed at the budget has to start over.

Next step: wait until `semio_framework_value_derive` is quiet, then rerun `app-laws-retry.sh`. If `Generation2dTransient` still fails, align its `SnapshotProjection` derive and its `Mutations` derive.

## Runs 34 to 36 (2026-11-28 afternoon)

| # | Failure | Root cause | Fix |
|---|---------|-----------|-----|
| 6 | `E0271` `<Generation2dTransient as SnapshotProjection>::Output == Generation2dTransient` | Not a framework change. The `SnapshotProjection` derive emits `Output = Box<Self>` unless the type declares `by_value_projection`; the paged one-item store requires `Output = Self`. The wfc and pdf transients already declare it; Generation2d and Generation3d did not. | `by_value_projection` added to the `#[value(...)]` of `Generation2dTransient` and `Generation3dTransient` (`…/✏️editor/🫧️transient/🦀️.rs`, line 9). The sequence editor crate already has the `semio-framework-value-testing-admission` dev-dependency. |

- Run 34 was lost when another agent's `phase-law-4` run cleared `🗑️generated`. Runs 35 and `phase-law-5` both failed with ENOSPC (host free 15 to 19 GiB) while compiling; no compile error from the fix above appeared.
- `repo cache gc` (log `🗑️generated/gc-drain.log`): host free 15 GiB before, 21 GiB after. The drain did not retire the rust image: "no quiescent turn came within the drain bound while the host is below its free-space reserve". Launching run 36 anyway.

## Run 38: viewer test binary carved (2026-11-28 evening)

The memory warden cancelled run 38 at the link of `generation3d-app-laws-viewer` (host peak 4232 MB, final link ceiling 4096 MB, not on the carving list). The viewer binary is now three binaries, split by viewer concern. All three stay in the `generation3d-app-laws` target family, so `test-generation3d-app-laws` still runs every law.

| Cargo test target | Directory under `🧪️tests/🧊️generation3d/` | Laws |
|---|---|---|
| `generation3d-app-laws-viewer` | `🔭️viewer-laws` | viewer definition (8), preview window (12), eight viewer commands (12) |
| `generation3d-app-laws-viewer-eval-chain` | `⛓️viewer-eval-chain-laws` | eval chain (5), status contract (7) |
| `generation3d-app-laws-viewer-preview-eval` | `🧵️viewer-preview-eval-laws` | preview-eval (11), serial-lock discipline (5) |

- The viewer harness (`context`, 155 lines) moved from the viewer unit law file to `…/👁️viewer/🧪️tests/🔬️unit/🧰️context/🦀️.rs`; the unit file includes it, and the two new binaries include it without the unit laws, so no law runs twice.
- The 30 shared `use` lines of the three viewer wrappers moved to `📥️viewer-imports/🦀️.rs`, the same pattern as `📥️editor-imports`.
- The serial-lock laws need both the editor and the viewer harness door, so they sit with preview-eval, which then holds `editor_domain` and the viewer context.
- Files: `Cargo.toml` (two `[[test]]`), fixture `🔣️.json` (four suites retargeted; the viewer unit hash repinned by `ownership-hash-drift.ts --write`).
