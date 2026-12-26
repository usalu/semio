# Flow 2D preview outline

The drawing preview's canvas metadata exposes the existing graph interaction domain and node pick targets. The new outline derives its rows from the actual pickable drawing layers, deduplicates each node, uses the graph's localized node names and marks the current graph selection. Its English and German list labels, keyboard hints and selection summaries travel in the existing Canvas2dHost outline protocol. Selecting an already-selected row with Space uses the framework's invertive graph selection; clearing the last selected node makes the preview show all preview-enabled nodes again.

The language-neutral fixture covers repeated layers for one node, a hidden node, two visible nodes and a selected node. The shared renderer contract tests passed 2/2 with React server rendering and JSDOM as an independent DOM oracle. Tree-sitter parsed the producer, assembly and Rust fixture test. The Rust producer test has not run or been typechecked because the full Rust build exceeds current available capacity; an existing browser bundle will not carry this change until rebuilt.

Empty or unrecognized pick targets now produce no outline metadata, so loading notes and other non-pickable layers add no empty tab stop. The shared fixture covers no layers, an unpickable note and an unknown target for both locales; the renderer suite passed 3/3 (19 assertions), and Tree-sitter parsed the changed Rust files. The Rust fixture test remains unrun under the compiler capacity limit. Metadata now uses typed value assembly rather than parsing constant JSON.

## Mixed-world interaction audit

The shared outline uses an active descendant: arrows and Home/End move it, Space toggles graph selection, Enter replaces selection and returns focus, Escape returns focus, and ContextMenu or Shift+F10 first selects an unselected row and redispatches after selection settles. Flow emits all rows without paging (before/after null, step zero); the focused overlay must scroll within the positioned host. A mixed-to-2D selection can unmount the world host after the asynchronous dispatch, so test focus transfer into the replacement surface.

World3dHost pointer-down capture focuses its drawing surface; outline descendants need an exception so pointer selection does not steal focus. The host arrow nudge capture handles only the host or a descendant containing canvas, while listbox handlers stop handled keys. Its context-menu bubble handler and window-capture Escape for active relocate need explicit tests.

The current World3dHost renders SelectionOutlineV1 as a sibling before a ShellFaultBoundary wrapping WorldCanvas. A React-rendered Canvas failure can therefore retain the outline. The existing GPU-specific notice provides localized title and advice but no retry button; the generic boundary fallback has localized retry. This is source inspection only: asynchronous context loss and real unavailable-WebGL behavior need browser verification.
