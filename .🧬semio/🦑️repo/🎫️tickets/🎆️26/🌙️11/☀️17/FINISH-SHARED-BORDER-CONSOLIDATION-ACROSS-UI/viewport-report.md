# Editor ownership and viewport verification

## Interaction rules

App commands and tools take precedence over local playback and camera shortcuts. A key addressed to a pane belongs there. Page-level keys use focus before the active pane. Text fields, interactive controls, composition and already handled keys retain ownership. A table checks controls inside its cell so the cell itself does not swallow navigation. A queued utility choice records its order at keypress and retains it during dispatch. Delayed releases from an earlier gesture cannot replace that choice in the same window.

In the 3D view, unclaimed Space toggles a loaded clip. F leaves an authored camera if one is active and otherwise reaches Fit. The playback row uses adjoining cells, wraps on narrow displays and scrolls within half the available height. The fault region respects frame clearance. The view options story uses the shared lighting, shading and tone mapping lists with English and German labels.

One listener owns graphics context loss and restoration. Restoring advances the generation used by lighting and first paint. Capture belongs to the mounted drawable canvas. The initial request is treated as history. Cancellation, replacement, device loss and unmount suppress late downloads. An export failure is dismissible.

The language chooser offers the available languages without a preselection. The navbar follows the app preference lock. Browser document names reject older asynchronous results. A writer claim is tied to a program instance and tab epoch. Competing writer attachments are rejected. Closing a stale binding cannot release a newer claim. Failed or refused attachment releases the acquired claim. The unload path uses the shell's held-update hook. The plugin installer uses the dependency module's suppression type and keeps its selection-validity callback.

## Evidence

All 23 focused runners finished successfully on the last pass through the repo command interface.

| Area | Ticket scripts |
| --- | --- |
| App commands, utility scope and focus | editor-check, held-check, navigation-check, form-keyboard, canvas-check, roster-check, search-check |
| Shared rows, content and navigation | document-check, controls-check, graph-check, table-check, overlay-check, board-check, menu-check, clipboard-check, terrain-check |
| Viewport and rendering | picture-check, viewport-check, rig-check, rig-browser, viewport-types |
| Shell preferences and document claims | language-check, ownership-check |

The Chromium playback test initially reproduced a gap, overflow, an intercepted Fit key and a claimed Space key triggering playback. Six pointer and touch layouts now pass. It runs the shared row, React transport and repository theme with substitute control ports and a test animation lane. Three.js provided the independent animation and geometry comparison. The view checks covered five picture cases, context transitions, cancellation, replacement and reopening. The keyboard and shell tests use controlled ports, React Testing Library and jsdom. The document claim check uses an in-memory tab and deferred reads.

The final renderer-elements scan resolved 3,955 relative TypeScript references outside test folders. It checks explicit relative paths in from clauses. Package resolution, dynamic imports and exported names require separate checking.

## Verification limits

Repository run 20261227T081250986Z-39018-asteg6 returned zero but selected no tests for the picture and rig-stage files. Only the focused runners above count as verification. The type probe covers 12 selected sources with a partial dependency graph and filters unresolved dependency diagnostics for World3dHost. It does not check the entire shell, plugin lifecycle or Storybook. A real GPU recovery, multi-tab persistence, integrated editor walkthrough, the complete repository build and native Windows, macOS, Linux and devcontainer runs remain unverified. These results do not certify every UI surface in the monorepo.

Earlier work is documented in [shell integration](shell-integration.md), [editor ownership](editor-ownership.md), [navigation](editor-navigation.md), [form ownership](form-ownership.md) and [editor consistency](editor-consistency.md).
