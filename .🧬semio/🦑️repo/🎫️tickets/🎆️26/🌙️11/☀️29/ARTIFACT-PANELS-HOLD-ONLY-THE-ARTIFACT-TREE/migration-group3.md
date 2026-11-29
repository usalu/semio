# Migration group3: draw, raster, note, layout, writer, mathematical, remodel, shooting, animate

Declarations were moved with `group3/migrate-declarations.py` (idempotent, per id and category) and then hand-checked. Rule used: a verb is a COMMAND when its handler reads no window id, window config, window transient, camera, pointer or canvas coordinates. Selection read from the shared interaction domain, the app session labels and the app config count as artifact-wide.

## Moved to commands

| Plugin | Verbs (category) |
|---|---|
| draw | addLayer, dropLayerKind, moveLayer, deleteLayer, duplicateLayer, toggleLayerVisible, patchLayer, patchLayers, editSelection, editPath, editFill, combineBoolean, setSelectedOpacity, setActiveExample, replaceDocument, commitDocument, loadDocumentJson (document); importSvg, importImage, exportDocument (transfer) |
| raster | addLayer, flattenLayers, mergeDown, applyFilter, transformImage, fillSelection, maskFromSelection, setActiveExample, setLayerVisible, toggleLayerVisible, dropLayerKind, deleteLayer, duplicateLayer, patchLayer, patchLayers, moveLayer (document); importPng, importPngFile, exportPng (transfer) |
| note | deleteSelection, duplicateSelection, addBlock, setActiveExample, moveBlock, deleteBlock, duplicateBlock, patchBlocks, loadDocumentJson (document); saveDownload (transfer); setGridVisible, setGridSpacing, setGridSubdivisions, setGridOpacity, setSnapEnabled, setSnapGridSpacing, setPencilWidth, setEraserRadius (settings; they patch document fields) |
| layout | patchDocument (document); deleteSelection (selection); exportPng, exportSvg, exportPdf, exportStep, exportIdml, exportPackage (transfer) |
| writer | formatDocument, setText, setActiveExample, loadDocumentJson (document); openDocument (transfer) |
| mathematical | editEquation, setAlgorithm, setDirected, nodeGraphEdit, addNode, editPoints, setActiveExample (document) |
| remodel | addStream, removeStream, setStreamSync, editCalibration, calibrateCameras, addGcp, removeGcp, placeGcpObservation, resetPlaceholderMesh, clearSparse, clearDense, clearMeshResult, clearTracks, clearGeoProducts, clearResult, setActiveExample (document); setIngestParams, setFeatureParams, setMatchParams, setSfmParams, setDenseParams, setMeshParams, setMotionParams, setGeoParams (settings); importFrames, importVideo, importVideoBytesPayload, exportQcReport, exportMediaFile, exportSnapshotFile (transfer) |
| shooting | importSnapshotJson, setActiveExample, setActiveShot, setActiveAsset, setShotCamera, setActiveShotLabel, setActiveShotFormat, setActiveShotShape, patchShots, patchAssets, addShot, addAsset, importAsset, resetSnapshot (document); setSunAzimuth, setSunElevation, setSunIntensity, setAmbientIntensity, setMaterialRoughness, setShadowEnabled, toggleSun (settings); saveDownload, importAssetRequest, exportActiveShot, exportAllShots (transfer) |
| animate | seedGrid, addTile, deleteTile, deleteSelection, renameTiles, patchTileCrops, setSource, setFrame, setActiveExample, clearTiles, copyPrompt (document); exportVideoFromDeck (transfer) |

## Kept as actions

| Plugin | Verbs | Reason |
|---|---|---|
| draw | deleteSelection, nudgeSelection* (8) | read `session.active_utility_id` (the window's armed utility) |
| draw | canvasPointer*, canvasDoubleClick, canvasCommitDraft, canvasEscape, engagementInput, engagementSubmit, setCamera, setCameraZoom | pointer, engagement window transient, camera |
| raster | paintStroke, fillRegion | stroke points and clicked pixel in canvas coordinates; stroke streams through the composite window transient |
| raster | setBrush*, setPaintTarget, selectPixels, setMaskValue, setFillTolerance, setFilterKind, setFilterAmount, setImageGrid, setCompositeViewport, setCamera, setCameraZoom | view state of the painting window, grid, viewport, camera |
| note | nudgeSelection* (9), inkApplyEvents | window transient ink tool |
| note | engagementInput, engagementSubmit, navigatorEngagementInput, setCamera, setCameraZoom | engagement, camera |
| layout | addFrame, addPage, patchPage, patchFrame, translateSelection, rotateSelection, scaleSelection | default to the blueprint window config's `active_page_id`; the transform verbs run the window's transform tool |
| layout | canvasDrop, canvasPointer*, canvasDrag*, setActivePage, focusPreflightIssue, engagement*, setCamera | pointer and drop input, window config |
| writer | textEdit, textSplice, commitRename, lintDocument, requestCompletions, textSelect, toggleLineNumbers, setEditorSetting, setCamera, engagement* | editor selection and caret, exact-window reducer, camera |
| mathematical | nodeGraphViewport | graph window viewport |
| remodel | importFramePayload, importVideoFramePayload, importVideoDone, importAbort | the importing window's transient owns the open import transaction |
| remodel | setCamera, setLayerVisibility, setFrameCursor, setReportTable | window presentation |
| shooting | saveCamera, loadSavedCamera, setCamera | read or write the live viewport camera |
| shooting | translateSelection, rotateSelection, scaleSelection | gumball through the dispatch ctx window transient |
| shooting | setShotSelection, setCenterModel, worldPointerDown, worldPointerMove | selection and viewport presentation, pointer |
| animate | engagementSubmit, engagementInput, canvasPointerDown, noMutation | engagement, pointer |

None of the migrated verbs uses `with_staging`.

## Raster flattenLayers (coordinator request)

`flattenLayers` is a command (document). Argument `name` is optional with no declared default. `FlattenLayers.name` is now `Option<String>`. The retained bake owner names the result layer with the dispatching locale's label (`RasterFlattenLabels.flattened_image`: "Flattened Image" / "Reduziertes Bild"), resolved from the job context view model; without a locale and without a name the bake is refused. Tests: new law `flatten_names_its_result_in_the_dispatching_locale_and_refuses_without_one`; existing tests pass `Some(name)`.

## Tests changed

- raster `🔁️wire-and-action-bridge-laws`: declared verb lookup spans actions, window actions and commands; `FlattenLayers` payloads use `Some`.
- raster flatten-layers tests, testkit, work tests, merge-down test, mounted-boot-laws: `Some(name)` and the new owner argument.
- note unit tests: arg census and block verb arg checks read `definition.commands`.
- remodel unit test: retained ids are looked up in actions and commands.
- shooting unit test: registry check accepts commands.
- animate unit tests (two): operation ids include mutation commands, `exportVideoFromDeck` is looked up in commands.
- draw `🧰️utility-laws`: armed-utility availability accepts palette commands.

## Not done

- `🧮️program-matrix.json` `pluginVerbs` pins verbs that are now commands for animate (addTile), draw (addLayer), mathematical (nodeGraphEdit), note (addBlock), raster (addLayer), remodel (addStream), shooting (addShot), writer (setText). Layout (addPage) stays valid. These need a window action pin or command-based driving; left alone because the file is shared with other groups.
- React funnel, MCP conformance and WGPU parity fixtures were not touched: no fixture of these plugins' ids was found outside the listed files.

## Framework export helper (coordinator decision 1)

`media_file_export_action_definition` became `media_file_export_command_definition` and returns a `CommandDefinition` (category transfer, kind Shell, audience Chrome, resumable). No second variant. Touched outside group3:

- framework: `manifest/🕹️actions/🗃️utility-tool-and-document-actions`, the `semio_framework` re-export list, the wgpu native save declaration resolver (`🧮️declaration.rs` now reads `app.commands` for the two export ids; the save/open natural-file actions stay actions), the TS resolver `declaredMediaFileExportV1` (reads `app.commands`), and its two vitest files (`checked-media-export`, `natural-scope`).
- another group's plugin: stdio pdf (`🗄️stdio` pdf `native-save/🏭️factory.rs`): `export_action()` is now `export_command()` and `declare_native_save` pushes it into `definition.commands`.
- remodel: both exports declared with `.command(...)`.

Shell special cases checked: the TS input funnel keys on `programVerbV1` (the command id), the wgpu `dispatch_action` branch keys on the action id before command resolution, and `shell_owned_verb` already covers both ids. Not covered by the batched cargo run: the wgpu crate, stdio pdf and the vitest files.

## Test results

No test was run. The batched cargo run was queued behind host capacity, terminated once by SIGTERM before compiling, restarted and then cancelled on the coordinator's instruction (every artifact is its own cargo workspace, so a cross-workspace batch cannot work). Builds and tests are run by the coordinator with build-driver.py. Nothing is verified by compilation: all edits (manifests, tests, the raster flatten locale name, the framework export helper, wgpu declaration resolver, TS resolver and vitest files, stdio pdf factory) are unbuilt.
