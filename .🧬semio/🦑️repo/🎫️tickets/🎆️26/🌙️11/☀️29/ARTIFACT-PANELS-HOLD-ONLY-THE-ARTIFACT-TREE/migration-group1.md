# Migration group1: bim, cad, lowpoly, fem, energy, puzzle, block

Rule applied: a verb became a command when its handler reads nothing from one window (no window id, window config, window transient, camera, pointer or canvas coordinates) and its kind is Mutation or Shell; a view verb became a command only when it switches what every window shows. Everything else stayed an action. No verb with `with_staging` exists in these plugins.

Categories used: `document` (whole-artifact edits, examples, analysis), `transfer` (import, export, load), `settings` (artifact-wide run configuration), `appearance` (artifact-wide recolour).

Builder note: `EditorBuilder` (surface-builders) forwards `command`, `app_command` and `command_args` but not `mutation_command`, `view_command` or `shell_command`; the plugins therefore declare `.app_command(id, label, category, ActionKind::X)` (same effect) and `.command(CommandDefinition ..)`.

## Moved to commands

| Plugin | Verbs moved |
|---|---|
| bim editor | createEntity, deleteSelection, renameEntity, setField, editFamily, editSchedule, setOverride, flipWalls, attachWalls, storeyUp, storeyDown, splitWall, setProperty, removeProperty, setClassification, removeClassification, applyTemplate, editTemplate, editClassification, placeElements, raiseIssue, applyConditions, clearConditions, analyseModel (document); exportModel, exportSheets (transfer) |
| bim viewer | none |
| cad editor | patchObject, patchSelection, deleteObject, duplicateObject, addNode, renameNode, translateSelection, rotateSelection, scaleSelection, applyTransformation, patchCadPlayReference, setReferenceHidden, setReferenceLocked, setActiveExample (document); saveInPlay, loadRawRequest (transfer) |
| lowpoly editor | addPrimitive, patchObject, extrude, inset, bevel, loopCut, subdivide, triangulate, mirror, decimate, flipFaces, merge, dissolve, snap, toggleSmooth, unwrapActive, markUvSeam, clearSeam, translateSelection, rotateSelection, scaleSelection, addPaintLayer, deleteSelection, duplicateObject (document); importSnapshotJson, replaceSnapshotJson, exportMesh, loadMeshRequest, importMeshFile (transfer) |
| fem 3d editor | addNode, addBar, addFrame, addMaterial, addSection, addSupport, addNodalLoad, addMemberUdl, addAreaLoad, addSolid, addLoadCase, addCombination, setSelfWeight, setAnalysisSettings, removeSelection, patchNode, patchElement, patchMaterial, patchSection, patchSupport, patchSolid, patchLoad, patchLoadCase, patchCombination, setActiveExample (document) |
| fem 2d editor | addNode, addBar, addBeam, addMaterial, addSection, addSupport, addNodalLoad, addMemberUdl, addAreaLoad, addRegion, addLoadCase, addCombination, setSelfWeight, setAnalysisSettings, removeSelection, patchNode, patchElement, patchMaterial, patchSection, patchSupport, patchRegion, patchLoad, patchLoadCase, patchCombination, setActiveExample (document) |
| energy editor | every inspector verb (set-*-property, set-site, set-thermostat-setpoints, delete-zone, delete-surface, weather-file select/clear), every schema-derived native mutation form, create-zone, rename-zone, create-surface, assign-surface-construction, set-run-period, setActiveExample (document); set-simulation-settings (settings); set-result-field (appearance) |
| puzzle 3d editor | setActiveExample, openAddObjectDialog, addObjectKind, deleteSelection, duplicateSelection, setSelectionFlag, setSelectionHidden, setSelectionLocked, patchInspector, createAttraction, deleteAttraction, addTargetVolume, deleteTargetVolume, setTargetVolumeFlag, addBrushObject, acceptSuggestion, translateSelection, rotateSelection, scaleSelection, worldRelocate, relocateTargetVolume (document); exportSnapshot, importSnapshot, openImportSnapshot (transfer) |
| puzzle 2d editor | addNode, openAddNodeDialog, forceLayout, setActiveExample, deleteSelection, duplicateSelection, translateSelection, rotateSelection, scaleSelection, createEdge, deleteEdge, proximityConnect, setSelectionFlag, setSelectionHidden, setSelectionLocked, patchInspectorNodes, applyBoardEvents, acceptSuggestion, addTargetRegion, deleteTargetRegion, setTargetRegionFlag, setTargetRegionHidden, setTargetRegionLocked, relocateTargetRegion, reorganize, redrawHandles (document); exportSnapshot, openImportSnapshot, importSnapshot (transfer) |
| puzzle 5d editor | setActiveExample, addNode, openAddPartDialog, addPartKind, addBrushPart, deleteSelection, duplicateSelection, setSelectionFlag, setSelectionHidden, setSelectionLocked, patchPart, patchGrip, patchFastener, createFastener, deleteFastener, retargetFastener, editFastener, proximityConnect, translateSelection, rotateSelection, scaleSelection, worldRelocate, addTargetVolume, deleteTargetVolume, setTargetVolumeFlag, setTargetVolumeHidden, setTargetVolumeLocked, relocateTargetVolume, applyBoardEvents, acceptSuggestion (document); exportSnapshot, openImportSnapshot, importSnapshot (transfer) |
| block 3d editor | patchObjectKind, addRepresentation, removeRepresentation, addVortexKind, removeVortexKind, addVortex, removeVortex, patchRepresentation, setActiveExample, edit (document) |
| block 5d editor | patchPartKind, addGripKind, removeGripKind, addGrip, removeGrip, setActiveExample, edit (document) |
| block 2d editor | patchNodeKind, addHandleKind, removeHandleKind, addHandle, removeHandle, addCompatibilityRule, removeCompatibilityRule, setActiveExample, edit (document) |

Window action lists edited: lowpoly `LOWPOLY_MAIN_ACTIONS` and `LOWPOLY_UV_ACTIONS` now hold only paintFill and fillBucket; puzzle 5d `window_kind_action_refs` lost translate/rotate/scale/worldRelocate (3D) and applyBoardEvents (board); energy structure window lost assign-surface-construction.

## Kept as actions

| Plugin | Verbs kept | Reason |
|---|---|---|
| bim | setCamera, setView, viewClash, restoreViewpoint, captureViewpoint, createView, placeGridColumns, canvas* and world pointer verbs, cursor*, gesture*, engagementInput/Submit, arm* utilities, placeComponent, openFamily, searchFamilies, exportScheduleCsv, selectFindings, searchClassification; viewer setCamera, setProjection, setProjectionParameter, setStoreyVisible, setPlanStorey | window config or transient, pointer input, active utility, engagement, selection (interaction); createView writes window config; placeGridColumns falls back to the plan window's active storey; exportScheduleCsv defaults to the addressed schedule window; captureViewpoint reads the addressed 3D window |
| cad | addObject, importCadFile, saveSelected, saveCurrent (target pane from the window), setCamera, setProjection(Param), sun verbs (window config), setDislocateOption, node and reference selection, referenceHover, engagement*, worldPointerDown/Move | read the addressed pane or window config, or are selection, hover, engagement and canvas input |
| lowpoly | paintFill, fillBucket, paintAt, paintStroke, paintSample, canvasPointerDown/Move/Up, setCamera, toggleSun, setSunAzimuth/Elevation/Intensity, toggleShowEdges, setActiveObject, setActivePaintLayer, setUtilityParam, engagementInput/Submit | canvas gestures (uv/xy coordinates), camera and model-window presentation, active utility and selection-like state |
| fem 3d and 2d | translateSelection, rotateSelection, scaleSelection, setTransformGumballFlag (gumball transaction in the window transient and per-window flags), setCamera, setResultDisplay, setResultAnimation, resultAnimationTick, focusEntity, canvasPointerDown/Move/Up (2d) | window transient, window config, camera, pointer |
| energy | set-node, set-cell (kit window actions), setCamera | window-owned kit rows and camera |
| puzzle (all) | focusSelection, selectSameKind(Selection), camera, projection, sun, lod, grid, voxel, chunk, proximity radius, selectable kind, brush/vortex/handle suggestion and weight verbs, setTransformGumballFlag, engagement*, worldPointerDown, canvasPointerDown | view presentation, selection, camera, hover and engagement input |
| block 3d | setActiveRepresentation, setWindowRepresentations, toggleWindowRepresentation, setWindowArrangement, setWindowSpacing, setBrushVortexKind, setBrushRadius, setBrushFlip, worldSurfaceHover/Leave/Place, setCamera | per-window config (window id), brush and pointer input |

## Tests changed

- bim editor unit: creation-verb args test and command-row roster test read actions and commands; asserts no id is both.
- cad rendered-scene-and-manifest: palette visibility laws read commands.
- lowpoly editor unit (export policy), lowpoly model-window unit (window scoping law rewritten: mesh ops are commands, paint gestures stay window actions).
- fem 3d editor unit (retained tools, German labels, action-args law, combination terms, example options, example declared-as-operation) and fem 3d/2d set-active-example tests; fem 2d unit (declared roster, retained tools).
- energy editor unit: ownership laws rewritten to command laws (inspector, app-level roster, chords), definition and vocabulary laws, dispatch laws, simulation window tests.
- puzzle 3d tests context (`dispatchable_actions`, new `dispatchable_command_rows`), roster law (`action_declarations`), category laws for the file menu (`file` became `transfer`) in both copies (`unit` and `budgets`); puzzle 5d `declared_actions` plus window-scope law rewritten; puzzle 2d declared roster law.
- block 3d and 2d retained-roster laws read commands.

## Test results

See "Run" below; filled after the batched run.

## Not done or open

- Framework gaps that block definitions of these plugins (not in scope, so not touched): `try_build_definition` resolves keybindings, dialog `submit_action`/`cancel_action`/choices, introduction interactions and tutorial events only against declared actions, so `.keybinding("delete", "deleteSelection")` (bim, lowpoly, puzzle), the puzzle add-object dialogs (`addObjectKind`, `addPartKind`, `addNode`) and the puzzle 3d introduction interaction on `addObjectKind` are refused until the validator also accepts command ids. `EditorBuilder` also lacks `mutation_command`, `view_command`, `shell_command`.
- Ledgers named in the recipe (`declared-verb-verdicts.json`, `program-matrix.json`, agent fixtures) are framework files and untouched; the plugin law `assert_declared_verbs_honour_their_declarations` (fem 3d and 2d) probes declared verbs and may need its probe set to include commands.
- Puzzle 5d keeps the now unused `reference()` helper modules of the migrated window actions (`world3d::actions::*`, `board2d::actions::apply_board_events`) because the mirror and package layout re-exports them.
- Panels were not edited.
