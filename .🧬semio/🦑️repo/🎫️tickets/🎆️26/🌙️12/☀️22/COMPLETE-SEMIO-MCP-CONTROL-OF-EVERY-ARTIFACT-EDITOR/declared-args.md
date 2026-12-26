# Declared arguments (merge agent): files changed in live-next, for the live-tree session

## Files (paths below `.cache/native-mcp/live-next/✏️s/🔌️plugins/`)
- `🌊️flow/…/✏️editor/🚀️app-assembly/🦀️.rs`
- `🌊️flow/…/✏️editor/🎭️modes/🧬️generate/🦀️.rs` (also takes live's localized "Generate" label)
- `🏭️process/🗿️artifacts/🧊️process3d/…/✏️editor/🦀️.rs`

## Classification: flow (16 listed)
| Command | Verdict |
|---|---|
| setPreviewMesh, setGridVisible, setGridSnapEnabled, setClusterView, flowArtifactSync, flowRunOutput, flowArtifactRelease, flowArtifactChoose, selectGeneration | real gap, declared |
| flowArtifactAnswer (all fields) | host: reply to a host effect |
| flowEvalTick (windowKindId) | host: window |
| setCatalogueSections (sections) | alias of declared sectionsJson |
| removeGeneration, renameGeneration, updateGenerationValues | scanner miss: declared with `with_args` on the mode command |
| importGraph (name, payload) | scanner miss: file_drop port, the gateway fills both from `file` |

## Classification: process (15 listed)
| Command | Verdict |
|---|---|
| 13 `arm*` | real gap, declared as the matching `add*` minus position, with EN/DE description |
| setSnapshot (document), updateStep (step) | aliases of declared json / stepJson |

## Second pass (after flow and process)
Files written: wfc `◻️2d/…/✏️editor/🚀️editor-assembly/🦀️.rs`; wfc `🧊️3d`, `🔲️grid2d`, `🧱️grid3d` `…/✏️editor/🦀️.rs`; raster `…/✏️editor/🔌️app-assembly/🦀️.rs`; sourcing `…/✏️editor/📋️manifest/🦀️.rs`; writer `…/✏️editor/🎛️writer-play-app-editor-and-constructor/🦀️.rs`.

| Declared | |
|---|---|
| wfc 2d, 3d, grid2d, grid3d loadMediaRequest | `file_pick` (the four importers were unreachable with a file); importMediaFile `name?`, `payload` |
| wfc 2d pin/restrict/release/collapse-selected slots, keep-preview, select-neighbours, select-connected | `ids?` |
| raster setSecondaryColor, setSelectionRadius | `value` (#rrggbb; 1–256) |
| sourcing setFilterMinAvailability | `value?`, `delta?` |
| writer setEditorSetting | `setting?` select |

Not gaps:
- declared already, scanner miss (`file_drop` importers, `match`-built or `with_args` declarations): animate, architect, block, sequence, vcs, fem, mathematical, playbook, sourcing, space, writer and wfc bitmap importers; wfc grid2d/grid3d tile and cell verbs; wfc bitmap; fem gumball flags
- host (pointer, window, modifiers, viewport sync, evaluation or job callbacks, UI input stream = audience Input): canvas/world pointer and hover verbs, nodeGraphEdit, textSplice/textSelect/textEdit, engagement* on input, addStepDropped, worldSurfacePlace, setViewport, cameras of wfc, flowEval*/flowTessellate*, space directory/catalogue/heartbeat verbs, commit-fill*, `pane`/`surfaceId`
- alias of a declared argument: fem `field`/`value` forms, translate/rotate/scale `ids` (nodeIds), lowpoly `value`, gis `cameraJson`/`positions`, sourcing typology `value`, raster setImageGrid x/y/width/height (field/value), space `spaceId`, cad renameConstructionPlane `field`, engagement `value|text`
- ignored by the handler: architect setAdjacencyFilter (handler does nothing), fem 2d dz/sz/ax/ay, animate exportDeck `payload`
- raster retouchStroke: a pointer stroke
