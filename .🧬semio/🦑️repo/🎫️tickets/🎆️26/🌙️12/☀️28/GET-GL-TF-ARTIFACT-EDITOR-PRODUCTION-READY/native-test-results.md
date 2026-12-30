# Native Rust tests of the glTF artifact

`G` = `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf`, `S` = `G/🏅️standards/🔖️2.0/🪆️subsets/♾️any`.

## Commands

- Compile check: `SEMIO_LANGUAGE=en repo fleet run cargo check --on=any --platform=darwin-arm64 --tests -- G`
- Run: `SEMIO_LANGUAGE=en repo fleet run test-file --on=<worker> --platform=darwin-arm64 --seconds=1800 -- <test file>`
- The fleet returns only the tail of the output, so a temporary test `aaa_temporary_panic_digest` in `S/✏️editor/📦️packages/🦀️rust/🦀️.rs` repeats every panic message last. Remove it before the ticket closes; it counts as one failure.
- No test ran on this machine (capacity gate, release build).

## Status (29 Dec, 01:12)

| Package (`--lib`) | Passed | Failed | State |
| --- | --- | --- | --- |
| gltf-editor | 133 | 8 (+ digest) | run 4, before the `Nodes` config fix and the persistence worker's receiver fix |
| gltf-ktx2 | 5 | 0 | run |
| gltf-draco | 5 | 0 | run |
| gltf-viewer | 38 | 1 | run 1: `panels::every_outliner_control_has_an_accessible_name` needed the UI arena admitted (test fixed, rerun pending); the three `lineage` tests pass |
| gltf (root), model, model-schema, model-snapshot, snapshot-root, diff-aggregate, examples | - | - | compile, not run |
| mutations (10 packages), inferences (15 packages) | - | - | compile, not run |

Fleet runs mostly fail before testing: no worker with headroom, stale worker sources (compile errors that do not exist locally), or the 1800 s budget.

## Editor failures in run 4

| Test | Message | Owner |
| --- | --- | --- |
| `quick::conflict_history_edits_end_to_end` | checksum mismatch in header at offset 20 | persistence worker (edited, needs rerun) |
| `opening_a_file_over_edits_is_undone_back_to_the_edits` | field set canonical child is absent | fixed (`Nodes`), needs rerun |
| `hidden_and_isolated_nodes_stay_the_same_through_structural_edits` | field set canonical child is absent | fixed (`Nodes`), needs rerun |
| `quick::history_edits_end_to_end` | original report requires its installed semantic and retirement issuers | open (rerun after persistence fix) |
| `original_native_receiver_reads_gltf_wire_scalars` | schema close lacks Source turn | open, raised in `🧰️framework/🔨️modules/🌱️value/🛬️decode` |
| `original_native_receiver_reads_tagged_cameras` | schema close lacks Source turn | open, same |
| `retained_import::file_work::archive_work_reports_real_progress_and_closes_before_its_original_source` | construction requires its original empty candidate | open, unshipped experimental module |
| `retained_import::wire_receive::original_gltf_wire_parses_and_drains_each_cancellation_prefix` | assertion `true == false` | open, unshipped experimental module |

## Product bugs fixed

| Where | Symptom |
| --- | --- |
| `S/👁️viewer/🧩️surface/🎚️config/🦀️.rs` (`field_set_mutations_text!`) | `Nodes` was missing: publishing it failed, so opening a file and cut after hide or isolate failed |
| `S/🧬️schema/🧬️mutations/💎️material/{🪩️change-metallic-roughness,🌘️change-occlusion-strength,✂️change-alpha-cutoff,🏔️change-normal-scale}/🧬️schema/🔣️.json` | undeclared widget `number`: history editing could not read the inputs |
| `…/🦴️skin/📝️change/🧬️schema/🔣️.json` | undeclared widget `list` |
| `…/🎛️sampler/📝️change/🧬️schema/🔣️.json` | `select` on integer enums is not supported; now numbers with `snaps` |
| `…/💎️material/🧵️change-texture/🧬️schema/🔣️.json` | slot options had no labels in either language |
| `🧰️framework/.../🧪️artifact-app-instance-laws/👯️paired-apps-history-and-convergence-laws/🦀️.rs` | handler law reported the framework's own `openArtifactFile`/`saveArtifactFile` as unhandled (test law, not product) |

## Tests changed

- sqlite snapshot tests: current codec helpers (`import_sqlite`, `export_sqlite`, `encode_native`, `decode_native`); drop a decode control before reading its flag.
- mutation contract and rename tests: `ColdMutationKind`.
- import command test: `bytes_of` takes the file name. Viewer faults test: type annotation.
- editor: the two `/transform` tests edit `/document/nodes/0/translation`; glTF has no `/transform` pointer (`the_transform_gesture_is_no_pointer_of_this_editor`).
- edit rules: a plain set needs an existing `name`, as the shared contract refuses absent keys.
- clipboard paste fixture: appended nodes are stored children first.
- editor app tests: commands dispatch by command address; UI arena admitted; `caller.finish()` added.
- new: `opening_a_file_over_edits_is_undone_back_to_the_edits`.
- `retained_import` (test only): compile fixes.

## Left

Rerun editor; rerun viewer, run the framework `config_following_edit` hook tests, and all packages listed as not run.
