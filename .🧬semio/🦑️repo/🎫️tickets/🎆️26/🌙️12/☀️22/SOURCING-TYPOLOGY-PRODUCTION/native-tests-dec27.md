# 🧪️ Native test run, 27 December (`native-tests`)

Tree S26, `s26-cargo.sh`, debug profile, JOBS=3, one test binary at a time. Logs in `🗑️generated/native-tests/`.

| Suite | Passed | Failed | Note |
| --- | --- | --- | --- |
| domain (unit) | 3 | 0 | |
| domain_public_laws (contributed, geometry cache, catalog, presentation) | 42 | 0 | |
| picture (grid scene, rows) | 14 | 0 | |
| operations (unit) | 56 | 0 | first run 55/1: stale test, see below |
| viewer-windows (operations) | 18 | 0 | first run 11/7: stale test |
| commands | 8 | 0 | |
| field_control | 6 | 0 | |
| transfer | 17 | 0 | one test takes about 280 s in debug |

## Fixes

- Test wrong: two pool tests decoded only the table's spine, so `rows_json` was empty since table scenes travel in retained lanes. `pool-table/🧪️tests` and `👁️viewer/…/🏊️pool/🧪️tests` now use `artifact_app_laws::built_surface_scene`.

## Continuation after two machine restarts (28 December, JOBS=2, utility priority)

- `📚️catalog/🗂️index` bun test after the definition changes: 2 of 2.

| editor_app | 28 | 0 | |
| editor_actions | 33 | 3 | first run; causes below |
| editor_commands | 105 | 0 | 1 ignored |
| editor_store_slot | 3 | 0 | |
| editor_windows | 61 | 1 | first run; cause below |
| history close, conflicts, edits, inputs | 4 | 0 | |
| pane_smoke | 1 | 0 | |

Fixes for the first editor run (S26). Rerun: editor_actions 36 of 36, editor_windows 63 of 63.

- Product: the transfer job's publication contracts were not in the order of `SOURCING_CURATION_TRANSFER_TOOL_IDS` (`🧰️retained-commands/🦀️.rs`, `exportCuratedParts` moved after `exportCuratedModel`).
- Test wrong: `every_command()` listed `focusSearch` out of enum order; the bridge law gave `changeImageCaption` no caption (the bridge rightly refuses that) and now stages `value: ""` (`🧪️tests/🌉️actions/🦀️.rs`).
- Test wrong: the empty-pool law serialised the whole filter bar, which now holds retained pages; it reads the child keys (`🏊️pool/🧪️tests`).

Blocker: the host warden (enforce) cancels cargo without a capacity grant (exit 143); runs now go through `repo capacity run`, which queues behind the release build.

| Suite (artifact crate) | Passed | Failed |
| --- | --- | --- |
| format_laws | 16 | 0 |
| sqlite_snapshot | 21 | 0 |
| original_host_configuration, persisted_receiving_law | 2 | 0 |

Rerun after the definition changes and the parts list (03:05 to 03:25):

| Suite | Passed | Failed | Note |
| --- | --- | --- | --- |
| domain unit + public laws | 3 + 43 | 0 | first run 42/1, see below |
| picture | 14 | 0 | |
| transfer | 17 | 0 | wrote real documents; `🧪️tests/🧾️parts-list/🐍️.py` on them: ok |

- Test wrong: `left-stock` law used number factors 1.004/1.005, the same values as another law's kind, so the shared cache entry was already evaluated (`🔣️left-stock.json` now 1.008/1.009).

| typology crate (unit, conformance) | 30 + 2 | 0 | |

## Run of 28 December evening (after `settle` and the Curated changes; target cleared, JOBS=1, capacity grants)

| Suite | Passed | Failed | Note |
| --- | --- | --- | --- |
| child-group-pins | - | - | `check` drifted, `write` in S26 (mount hashes and the host function list: new scheduling functions; no law crate changed its laws) |
| semio-plugin-tests-12-2 lib | 27 | 30 | did not compile at first; see below. `typed_publication_takes_user_operations_before_background_work` passes; `retained_background_operation_yields_to_user_operations_and_still_ends` fails |
| semio-plugin-tests-12-2 publication_boundaries | 2 | 0 | |

tests-12-2:

- Did not compile: BASE and S26 miss helpers their laws call. Ported unchanged from the shared tree: `ToolOwnerWitness::{owner_type_name, test_with_name}`, `retained_ephemeral_after_document_edit` and its test host.
- The 30 failures are framework fixtures that no longer match the runtime ("original work requires its original caller loan", "original fixture app has no bound instance identity", "UI arena has no accepting lifetime registration", reactor turn future over one page). Not fixed. No BASE build was made to compare.
- Both fairness laws (the old one and `settle`'s background variant) stop at `⚖️slot-and-publication-fairness/🦀️.rs:137` with `interactive-job.typed-operation-session`: the fixture's Worker operation has no session. For user operations the selection is the same as in BASE, so the old law is not new breakage; the background yield end to end is therefore **unproven natively**.
| semio-plugin-tests-16 | - | - | does not compile (lib and `mounted-owned-child`): missing fixture `projection-birth.json`, missing crate `semio_plugin_tests_05_4`, signature drift; its law files are identical to BASE. Not fixed |
| semio-plugin-child lib | 0 | 0 | has no tests of its own |
| semio-plugin-tests-02 (child member registry, app builder) | 76 | 14 | 8 failures are retirement byte/item accounting in `child_member_registry_tests`, 6 are app-builder laws (reserved verbs, interactive-job classification). None calls the changed lending lookup (the law files are identical to BASE and `retiring_slot` picks the first retirement when none lends, as before). No BASE build to compare |
| semio-plugin-tests-17 lib | 9 | 13 | `composed_child_history_tests::member_backfill_answers_every_fixture_case` passes (the only child-follow law here). The 13 failures are the same fixture drift as in tests-12-2 (no bound instance identity, unpaid caller closure) in publication retirement, reload and empty-state laws |

| curation domain (unit + public laws, with `a_marking_is_no_material`, `a_total_that_reads_as_nothing_is_not_listed`) | 5 + 44 | 0 | |
| picture (curated rows, grid) | 14 | 0 | |
| transfer (parts list) | 17 | 0 | `🧾️parts-list/🐍️.py` on the written documents: ok |

Disk fell to 7.3 GiB free during this build (other work beside it). Test executables deleted; the private build folder `~/t/sourcing/build/debug` cleared before the next build.
| semio-plugin-interaction (`picked_selection` law included) | 34 | 1 | `a_pick_that_takes_the_last_id_away_clears_the_selection` passes. Failure: `original_local_interaction_copy_one_refuses_metadata_close…` (released-bytes accounting in unchanged query code). The live tests did not compile (stale constructor, as in BASE); `document_incarnation`/`document_generation` added to them |

- The one `semio-plugin-interaction` failure is older than our changes: `🕹️interaction/📃️query` (code and tests) is identical to BASE26, and no value, kernel or query source it depends on differs from BASE26 (the only differing framework sources are in typology and in plugin job, instance, child, reactor turn, interaction live tests and topology). Checked by comparing sources, not by building BASE26.
- 28 December, late: `editor_actions` was queued for memory and withdrawn so that the release build could run first.

## State at the hand-back (28 December, about 23:30)

Editor suites **not run** after `settle`'s and the Curated changes: editor_actions, editor_windows, editor_app, editor_commands, pane_smoke, viewer (`-p semio-s-artifact-sourcing-curation-operations`, unit and `viewer-windows`). The queued editor_actions run waited 50 minutes for its 6144 MB grant (about 8 GB short beside two headless browsers and other builds) and was withdrawn on the coordinator's word.

Also open:

- `semio-plugin-tests-12-2` was left to `settle`; my last full result (27 of 57) predates its new cancel, archive-load and window laws.
- The reactor receipt refusal law (`history-crash-dec28.md`) has not run: `W=/Users/ueli/t/s26`, `-p semio-plugin-reactor-turn --lib`.
- Last editor results are from the early hours of 28 December (app 28, actions 36, windows 63, commands 105, store_slot 3, history 4, pane_smoke 1, all passing) and do not cover the later changes.
- After the evening domain change (`is_listed`, `MARKING_DENSITY`): domain, picture and transfer ran with it and passed.
