# 🧾 Report: every editor kind through the semio MCP server

## State (2026-12-23 12:40)
- **0 of 100 editor kinds are fully proven.** `s.note.note` ran completely (table below); editing works live, history verbs, long-document calls, selection and camera do not yet.
- `s.stdio.avi` passed 19 checks before edits worked; the stdio-media model is being rebuilt with the fixed guest.
- Sample of six very different plugins (draw, block, flow, forms, wfc, cad) and stdio-media: the queued `sample-wave.sh` was stopped before it built anything, so that all models come from the verified set 1 of the gateway and guest changes. Restart: `sh sample-wave.sh` and `sh sample-live.sh`.
- The full wave waits for the coordinator's signal (`model-wave.sh`, no longer waiting for batch2.out).
- Harness: new `durability` and `durability-end` checks, listed first: after a timed-out call, after a gateway restart, and after a restart during a call, the reopened document must have exactly the last acknowledged content and history. Dry run only so far.

## Earlier live results (before edits worked)
| kind | ui-state | ui-command | ui-surface | context | conversation | job | capabilities | create | open | snapshot | document-json | document-dsl | schema | config | windowConfigs | children | conflicts | draft | windows |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| s.note.note | pass | pass | pass | pass | pass | pass | pass | pass | pass | pass | pass | pass | pass | pass | pass | pass | pass | pass | pass |
| s.stdio.avi | pass | pass | pass | pass | pass | pass | pass | pass | pass | pass | pass | pass | pass | pass | pass | pass | pass | pass | pass |

Not yet run to an end for either kind: selection, camera, action, action-cancel, subscription, transaction, undo-token, history-get, undo, redo, checkpoint, alternative, checkout, history-filter, revert, restore, conflict-resolve, inferences, inference-job, export, import, validate, reopen, actions, typed. Those runs were stopped: each edit hit the 60 s command budget.

## What fails: edits
Measured with `turn-cost.mjs` on s.note.note (optimised gateway):
- first `artifact_state` (loads the document): 44 s, 52 command turns, 57 poll turns, about 0.8 s per poll turn;
- second `artifact_state`: 2.8 s, 9 turns;
- `action_prepare`: `BUDGET_EXCEEDED` after 60 s and 106 to 111 command turns (about two document loads); `action_invoke` is never reached.
- Debug gateway: 105 s for the first `artifact_state` (60 poll turns, 1.75 s each), `action_prepare` also over budget after 68 turns.
- The cost per turn is constant, not quadratic: a load turn runs about 51 million guest instructions (3.9 million once idle). Sampled: about 60 % of the busy thread is the wasm interpreter, about 30 % decoding the turn result. The coordinator's performance agent found about 90 % of guest instructions in the live-cleanup pump.

## Harness (`all-editors.mjs`)
- Covers state, config, windows, selection, camera, every agent action, history (undo, redo, checkpoint, alternative, checkout, revert, restore, filter), conflicts, inferences, export and import, transactions, subscriptions.
- A failed precondition is `fail`, not `n/a`. A call ended by `BUDGET_EXCEEDED` makes the check `budget` and one that waits for a human makes it `approval`, both counted apart (the harness never approves); after three such actions in a row the rest of the sweep is recorded as not tried.
- Every check records its seconds and each call with its seconds; `table.md` lists median and longest time per tool.
- Dry run against the live tool schema: every call fits. The build copy's `HistoryApplyInput` has no `idempotencyKey`, which the harness now sends: copy that schema into the copy between builds before judging history checks.

## Fixes made for the live route
- `ui_command` arguments are read from the catalog field `arguments` (harness).
- `patchFlowWidgets.field` published a pick list although the command also reads `param:<type>:<name>`, `function` and `port:…`; it is now a pattern, with a fixture and a test (live only, not compiled). Other editors: no second case found (draw, note, dag, trinity, block checked).
- din16798 `mut-zones` manifest had lost a dependency; `model-window-world` test dependency added (bim).
- Build tooling: `native-models.mjs` resolves a live module with a missing import from the copy, keeps a component until its model verifies (`test-packing.sh`), builds in two steps, prunes only plugin-owned units.

## Model build estimate (46 remaining)
Unit graphs of all 48 plugins: 6,946 distinct units; after `puzzle` most plugins add 10 to 370 (`remodel`, `norm-energy` over 800). The link step is 4 to 10 min per plugin; all 46 are about 7 to 8 hours of build time, plus queue waits.

## Not verified
- Every check listed above as not run, on every kind.
- Plugin check round 11 and `check-bim` (round 14) are queued, no result yet; bim has never been type-checked.

## Catalog declarations (check of the `semio_os_mcp_capabilities` failures against source)
The three failing tests (`gateway-rest.log`) audit the committed descriptors, which are stale. Checked against source:

Changed in source (live and build copy, not compiled yet):
- stdio `snapshot_edit_commands`: `removeSnapshotValue` and `replaceSnapshotSource` are declared destructive.
- raster: `exportPng` and `exportJpeg` declared destructive (the copy already had `exportPng`); `importPngFile` described (en, de).
- draw: `importImage` described (en, de).
- process3d (also the demonstrator's process app): `dropStep` is `Input` audience; agents have `moveStep` (order) and `updateStep` (input piece).

Already right in source, only the descriptor is stale: stdio-pdf page verbs (destructive and described), xlsx `remove-worksheet`, table row/column removal, gis, bim exports and arm verbs, forms `updateForm`, draw and space deletions, playbook `exportPreviewGlb`, energy, norm (`removeItem`, `deleteEntities`, viewport verbs; keyboard, touch and handle routes are `Input`), png paint verbs, wfc (`clear-pins` is no longer declared).

Open disagreement, not resolved in either direction: `effective_policy` (catalog audit) already makes every `delete`/`remove`/`clear`/`replace`/`reset` mutation destructive with approval at run time, whatever the source declares, and the test demands the declaration. `contract.md` asks for human approval only for conflict discard, plugin uninstall or quarantine and whole-document replacement. So an agent is asked to approve undoable single removals today. Declaring the flag changed no behaviour; the run-time rule stays as it is (coordinator, 2026-12-23): loosening a gate is the user's decision. The numbers are below.

## Verbs that need a human approval (for the user's decision)

Counted over the committed descriptors of the 100 editor kinds (stale until the builds refresh them) with the run-time rule of `effective_policy`; one verb counts once per kind. **777 of 7287 agent verbs need approval, in 100 of 100 kinds. 378 of them are undoable edits.**

| class | verb occurrences | distinct verbs | of them matched by the delete/remove/clear/replace/reset names |
| --- | --- | --- | --- |
| undoable edit | 378 | 163 | 337 |
| whole-document replacement | 205 | 8 | 90 |
| outside history (shell or view) | 157 | 5 | 3 |
| writes a user file | 37 | 29 | 0 |

Undoable edits, verb (number of kinds): `removeSnapshotValue` (37), `deleteSelection` (16), `deleteEntities` (15), `removeItem` (15), `reorganize` (6), `textEdit` (6), `removeStep` (5), `cut-frames` (4), `delete-rule` (3), `delete-tile` (3), `edit` (3), `importSnapshot` (3), `remove-column` (3), `remove-row` (3), `removeGeneration` (3), `removeWidget` (3), `delete-slot` (2), `deleteLayer` (2), `deleteTargetVolume` (2), `deleteTile` (2), `importSnapshotJson` (2), `removeBlock` (2), `removeSelection` (2), `ClearFenestrationGlazingConstruction` (1), `DeleteAirLoop` (1), `DeleteAnnualSchedule` (1), `DeleteBattery` (1), `DeleteConstantSchedule` (1), `DeleteConstruction` (1), `DeleteDailySchedule` (1), `DeleteDaylightZone` (1), `DeleteElectricalLoadCenter` (1), `DeleteEquipmentGain` (1), `DeleteFault` (1), `DeleteFenestration` (1), `DeleteHumidistat` (1), `DeleteIdealLoadsSystem` (1), `DeleteInfiltration` (1), `DeleteLightingGain` (1), `DeleteMaterial` (1), `DeleteMechanicalVentilation` (1), `DeleteOutdoorAirSystem` (1), `DeletePeopleGain` (1), `DeletePlantLoop` (1), `DeletePvSystem` (1), `DeleteRefrigerationSystem` (1), `DeleteRoomAirModelAssignment` (1), `DeleteSetpointManager` (1), `DeleteShadingSurface` (1), `DeleteShwSystem` (1), `DeleteSizingObject` (1), `DeleteSolarThermalSystem` (1), `DeleteSpace` (1), `DeleteSpaceList` (1), `DeleteSurface` (1), `DeleteThermalEnclosure` (1), `DeleteThermostat` (1), `DeleteTimeSeriesSchedule` (1), `DeleteWaterSystem` (1), `DeleteWeeklySchedule` (1), `DeleteZone` (1), `DeleteZoneEquipment` (1), `RemoveAirLoopTerminalZone` (1), `RemoveAnnualScheduleHoliday` (1), `RemoveAnnualScheduleRule` (1), `RemoveConstructionLayer` (1), `RemoveElectricalLoadCenterBattery` (1), `RemoveElectricalLoadCenterPv` (1), `RemoveOutputVariable` (1), `RemovePlantLoopEquipment` (1), `RemoveSpaceListMember` (1), `RemoveThermalEnclosureZone` (1), `ReplaceAirflowNetwork` (1), `ReplaceDailyScheduleHourlyValues` (1), `ReplaceFenestrationVertices` (1), `ReplaceSetpointManagerKind` (1), `ReplaceShadingSurfaceVertices` (1), `ReplaceSurfaceVertices` (1), `ReplaceTimeSeriesScheduleValues` (1), `changeSchema` (1), `clear-pins` (1), `clear-weather-file` (1), `clearConditions` (1), `clearDense` (1), `clearElevationSource` (1), `clearGeoProducts` (1), `clearMeshResult` (1), `clearOverlays` (1), `clearPageDrawing` (1), `clearResult` (1), `clearSeam` (1), `clearSparse` (1), `clearTiles` (1), `clearTracks` (1), `curationRemove` (1), `delete` (1), `delete-surface` (1), `delete-zone` (1), `deleteArtifact` (1), `deleteAttraction` (1), `deleteBlock` (1), `deleteEdge` (1), `deleteFastener` (1), `deleteFeature` (1), `deleteObject` (1), `deleteRule` (1), `deleteTargetRegion` (1), `deleteVirtualFileSystemNode` (1), `discardResponse` (1), `forceLayout` (1), `importProgram` (1), `importRegistersCsv` (1), `importSvg` (1), `openDocument` (1), `pin-preview` (1), `pin-solution` (1), `remove-embedded-file` (1), `remove-named-destination` (1), `remove-page` (1), `remove-palette-color` (1), `remove-worksheet` (1), `removeAppInstance` (1), `removeClassification` (1), `removeCompatibilityRule` (1), `removeElement` (1), `removeGcp` (1), `removeGrip` (1), `removeGripKind` (1), `removeHandle` (1), `removeHandleKind` (1), `removeNode` (1), `removeOverlayFeature` (1), `removeParameter` (1), `removeProperty` (1), `removeQuestionOption` (1), `removeRegisterItem` (1), `removeRepresentation` (1), `removeSelectedStep` (1), `removeStepAt` (1), `removeStream` (1), `removeVectorField` (1), `removeVortex` (1), `removeVortexKind` (1), `removeWorkshopMachine` (1), `reorganizeWorkflow` (1), `replace-image` (1), `replace-page` (1), `replace-page-pick` (1), `replace-page-text` (1), `replaceDocument` (1), `replaceSnapshotJson` (1), `resetGrid` (1), `resetPlaceholderMesh` (1), `resetRule` (1), `resetSnapshot` (1), `runQuery` (1), `seedGrid` (1), `setLhsJson` (1), `setRhsJson` (1), `setSource` (1), `setSpecJson` (1), `setStock` (1), `setText` (1).

"Undoable" is read from the declaration (a `mutation` verb that is not a whole-document load by name); no live undo has proven it.

## Description findings of stdio-pdf and norm, by family

- stdio-pdf, 91 verb names: all are declared with a description in source (window actions, view actions from the `descriptions` table, snapshot verbs).
- norm, 60 verb names: 22 are described in source; 36 are the tails of `norm.shortcut.*`, `norm.handle.*` and `norm.touch.*` routes, which are `Input` audience; `diagramSelect` and `diagramToggleTable` exist nowhere in source. All stale descriptors.

## Parse check

`rustfmt` parses the changed flow, draw, raster, stdio and process3d files without errors. That is not a type check.

## Stale-copy sync, repaired (2026-12-23)
The sync of live files into the build copy was wrong for two parts: live is built against framework APIs the copy does not have (step geometry: `write_wireframe`, `Brep::wire_edge_ids`; wfc: `set-solve` and diff trait signatures, `ArtifactDocumentPayload`, `settled_snapshot`, `NodeGraphEditRow::Author`). Both are back to their state before the sync, own earlier edits included (`apply-sync-repair.sh`, run between builds). Consequence: the newer live wfc edits of this ticket are not in the copy and stay uncompiled; they need the framework of live.
The other synced files (generation3d keybinding, bim viewer fixture, din16798 `mut-zones` manifest) use nothing the copy lacks. `metadata-check` could not judge plugin crates here (2 of 69 wfc crates check in either state, for lack of artifacts); only the errors new with the sync were read.

## Live run of `s.note.note` (2026-12-23 about 11:30 to 12:30)

Gateway `gateway-live` of 10:41, note model of 11:16. **29 pass, 12 fail, 1 over budget, 2 not applicable** of 44 checks. The `durability` checks were added afterwards and have not run.

| check | result | seconds | note |
| --- | --- | --- | --- |
| ui-state | pass | 0.53 |  |
| ui-command | pass | 0.129 |  |
| ui-surface | pass | 0.094 |  |
| context | pass | 0.037 |  |
| conversation | pass | 0.023 |  |
| job | pass | 0.048 |  |
| capabilities | pass | 0.022 |  |
| create | pass | 6.413 |  |
| open | pass | 0.24 |  |
| snapshot | pass | 42.111 |  |
| document-json | pass | 14.242 |  |
| document-dsl | pass | 0 |  |
| schema | pass | 0 |  |
| config | pass | 0 |  |
| windowConfigs | pass | 0 |  |
| children | pass | 0 |  |
| conflicts | pass | 0 |  |
| draft | pass | 10.171 |  |
| windows | pass | 0.212 |  |
| action | pass | 19.352 |  |
| selection | fail | 12.647 | gateway: a framework verb was routed as a plugin capability (fixed in source, needs a new gateway) |
| camera | fail | 22.342 | gateway: a declared view verb went the `action_invoke` route (fixed in source, needs a new gateway) |
| action-cancel | pass | 89.75 |  |
| transaction | pass | 15.124 |  |
| undo-token | pass | 14.662 |  |
| subscription | pass | 13.485 |  |
| history-get | pass | 4.702 |  |
| undo | fail | 13.965 | history verbs: gateway never runs spawned jobs (reliability agent) |
| redo | fail | 0 | follows undo |
| checkpoint | fail | 10.513 | spawned jobs (reliability agent) |
| alternative | fail | 14.314 | spawned jobs (reliability agent) |
| checkout | fail | 2.193 | follows checkpoint |
| history-filter | fail | 62.421 | history verb, INTERNAL (reliability agent) |
| revert | fail | 302.036 | timed out: calls get slower with every edit |
| restore | fail | 302.8 | timed out: calls get slower with every edit |
| conflict-resolve | pass | 0.507 |  |
| inferences | n/a | 0.19 | the kind declares none |
| inference-job | n/a | 0.033 | the kind declares none |
| export | budget | 175.452 | over budget: same slowness |
| import | fail | 302.031 | timed out: same slowness |
| validate | pass | 12.092 |  |
| reopen | pass | 577.976 |  |
| actions | fail | 1688.602 | moveBlock: guest refuses a command that emits nothing (`original preview terminal outcome is absent`; runtime agent). deleteBlock, duplicateBlock, patchBlocks, loadDocumentJson, nudgeSelection: timed out (slowness) |
| typed | pass | 0 |  |

### Seconds per tool call in that run

| tool | calls | median | longest |
| --- | --- | --- | --- |
| action_cancel | 1 | 0.026 | 0.026 |
| action_invoke | 13 | 5.547 | 9.349 |
| action_prepare | 25 | 9.086 | 302.055 |
| artifact_create | 1 | 6.413 | 6.413 |
| artifact_export | 1 | 175.452 | 175.452 |
| artifact_open | 3 | 0.271 | 0.371 |
| artifact_snapshot | 6 | 42.11 | 290.565 |
| artifact_state | 6 | 13.957 | 302.031 |
| artifact_validate | 1 | 12.092 | 12.092 |
| capabilities_describe | 43 | 0.016 | 0.75 |
| capabilities_search | 1 | 0.022 | 0.022 |
| conflict_resolve | 1 | 0.504 | 0.504 |
| context_resolve | 1 | 0.037 | 0.037 |
| conversation_reply | 1 | 0.023 | 0.023 |
| history_apply | 4 | 8.249 | 62.42 |
| history_get | 10 | 2.712 | 302.799 |
| history_redo | 1 | 2.474 | 2.474 |
| history_undo | 1 | 1.043 | 1.043 |
| inference_list | 2 | 0.19 | 0.19 |
| job_cancel | 1 | 0.026 | 0.026 |
| job_get | 1 | 0.021 | 0.021 |
| transaction_begin | 2 | 0.022 | 0.022 |
| transaction_commit | 1 | 2.154 | 2.154 |
| transaction_rollback | 1 | 0.021 | 0.021 |
| ui_command | 1 | 0.039 | 0.039 |
| ui_dialog_open | 1 | 0.034 | 0.034 |
| ui_focus | 1 | 0.029 | 0.029 |
| ui_reveal | 1 | 0.031 | 0.031 |
| ui_state | 2 | 0.53 | 0.53 |
| view_apply | 3 | 0.237 | 12.429 |
| view_get | 3 | 9.912 | 10.171 |

## Rerun of `s.note.note` on the 12:24 gateway (selection, camera, history; about 13:30)
| check | result | seconds | cause |
| --- | --- | --- | --- |
| action, history-get | pass | | |
| selection | fail | | wrong target id in the old check: the guest drops a raw block id and keeps `note-play-block:<blockId>` (gateway agent, verified on `gateway-rel1`); not a lost session state as first reported. The check now picks a `selectAll`-listed id; not rerun. A dropped pick answers `NOT_FOUND` in the gateway agent's next set, not compiled |
| camera | budget | 75 | `AppCommand seq 416 reached its wall budget` (slowness) |
| undo, checkpoint, alternative | fail | 4–6 | `spawned job: the guest could not run its framework.reserved.tool job … original host operation admission refused the guest producer` (gateway, reliability agent) |
| redo, checkout | fail | | follow undo and checkpoint |
| history-filter | fail | 52 | guest refuses its turn |
| revert | fail | | no history entry carries an `entrySeq` |
| restore | fail | | follows undo: nothing was withdrawn to bring back |

Both `view_apply` fixes of this ticket and of the gateway agent are one version in live and copy. A gate was added on top: a declared view or shell verb that runs in the view session now passes the same scope and approval check as a framework verb (it skipped it), with the law `every_verb_of_the_view_session_is_gated`. Not compiled.
The durability checks and the long checks wait for the next gateway.
