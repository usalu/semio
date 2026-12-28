# Compile fixes made in the frozen copy `~/.l/raster/check`

| Time | File | Error | Fix |
|---|---|---|---|
| 17:47 | ✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🔨️modules/🏠️host/🧰️owned/🔲️pixel-compute/🦀️.rs | E0061/E0599 finished_phase old signature (2 sites) | whole file from ~/.l/l2n/resolved (a5124e75a1a686cb5) |

## Raster fixes in `~/.l/raster/check` (a5124e75a1a686cb5, 17:52)

All under `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster` (E = `🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor`, C = E/`🎮️commands`). Static checks only (rustfmt parse, duplicate-name, match-arm and array-length scans); no cargo.

- `🔨️modules/🏠️host/🧰️owned/🔲️pixel-compute/🦀️.rs`: `operation_with_points` gets `self.chunk` as `first` (E0061).
- `C/🦀️.rs`: magic erase stays in the root command crate as on live (l2n also re-exported it from the paint crate: bound twice); layer-style commands come from the paint crate only (commands-3 re-exported the older two-effect set: bound twice).
- `C/🎨️paint-commands/🦀️.rs`: the second mount of magic erase is removed (E0432 `super::paint_stroke`).
- `C/🪜️commands-3/🦀️.rs`: the layer-style mount is removed; the crate keeps the opaque selection.
- `C/🚫️paint-refusal/🦀️.rs`: notice table length 27 (E0308).
- `C/🖌️set-paint-tool/🦀️.rs`: second `magicContiguous` arm removed (unreachable).
- `E/🎭️modes/✏️edit/🛠️tools/🦀️.rs`: one `paintMagicEraser` arm, `fill::measure(config, labels, false, false)` plus `paint_tools::magic_eraser` (E0061).
- `E/🎭️modes/✏️edit/🛠️tools/🪣️bucket/🦀️.rs`: the wand's contiguous switch only under `wand`, so the magic eraser shows one contiguity control.
| 20:05 | ✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖥️app/🦀️.rs | plugin-assembly.cancellation-proof at describe: magicErase declared by both the bounded retained list and the resumable pixel-edit factory | removed it from the bounded list (in check and live) |
| 20:10 | 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️testing/🧪️artifact-app-laws/🦀️.rs | E0432 re-export of arm_host_worker_turns/host_worker_turns_armed/HostWorkerTurnsGuard, which the fixture module does not define (only ~/.l/l2n/result has them) | dropped the three names (no users) in check and live; test-only crate |

## testing-laws test support (plugin area)
- Restored in `🧪️testing/🧪️artifact-app-laws` (live and check copy): `HostWorkerTurnsGuard`, `arm_host_worker_turns`, `host_worker_turns_armed`, definitions and re-export. The registered-app settlement calls `host_worker_turns_armed`; the raster `🧮️import-turns` and `🔁️import-rebase` laws call `arm_host_worker_turns`. The merge had dropped the definitions because the reconstructed base already held them. Both edited files parse; not compiled.
- Scanned the plugin framework and raster sources for imports, `#[path]` files, `artifact_app_laws::` calls and l2n definitions that are used but no longer defined: no further gap. A by-name scan cannot see changed signatures or missing methods; only a compile of the test targets can.
- Not wired, never was (also not in the l2n result): `🌱️value/♻️retirement/🧪️tests/🧮️plain-elements/🦀️.rs`. It names `crate::value::observe_retirement_allocations`, which the retirement crate root does not have, so it needs its module and that path before it can run.
| 20:4x | ✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🔭️view/📇️contracts/🦀️.rs | describe: app-owned factory lacks an exact nonempty per-tool publication-lane contract (importCubeFile had Config+HostOnly; HostOnly must be alone) | lanes: Config only (its effect is a DispatchAction, its own publication) — live, check, rebuilt tree |

## Half-delivered mesh preview receipt (`🖱️ui/🎯️targets/🧊️wgpu/🎟️prepared/📤️staging`), 2026-12-27
`PreparedMeshPreviewFrameMarker` was re-exported but defined nowhere, and more that its users call was missing with it. Written in live and in the check copy (`🧾️mesh-preview-receipt.rs`; parses, not compiled):
- `PreparedMeshPreviewFrameMarker` (`new_funded`, `identity` only while sealed, valid and not withdrawn, `close_step`);
- identity `key`, `version`, `base_key`, `is_preview_key` with the alias rules of the fixture (they replace `gesture`, `sample`, `base`, which nothing called);
- receipt `presented`, `cancel`, `fork_demand`, `fork_funded`, `frame_observer_demand`; acknowledger `is_cancelled`, `acknowledge_presented`;
- presenter handles are counted: only the last one going invalidates an unsealed preview, so a retired page fork no longer would;
- live only: `acknowledge` answers `PreparedMeshPreviewAcknowledgement`, which live's draw code matches on (the check copy's draw code still takes a `bool`). The staging and world-model tests follow.
- check copy only: status `Invalid { next_page }` and the `HandoffState` enum, as its tests and draw code expect.
- Law `preview_frame_markers_name_only_presentable_previews` with `frameMarkers` rows in `🧾️mesh-preview-receipt.json`.
Not looked at: whether the draw, world and renderer crates that use this compile otherwise. The delivery set them down at 18:27 without this file's counterpart, so more may be missing there.

## Merge duplicates of the third kind (check, live, second), 2026-12-27
- One real duplicate: the Inspection operations section had two `select-opaque` rows (every pixel or masked layer: `DuplicateSiblingKey`). Kept the row beside all, none and invert, labelled as the `selectOpaquePixels` command (`select_opaque`); removed the one in the refinement list and its now unused label `selection_opaque`.
- Looked at and left: `cropCanvas` and the `transformCrop` tool share the word Crop (a command and a tool); other equal English labels name different things (layer outline and shape stroke, anchor and alignment, blend mode and slider); mask switches appear in the Masks panel and in Inspection, which are two panels. No duplicate chord, match arm, integer code, list entry or map key.
- `raster-assembly-check.py` now refuses two rows of one panel section builder under one key (shown to fire on the unfixed list).
- Law `no_panel_holds_two_rows_under_one_key_for_any_layer_kind` (`📌️panels/🧪️tests/🔑️sibling-keys`, fixture `🔣️layer-kinds.json`): every panel for each layer kind, masked and with content, both paint targets. Parses, not compiled. Tool options and dialogs are not in it.

## UI capacity crash on rectangle selection (check, live, second; parses, not compiled)
- Cause: `ui_node_list` holds 32 rows; "operations" had 30 rows plus 4 stroke rows with a selection. Fully styled layer effects had 33.
- Fix: inspection split into tabs Inspection, Arrange, Selection, Filters, Colors; layer effects into 4 sections; image tab guides section.
- Framework: a view that fails to assemble shows a localized notice and logs `view.refused <body>` (`refused_view_tree`, `refuse_view`); a tree over 128 records is refused the same way.
- Laws: `📌️panels/🧪️tests/📏️capacity` (10 % headroom, prints peaks with `--nocapture`), `🪟️window/🧪️tests/🩹️refused-view`. Selection tests, sibling-key law and fixtures follow the tabs.
- Replay scripts: `capacity-*.py` (already applied).
- Panel test run (4 failures, 21 pass), fixed in tests only: unretired adjustment param maps; stale resize/crop rows in `operations.json`; loops now drain the UI value retirement queue between trees. Not rerun yet.

## Cancelled import ends the guest (`plugin.internal.prior-outcome`) — partly fixed (check, live, second; parses, not compiled)
- Done: a live cleanup fault is logged with its reading and the lane reset instead of failing the turn (`runtime_live_cleanup_take_fault`, law `🔁️cleanup-turns/🧪️tests/🩹️live-fault`).
- Open: which owner refuses (full console line asked from a550e0532e97007b8); its retirement and slot release; the 256/1600 every-turn cancel laws with the bare identity. Existing law `raster_import_cancelled_at_every_stage_never_blocks_the_next_command` uses fixture identity, the emblem image and sampled turns, and does not drive the runtime's live cleanup lane.
- Cause (from `🗑️generated/full-gate.log`, not reproduced): `history.operation.preparation-exceeds-grant`. History replay lent its one-item producer the turn's whole item grant; a batch of more than one item is refused, every retry too, until the guest died on the next `patchLayers`. Fix: `ArtifactStoreOneItemGrant::one_item` at `ArtifactReplayPreparationTask::step`.
- Bound: a maintenance unit failing 3 times in a row is set aside once and logged (`🥊️strikes`); the live lane logs each cause once per instance. Its memory stays allocated.
- Law: `an_import_cancelled_at_every_turn_leaves_a_session_that_imports_and_edits` (256 and 1600 px), in `🔁️import-rebase`.

## editor-documents-tests, 7 of 17 failing (`🗑️generated/documents.log`); fixed in check, live, second; not rerun
- Product: a layer stack was bounded by one 4 KiB field page (`preflight-layer-vector-allocation-capacity`), so a document held about five layers. Now `RASTER_LAYER_STACK_BYTES` (1 MiB); law `forty_layers_are_added_one_by_one`. Explains the strict-JSON and collaborator failures.
- Outdated law: undo address carried the runtime instance number as `app_id`; the route requires the app id (`manifest_command_kind`, and `settle_history_verb` sends it). The refusal was correct; nothing wrong could be restored. Three failures.
- Product: a spent turn faulted and discarded the archive load instead of deferring selection (`poll_document_archive_load`). Outdated part of the same law: selection borrows the turn's Work, not the handed identity.
- Not touched: the three-photos expectation (image budget; a5124e75a1a686cb5).
