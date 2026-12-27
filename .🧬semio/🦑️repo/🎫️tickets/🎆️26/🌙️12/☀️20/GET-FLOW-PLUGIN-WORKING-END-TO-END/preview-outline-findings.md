# Flow 2D preview outline

The drawing preview's canvas metadata exposes the existing graph interaction domain and node pick targets. The new outline derives its rows from the actual pickable drawing layers, deduplicates each node, uses the graph's localized node names and marks the current graph selection. Its English and German list labels, keyboard hints and selection summaries travel in the existing Canvas2dHost outline protocol. Selecting an already-selected row with Space uses the framework's invertive graph selection; clearing the last selected node makes the preview show all preview-enabled nodes again.

The language-neutral fixture covers repeated layers for one node, a hidden node, two visible nodes and a selected node. The shared renderer contract tests passed 2/2 with React server rendering and JSDOM as an independent DOM oracle. Tree-sitter parsed the producer, assembly and Rust fixture test. The Rust producer test has not run or been typechecked because the full Rust build exceeds current available capacity; an existing browser bundle will not carry this change until rebuilt.

Empty or unrecognized pick targets now produce no outline metadata, so loading notes and other non-pickable layers add no empty tab stop. The shared fixture covers no layers, an unpickable note and an unknown target for both locales; the renderer suite passed 3/3 (19 assertions), and Tree-sitter parsed the changed Rust files. The Rust fixture test remains unrun under the compiler capacity limit. Metadata now uses typed value assembly rather than parsing constant JSON.

## Mixed-world interaction audit

The shared outline uses an active descendant: arrows and Home/End move it, Space toggles graph selection, Enter replaces selection and returns focus, Escape returns focus, and ContextMenu or Shift+F10 first selects an unselected row and redispatches after selection settles. Flow emits all rows without paging (before/after null, step zero); the focused overlay must scroll within the positioned host. A mixed-to-2D selection can unmount the world host after the asynchronous dispatch, so test focus transfer into the replacement surface.

World3dHost pointer-down capture focuses its drawing surface; outline descendants need an exception so pointer selection does not steal focus. The host arrow nudge capture handles only the host or a descendant containing canvas, while listbox handlers stop handled keys. Its context-menu bubble handler and window-capture Escape for active relocate need explicit tests.

The current World3dHost renders SelectionOutlineV1 as a sibling before a ShellFaultBoundary wrapping WorldCanvas. A React-rendered Canvas failure can therefore retain the outline. The existing GPU-specific notice provides localized title and advice but no retry button; the generic boundary fallback has localized retry. This is source inspection only: asynchronous context loss and real unavailable-WebGL behavior need browser verification.


### Window-local paging ownership

Flow already registers typed window transient owners in `🎛️flow-play-app/🦀️.rs` and addresses ephemeral mutations to the invoking window in `🧰️direct-store-command-work/🦀️.rs` (generation command path). A Flow paging command and typed transient field can use this lane, with the current transient passed into preview rendering. The reserved interaction Select implementation in `🔌️plugin/🧵️instance/🖼️render/📥️staging/🧭️interaction/🦀️.rs` updates a whole selection domain; `interaction_scope` only scopes rendering, not storage or a keyed atomic replacement. Shared `SelectionOutlineV1` currently hard-codes `interactionSelect` for paging, so a narrow callback or action-binding interface is still needed to dispatch the Flow command. Test two windows paging in interleaved order, graph selection changing between render and click, and transient reset on window disposal.


### Paging integration and UI fixture route

The current Flow action parses offset and anchor, acquires the invoking window transient, checks its identity, and emits its updated paging fields through the window-transient lane with preview-body dirty scope. The preview consumes the window transient and uses a saved page only when the selection anchor matches. The renderer action route invokes `setPreviewOutlinePage` directly. A current integration mismatch remains in `📐️Canvas2dHost/🧪️tests/🌳️outline/🟦️.tsx`: it imports and calls removed `canvasOutlinePageArgsV1`; the new helper is `selectionOutlinePageActionV1` and returns an action plus args.

For a UI fixture, Flow exposes `importGraphRequest` and `importGraph` for JSON, text or GraphML, replacing the graph as one undoable operation with a 2 MiB file limit (`🎮️commands/📤️graph-exchange/🦀️.rs`). The exchange represents widgets as typed-property graph nodes and preserves placements (`🚪️io/🔀️exchange/🦀️.rs`). Export an already working preview graph as JSON, duplicate the preview-producing nodes with distinct IDs and any needed upstream wiring, then import through the file picker. An arbitrary set of 101 graph nodes is insufficient: the outline includes only targets actually emitted to preview. Source inspection alone does not establish runtime performance or prove a cloned graph is valid.


### Large outline browser acceptance review

The export step must submit the staged format form: `exportGraph` declares a visible `format` select with JSON default, and the shell palette opens the staged command form for any visible argument rather than dispatching it. `flow.command()` only selects the palette result, so the current case will wait for a download until it submits that form. The import request itself has no visible arguments; its file-open effect invokes `importGraph` with the selected file. The file chooser is explicitly activation-gated and exposes a retry notice if activation has expired, so the 20-second filechooser wait alone cannot diagnose that case. Exchange import uses the node ID instead of an embedded widget ID, which supports the cloned IDs in the test. Source review does not prove evaluation timing after import; the existing outline row assertions wait for rendered content.


### Independent Canvas2d outline lane

During this audit the shared worktree gained an optional `framework.scene.canvas2d.selectionOutline` lane. The common outline schema is `🧰️framework/🔨️modules/🖱️ui/🎬️scene/🌳️selection-outline/🧬️.json`; World3d is the pre-existing independent lane pattern. Canvas2d now declares `selection_outline_json`, its field codec and lane names/take/merge in `🎬️scene/🎬️scenes/🖼️plane/🔲️canvas2d-scene/🦀️.rs`, and the TypeScript lane in `🎬️scene/🛤️lanes/🟦️.ts`. Native retained reconciliation has a verified lane handoff in `🌳️retained/🌳️tree/🔀️reconcile/🖼️surface-scene-and-row-nodes/🦀️.rs`. Flow preview now emits its outline directly as scene data; Draw canvas was also migrated concurrently and has a test asserting manifest records lack the outline. Check all remaining consumers and fixtures against the live WIP before removing the meta-layer reader.

The shared lane fixture is `🎬️scene/🧪️tests/🧫️fixtures/🚚️canvas2d-scene-lanes/🔣️.json`; Rust `🔬️plane-unit/🦀️.rs` and TypeScript lane tests pin the contract. The common selection-outline TypeScript test validates against the World3d lane fixture. The native reconciliation holds the field but this search did not identify a native accessibility list consumer; that should not be inferred from transport support alone. No build was run.


### Paging producer cost after lane separation

The independent Canvas2d lane avoids publishing the page change as a layer change, but the paging command still dirties the entire preview body. Flow `👁️preview/🦀️.rs:85–96` reparses the retained painted evaluation and reconstructs shown shapes, names and the whole drawing or geometry payload for each render. `🖼️preview/🎬️payload/🦀️.rs:153–179` rebuilds drawing layers and wire-derived bounds; `:193–206` rebuilds drawing wires and a mesh table for mixed preview. The concrete existing reuse is lower-level: `PreviewMeshLookup` obtains already resident `session.preview_mesh(handle)` and can fall back to previous converged handles (`🗃️table/🦀️.rs:35–72`), so kernel tessellation is reused when present. Its local parse cells and `PreviewMeshTable` are freshly created per payload call; no existing retained whole-payload cache was found. A further optimization needs an explicit bounded, invalidated retained payload or an independently rendered outline lane, not an assumption that lane separation already avoids producer work. No builds were run.
