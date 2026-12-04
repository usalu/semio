# CAD acceptance coverage against the handoff

The queued bilingual journeys exercise startup and the four surfaces, selection, Add Object, gumball movement, duplicate/delete, Place Wall and Catalogue, keyboard/palette undo/redo, viewer role switching and restoration, and OBJ/STEP import with rendered topology plus undo/redo. IO also exercises export downloads, example replacement, DWG/unknown refusals, oversize and picker cancellation. These are source-coverage observations, not results for the current artifact; the active run's summary and artifact digest determine the verdict.

Three remaining checks can reuse that same staged component and host after the current browser session finishes:

1. **Child history overwrite and branching:** `cad-journey-history.ts` tests undo/redo, not editing an existing child-history row, its alternative branch, and reload (handoff item 7). Run the existing native `context::child_history_edits_end_to_end` and `context::conflict_history_edits_end_to_end` laws on the matching current-source history executable; for product-level browser coverage, exercise a child edit, use its History row to overwrite and create an alternative, then reload and compare the selected child head and scene. The native executable is a separate build artifact, so it alone is not proof of the staged Wasm component.
2. **Context-menu command routing:** no queued journey performs a right-click, so item 6's changed command IDs are not proven by palette actions. On an object row and on the addressed pane, open the context menu with the real pointer gesture, invoke Duplicate/Delete or the applicable action, and assert the resulting exact scene ID set and absence of an unknown-command notice in both locales.
3. **Geometry export content:** `cad-journey-io.ts` currently checks STEP/OBJ/STL filename and a nonempty prefix, not that downloaded geometry remains valid or round-trips. Save a known selected object, import each downloaded supported format in a fresh document through the picker, and compare the added geometry's valid mesh and expected faces/bounds; retain the downloaded files and run each check against the same staged component. This is separate from the existing valid OBJ/STEP import checks.

No additional browser or build was started for this audit.

## Current authored verification

| Handoff item | Current witness | Remaining execution |
|---|---|---|
| Overwrite and branch from child History | The managed roster includes child History and archive reload. The canonical roster also includes New Alternative and archive restoration. The exact native child History suite has its own watcher and source receipt. | Current browser terminal receipts and exact native History verdict. |
| Context-menu command IDs | The canonical roster now invokes the real Building-pane secondary pointer journey in both locales. It witnesses menu actions and the resulting scene IDs. The older diagnostic run provides historical bilingual evidence. | Current canonical terminal receipt and the independent non-CAD editor checks. |
| Exported geometry | The managed I/O path parses actual STEP, OBJ and STL downloads, checks OBJ and STL topology and bounds, and checks for scene changes during export. The separate OBJ round trip imports the exact exported bytes into a fresh browser document. Separate managed STEP and STL picker checks import controlled fixtures. | Current bilingual managed terminal receipt. Reimport of the exact downloaded STEP and STL bytes remains a distinct coverage extension. |

The active macOS browser watcher is 34171 and its canonical verifier is 34687. Authenticated Hub has its own witness and cannot be inferred from these local browser checks. Native Linux, Windows and devcontainer evidence also remain separate.
