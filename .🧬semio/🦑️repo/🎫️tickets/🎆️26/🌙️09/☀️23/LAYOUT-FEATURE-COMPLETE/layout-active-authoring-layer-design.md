# Active authoring layer for Blueprint

## Existing placement and UI paths

The shared Canvas helper picks the first visible and unlocked layer on the actual local page. It creates a default layer if the page has no local layers. Selecting a frame in the Inspector and changing **Layer** moves that frame with `patchFrame.layerId`. Inherited frames use `patchFrame.parent.layerId` and the owning parent’s layers. Neither selector sets a placement preference. The Artifact panel lists layers but its rows have no activation.

| Placement | Current path | Where to pass the preference |
| --- | --- | --- |
| Palette or catalogue rectangle, text, image or card | Retained `dispatch_from_window → add_frame::handle → owning_layer` | Read the exact invoking Blueprint configuration. Apply it only when its preferred page matches the frame’s actual target page. |
| Draw tool click or drag | `pointer_step` checks `can_place_frame` on press. The gesture calls `owning_layer` at release. | Resolve once at press, retain the exact page/layer for the gesture and revalidate it at release. |
| Linked asset, catalogue and file drops | `canvas_drop::handle` delegates to `add_frame` or `place_linked`. `ImportFile` also uses `place_file → place_linked`. | Resolve at the effective page of the drop. Keep native whole-document import branches outside this policy. |
| Layout Paste and external SVG Paste | The editor’s `paste_emit` and `paste_emit_into` use the addressed window page. `clipboard::paste` flattens onto one layer. External SVG delegates to `place_file`. | Pass the same destination into both hooks and the clipboard planner. Preserve packet paint order and post-create thread/group reconstruction. |
| Retained image picker | The Original picker passes a position bound to its capture, currently an encoded page ordinal only. `committed_image_mutations` verifies operation/document/base authority and uses `owning_layer` after the upload commits. | Pin the exact destination when the picker opens. Revalidate it against the captured or publishable revision before preparing mutations. Verify whether the reserved request carries the originating window snapshot through the open/callback handoff. If the ordinal target protocol must carry another field, use the same immutable snapshot for decoding both positions and refuse malformed pairs. |

`pick_import_file::handle` currently opens a file request with no placement context. If the user changes focus while its dialog is open, a resumed file placement needs the captured Blueprint/page/layer rather than whatever happens to be focused at callback time. A document file still follows normal document open. A linked file or staged Original must never recreate a deleted destination as part of this feature. The generic `CreateFrame` deliberately restores a missing named layer in other mutation scenarios, so an asynchronously captured placement must be refused before handing a stale target to that constructor.

## Proposed state and recovery

Add one optional preferred address `{ pageId, layerId }` to the typed local Blueprint window configuration. Layer IDs are page-owned, so an ID by itself could accidentally choose a same-ID layer after navigation. Keep Preview’s distinct configuration free of authoring state. Model the empty state explicitly so a sparse patch can represent both no edit and reset to Automatic, and use the schema and native config owner for Persistence and Undo separation.

Update `LayoutWindowConfig` and its wire, DSL and Pack schema, the owned-field patch and Blueprint branch of `addressed_set`. The shared config recorder’s `ConfigApplyMutation::payload_bytes` currently counts only `active_page_id`. Charge the new exact address under the existing retained grant. Declare `setActiveLayer` as a Blueprint-only local view action via the action bridge, manifest window references, bounded retained tool roster and `WindowConfig` publication lane. Selecting a layer should leave document history, camera, selected frames and Preview state untouched.

Use one resolver for both the chooser’s presented destination and fresh placements:

- The preferred layer wins when its page matches and the layer exists, is visible, is unlocked and belongs to that page’s local layers.
- A hidden, locked, deleted, mismatched or otherwise stale saved preference reads as Automatic on the effective page. Use its first visible unlocked local layer. Keep the saved address as a preference so exact restoration, including Undo, can recover it. The chooser should name the effective destination and explain the temporary fallback.
- A genuinely empty local layer list still creates the default layer together with the first placement. A nonempty list whose layers are all unavailable gives the existing localized placement refusal. Inherited layers never become authoring destinations.
- An explicit selection event from a stale page or targeting an unavailable layer is refused with its own localized state feedback. An already-running gesture or picker whose captured target becomes invalid also stops and reports the stale target. New independent actions use the currently displayed fallback. The policy does not retarget an in-flight operation after the user picks a different layer.

Add **Authoring Layer** beside the existing Page select in Blueprint’s window measures for keyboard and voice access. Reuse the Inspector’s localized layer ordinal and authored-name formatting through the existing terminology owner. The number distinguishes two default names, while events carry the actual owner ID. The framework’s current `MeasureSelectItem` supports only ID, value and label, so offer just the eligible local layers and an explicit Automatic choice. Surface the fallback/no-destination state in the existing window notice channel. For very large layer lists retain the Inspector’s virtualized tree pattern if the host select cannot page the choices.

## Proposed tests

Extend the existing neutral `🖼️canvas/🧪️tests/🔬️unit/placement-layers.json` with two pages sharing a layer ID and two Blueprint instances, a Preview instance, duplicate layer display names and a parent layer. Use a separate fixture for window/session operations if the existing path test is kept strictly pure.

| Vector | Expected |
| --- | --- |
| Blueprint A selects second visible local layer. Blueprint B stays Automatic. | Palette add, draw, image placement and Paste on A land on the second layer. B routes new frames to its first visible unlocked layer. Selection command writes one local window-config event and no document mutation. |
| Hide, lock, delete, or change the page of A’s preference. | The chooser announces the effective fallback. A fresh placement uses the first eligible local layer. No inherited or page-mismatched layer is used. |
| Make every local layer unavailable, then test a truly layerless page. | Unavailable page refuses with no history entry. Layerless page emits exactly one default layer and one placed frame. |
| Start a draw/picker, change the layer or window, then finish it. | A valid captured target retains its identity. An invalid target yields no unexpected frame and no restored layer. |
| Save, reload, and inspect persisted window ownership. | A and B restore independent values. Preview exposes no authoring selector. Undoing a placement removes the frame without altering A’s active-layer configuration. |
| Rename and reorder duplicate-named layers without changing IDs. | Accessible labels track current page order. The exact chosen layer ID remains selected. |

Exercise the reducer and capability scope through the mounted shell fixture used by `🧪️tests/🔬️unit/🖱️canvas-gestures.rs`. Add the three output paths for AddFrame, Paste and the approved Original picker companion. Verify the choice has equivalent local field values in typed DSL and Pack round trips. An independent ordered-list model can derive eligible destinations and accessible label uniqueness for the same neutral cases.

The browser journey starts with Blank Layout, adds two visible layers with the same default name, and selects the second through the labelled Blueprint **Authoring Layer** control using the keyboard. Place a rectangle via the palette, a text frame via the Draw tool and a small picture through the file picker. Copy and Paste one frame. Confirm the Inspector’s move-to-layer field or the exported Layout record names the intended ID for all four. Hide the layer, verify the chooser’s fallback reason and add another rectangle. Restore the layer, reload, verify the second choice is restored and confirm that Preview has no authoring selector. Repeat from a second Blueprint window to check independent state.

This was a read-only source audit. No live code, sealed artifact or browser environment was changed.
