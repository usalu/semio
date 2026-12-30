# Native Block first drag

Block2D and Block5D plan scenes advertise `pickDrag: translateSelection`. The native canvas used to convert any held pick to a pan once it traveled four pixels. The native gesture now resolves the press hit against the captured camera, selects an unselected target when the threshold is crossed, retains its target IDs and origin in the existing bounded gesture slot, and emits one translation on release. Empty-space drags still fall through to pan, selected gumball handling remains first, and cancellation retires the captured gesture without a translation. A nonselect utility and held selection modifiers do not start a point drag.

React shows an in-host local ghost during this drag. Block2D/5D do not declare a streamed preview or abort command, so the native change does not invent an unsupported ephemeral operation; no native ghost was added.

The actual `canvas_pick_drag` admission helper compiled and passed isolated hit witnesses in run `20261229T120313648Z-99468-vdqx92`, covering target selection, an existing multi-selection, world coordinates, empty space, modifiers and a draw utility. The witness stubs native hit results and does not prove a full rendered gesture. Real scene-input tests for first drag on both Block domains, cancellation, click, background pan and existing gumball lifecycle are present but were not run: `repo test-file` timed out after 300 seconds awaiting admission (blocker g1-m16-1201). No full native renderer or browser proof is claimed.

## Host-local drag ghost

The existing native Canvas2d overlay paint now draws the first drag's selected circle bodies as dashed origin-to-preview lines and rings, using the current viewport projection and the pointer retained in the same gesture slot. Movement changes only host-local state; the gesture still authors a single translation on release. Cancelling or committing removes the slot, so the overlay has no remaining owner. The native gumball continues to use its existing paint and input path.

Run `20261229T120824633Z-17237-t3iib0` compiled and passed the actual ghost projection helper for nonzero viewport origin, pan, zoom, pickId mapping and unmatched records. Real scene tests now cover the painted ghost through movement, cancellation and commit, including the absence of a translate action before release, but the renderer suite remains blocked by capacity; no live renderer proof is claimed.
