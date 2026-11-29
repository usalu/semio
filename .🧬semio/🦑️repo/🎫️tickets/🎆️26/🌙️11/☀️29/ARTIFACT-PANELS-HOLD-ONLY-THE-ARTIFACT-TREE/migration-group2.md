# Migration group2: whole-artifact verbs become commands

Test status: NOT RUN. The one batched run was queued behind host capacity (557 s) and cancelled on the coordinator's instruction (cross-workspace batches fail; the coordinator's build-driver runs the builds). Every edit below is uncompiled and untested.

## Verbs moved to commands (category `document` unless noted)

| Plugin | Moved |
|---|---|
| flow | removeWidget, duplicateWidget, deleteSelection, disconnect, patchFlowWidgets, renameFlowWidget, setActiveExample |
| dag | removeNode, deleteSelection, connectMediaPorts, disconnect, renameDagNode, patchDagNodes, setActiveExample |
| procedural / generation2d | removeWidget, connectMediaPorts, reorganize, addGeneration, removeGeneration, renameGeneration, updateGenerationValues, selectGeneration (view command), setActiveExample |
| procedural / generation3d editor | setActiveExample, deleteSelection, removeWidget, patchFlowWidgets, setWidgetInput, reorganize, addGeneration, removeGeneration, renameGeneration, updateGenerationValues, selectGeneration (view command), importDocumentRequest and exportDocument (transfer), importDocument (transfer, not in palette) |
| procedural / generation3d viewer | setActiveExample (view command), exportDocument (transfer) |
| imperative | addStep, addStepAt, removeStep, removeStepAt, moveStep, moveStepAt, setStepParams, setStepParamsAt, setActiveExample, run (category `play`) |
| sequence | removeStep, deleteSelection, connectSteps, disconnectSteps, setStepParams, setStepCollapsed, setActiveExample, run and stop (`play`) |
| reasoning / wires | setActiveExample, addNode, addRelationship, deleteSelection |
| trinity / rewriting | addRuleClause, resetRule, setActiveExample, setParameter, patchNodes, setLhsJson, setRhsJson (not in palette), reorganize |
| trinity / jack | deleteSelection, patchNodes, setActiveExample, loadDocumentJson (not in palette), formatDocument |
| forms | addStep, addBlock, removeBlock, patchQuestions, patchQuestionOptions, addQuestionOption, removeQuestionOption, patchVectorField, addVectorField, removeVectorField, moveBlock, moveStep, removeStep, patchStep, updateForm, setActiveExample, setSpecJson, discardResponse, exportSnapshot and exportResponses (transfer) |
| process / process3d | setStock, setActiveExample, removeSelectedStep, setSnapshot, add/remove/updateWorkshopMachine, removeStep, moveStep, updateStep, setStepEnabled, patchInspector, exportModel and loadModelRequest (transfer), importModelFile (transfer) |

A new helper `internal_command` sits next to `internal_action` in the process3d kit.

## Deliberately kept as actions

- Canvas, drop and pointer gestures with coordinates or window input: addWidget (flow, generation2d, generation3d), addNode (dag), addStep (process3d, sequence), addStepToSlot, addStepDropped, moveStep (sequence), moveMediaNode, nodeGraphEdit, spotlightCommit, dropQuestionKind, dropStep, worldFaceDragEnd, translate/rotate/scaleSelection, canvas pointer and wheel verbs, worldPointer*, engagement*.
- Window config or transient: flow connectMediaPorts, reorganize, runExtensionAction and evaluate (read the main window config or id), sequence reorganize and setOrientation (window setting), forms submit and the try verbs (window transient), jack runQuery and loadExampleQuery (results window id).
- Camera, viewport, LOD, show mode, sun, cursor, grid and text input: nodeGraphViewport, setLodMode, setShowMode, generate, cycle*, setCamera, toggleSun and setSun*, setCursor and stepCursor*, setEvalOutputs, textEdit, textSelect.
- Mesh edits on the preview window selection: editMeshSelection and knifeMeshSelection (generation3d).
- None of the migrated verbs uses `with_staging`.

## Tests changed

- dag: the `every_declared_action_is_registered` law and the retained-tool Migrated law now cover commands.
- generation2d: the window-action law drops command ids from the emitted set.
- generation3d viewer: `every_declared_viewer_action_is_migrated` accepts commands.
- imperative: the window-scope law and the setActiveExample test read `commands`.
- sequence: the label test and the example test read `commands`.
- trinity rewriting: four laws read `commands` (reorganize, setActiveExample, resetRule, patchNodes).
- wires: the declared-verb law now probes the 4 remaining window actions, with no examples. The `⚖️declared-verb-examples.json` fixture is deleted.
- Window-kind `window_kind_action_refs` entries for moved ids are removed (generation2d, generation3d, jack formatDocument, sequence run/stop).

## Not done or at risk

- Nothing compiled or tested. `mutation_command`, `view_command` and `shell_command` may not yet be forwarded by `EditorBuilder` (the framework agent is adding them).
- flow declared-verb law: its pinned count of 28 verbs and its `⚖️declared-verb-examples.json` need updating. It also boots every probe with `setActiveExample`, which is now a command, and the probing source only looks at window actions.
- `🧮️program-matrix.json` `pluginVerbs` still pins command verbs for forms (addStep), imperative (addStep), reasoning (addNode) and trinity (patchNodes). The matrix needs command support.
- Not touched: the MCP conformance fixtures, the framework `declared-verb-verdicts` ledger, and the React and WGPU fixtures from the recipe.
- generation3d and process3d tests that read `window.actions` for moved ids (none found by grep) could still surface at build time.
