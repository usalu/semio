# CAD registered workflows and isolation selection

The current editor exposes the following observable paths. This audit used current source, with the older feature ranking as a checklist. No browser or Cargo run was started.

| Workflow | Current entry and effect |
| --- | --- |
| Hide, Isolate, Show All | `editor/🎭️modes/✏️edit/🗂️catalogue` and `editor/🪟️editor-and-interaction-scope` supply the Actions and viewport menu entries. `editor/🎮️commands/👁️visibility` writes document visibility in one edit. `editor/🎮️commands/🔭️view` owns the window isolation mask. Show All restores pane object visibility and clears isolation in the invoking window. |
| Standard view and zoom | `setStandardView` receives the declared axis or isometric choice. `zoomExtents` and `zoomSelection` frame visible geometry; their bounds apply object placement and the window isolation predicate. Look at Construction Plane uses the actual active plane origin, normal, and up axis. The result is a retained window configuration update. |
| Layers | The artifact and inspection panels bind the addressed layer ID and exact desired hidden/locked values. The `setLayerHidden` and `setLayerLocked` handlers write an artifact mutation only on a value change, with retained publication registered. |
| Clipboard | The editor declares a CAD media type and routes Copy, Cut, and Paste through the normal editor framework. Copy builds the fragment for selected IDs; Cut and Paste use the retained CAD clipboard job, with checks for locks and portable geometry. |
| Snap and workplane | The default CAD world view enables the declared snap kinds. The view options project each active setting from `snaps_off`. The addressed retained window config applies the snap mask to its engagement session, and the active plane is resolved by the interaction and scene builders. |
| Actions | The CAD catalogue is emitted for each actual world window. Interaction rows send `engagementPossibleSelect` with their full tool ID and addressed pane. Command rows contain concrete controller actions and arguments. Context state separately disables rows that require a selection. |

## Fixed interaction defect

Select All previously used only the persistent object visibility and layer policy. The World3d scene applies `CadWindowView::shows` after that policy, so `Isolate A → Select All` could include an invisible B. The selected ID set is then used by Cut, Delete, and other ordinary selection commands. This also conflicted with the existing Select All law that selects what the addressed window can take.

The framework's live Select All boundary now captures the resolved window configuration. `ArtifactApp` and `ArtifactEditor` expose this context through `interaction_select_all_with_config`, and the default delegates to the existing document-only selection API. `EditorApp` forwards the context to the editor. CAD applies the existing isolation predicate only to the selection already admitted by its normal document and pane filter.

The neutral `editor/🧪️tests/🔬️unit/📋️visibility-and-clipboard/select-all-isolation.json` covers selecting in isolated Building after clearing the original selection, Shape with Building isolation active, and Building after ending isolation. The new native `visibility_and_clipboard::select_all_respects_only_the_invoking_windows_isolation` invokes the public retained actions and checks exact IDs. Python SQLite independently verified all three allowed sets in `20261228T110522444Z-8684-5yj6u0`. `web-tree-sitter` parsed the six changed methods in `20261228T110655009Z-12064-zr60t9`. The native law has not been compiled or run under the current managed capacity constraints.

```sh
repo cargo --store=shared --configuration=prototype --parallelism=1 -- test \
  --manifest-path ./✏️s/Cargo.toml -p semio-s-artifact-cad-cad-editor \
  --test cad_editor_commands_engagement --locked -- \
  select_all_respects_only_the_invoking_windows_isolation
```

## Isolation across document edits and window handoff

The isolate command retains the IDs of other objects present in the invoking pane at the time of the command. The per-window predicate excludes just those exact IDs. Clearing selection leaves that mask in effect. Deleting the isolated object can legitimately leave the viewport empty while other objects remain masked. Undo restores the object’s identity and makes it visible again under the same mask. Redo can empty the pane again. A retired masked ID does not affect unrelated live geometry. End Isolation stays enabled and updates only the resolved window. Document selection is reconciled separately, with retained deletion and undo-of-creation regression coverage. The per-window mask and the shared document selection are different state owners.

The existing Select All law covers isolated Building after clearing selection, another Shape pane, and explicit End Isolation. The isolated-rendering law verifies that the view changes without document edits. The existing document teardown coverage checks selection retirement and undo/redo independently. No prior law exercised isolation across browser shelf reopen after a mixed mutation.

CAD intentionally shares a selection domain across its four world panes. The pane Actions/HUD and context menu use the global count. Isolate and Zoom to Selection filter to the invoking pane, but Delete Object is declared as a document mutation and uses shared, live selected IDs. A pure focus change only switches the active window and preserves shared selection. It can therefore leave another pane's destructive document action enabled even if no selection is visible in that pane. This is a separate interface ambiguity. The document action's cross-pane targeting is authored semantics and has not been changed.

## Show All window persistence

Show All is a document mutation whose retained publication contains both Child and WindowConfig lanes. It unhides the pane's objects, preserving document history, and clears the addressed isolation. The browser's previous shelf trigger ran only after actions declared as View. The old isolated pack could therefore be restored on reopening after Show All, unless an unrelated View action happened to refresh it.

CAD now declares the existing typed effects write selector `config:{window}` on the mixed command, alongside its normal artifact write. The shell checks that declaration and the settled applied outcome, then captures through the existing owned, document-keyed window config shelf. Existing pure View capture remains in place. An ordinary document mutation never schedules this capture, and matching window envelope bytes suppress a redundant storage write for a mixed command that left the view unchanged. The owner and document are checked before relying on an asynchronous snapshot.

| Item | Exact evidence |
| --- | --- |
| Focused shell shelf regression | `20261228T135131510Z-65858-0obvaq` found the missing mixed behavior before implementation. `20261228T135252183Z-80996-mzl6zz` passed all 12 tests, including a refused command, the real mixed capture, unchanged mixed envelopes, another pane’s preserved config, an unrelated mutation, and fresh-instance restore. Run the suite with `repo tools exec --light node -- node_modules/vitest/vitest.mjs run --config <ticket>/cad-kept-config-vitest.config.ts`. |
| Neutral fixture and independent reference | `💾️kept-view/🪟️window-configs/🧪️tests/mixed-action.json` drives the mounted shelf and Python SQLite UPSERT checks. `20261228T135347918Z-92220-30ptlx` independently verified exact capture counts, storage writes and the final two-pane state. |
| Native law | `visibility_and_clipboard::show_all_clears_the_window_and_undoes_document_visibility` exercises the retained native action, the manifest selection, isolation-sensitive Select All, and document undo/redo. Parse check `20261228T135420643Z-98534-9dl0gu` passed for both native methods and the production TypeScript modules. Cargo execution is pending. |
| Browser witness | In a saved document, pick one of at least two visible objects in the same window and use Isolate (mod+alt+o). Wait for the target envelope in IndexedDB database `semio-window-configs`, store `configs`, record `document/${runtimeKey}`. Invoke Actions → Edit → Show All (mod+alt+a, German `Alle einblenden`). Require restored visible geometry and wait for the same window's new envelope before reopening the same document without another View action. The record's `window_id`, `window_kind_id`, and Uint8Array `envelope_pack` identify the precise entry. Browser execution is pending. |

Production hashes are recorded in `20261228T135347918Z-92220-30ptlx`. The shipped behavior needs the matching manifest guest and renderer. The change leaves the native Show All handlers, history rules, Pages and build wrappers untouched.

The current descriptor emitter decodes a guest Pack to `PackageDescriptor` and projects it back through its authored `ToValue` chain. The generated browser manifest command type carries `semantics.effects.writes` as string resource selectors. A fixture-shaped descriptor successfully round-tripped through the installed browser Pack encoder, decoder and exact JSON projection with both `artifact:{self}` and `config:{window}` present. The same receipt ran TypeScript isolated transpile diagnostics on the input funnel and shelf modules, both clear. A complete dependency-graph typecheck and the new native descriptor materialization were deferred while the locked builds run. Evidence `20261228T135553946Z-18191-m0ri7v`. The native law also checks the actual registered command’s `ToValue` projection before running its visibility and undo/redo actions.

## Pane-local Isolate and Zoom to Selection availability

The renderer gets CAD Actions state from the guest. The app previously enabled all selection commands in all panes whenever the shared CAD selection was nonempty. The context menu had the same gate. The actual Zoom to Selection command computes bounds only from the addressed pane's presented objects admitted by the current isolation mask. Isolate previously checked raw objects in the invoking pane, which could accept a hidden-only selection.

The framework already projects window engagements once per concrete mounted window with that window’s captured configuration, then takes its row by instance ID or kind. The CAD Actions projection now extends its disabled set for just Isolate and Zoom to Selection when none of the addressed pane’s ordinary visible objects survive both the selection and isolation masks. The same predicate drives the two context menu rows. Isolate also checks it before changing the retained mask, so its shortcut refuses a hidden-only selection. Zoom retains its placement-aware bounds validation at invocation. Delete, Cut, other shared selection commands and the HUD retain document selection semantics.

| Surface | Normal identifiers |
| --- | --- |
| Shape and Building window kinds | `cad-play-shape`, `cad-play-building` |
| Actions → View | `catalogue.zoomSelection` (“Zoom to Selection” / “Auswahl einpassen”), `catalogue.isolateSelection` (“Isolate” / “Isolieren”) |
| Viewport context menu | `zoomSelection` under View / Ansicht and `isolateSelection` under Visibility and lock / Sichtbarkeit und Sperre |
| Disabled reason for a cross-pane selection | “Select a visible object in this window” / “Ein sichtbares Objekt in diesem Fenster auswählen” |

The neutral fixture `✏️editor/🧪️tests/🔬️unit/📋️visibility-and-clipboard/pane-view-selection.json` covers same-pane selection, unrelated-pane selection, no selection, a visible Building selection and an isolation-masked Building selection. It asserts exact disabled IDs for Isolate, Zoom to Selection, Delete and Cut. Python/SQLite independently matched all five rows in `20261228T141916111Z-94459-hwxhay`. The new native `pane_view_commands_require_a_shown_selection_in_that_window` projects both the actual Actions and context menu with these cases and is pending compile. All changed Rust definitions and the command body parse in `20261228T141945599Z-242-2e6mzn`. The same bounded native command from the earlier selection law can be run with this new test name. No Cargo build, Chrome run or Pages write was started here.
