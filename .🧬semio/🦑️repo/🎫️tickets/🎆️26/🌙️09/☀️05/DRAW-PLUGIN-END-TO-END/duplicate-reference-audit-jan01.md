# Duplicate reference ownership

The selection command plans a distinct `DuplicateLayer` mutation for each selected root (`✏️editor/🎮️commands/🎛️edit-selection/🦀️.rs`, duplicate branch). Each has the exact identity census for that root. Its sparse diff (`🪆️subsets/🧱️structure/🧬️schema/🧬️mutations/📋️duplicate-layer/🔺️diff/🦀️.rs`) calls `clone_drawing_layer_node` with that census. Rust clone builds a local map and remaps text path, group mask and Boolean operands only if their targets are in the map (`🧬️schema/🌳️layer-tree/🦀️.rs:157`). Scene text resolution uses the stored path layer ID (`🧬️schema/🎬️scene/🔤️text/🦀️.rs:93`).

Thus selecting separate path and text roots and duplicating both leaves the copied text bound to the original path. `duplicate-cross-root.json` and `duplicate-cross-root-oracle.ts` execute the TS clone and an independent SQLite reference: actual `path`, expected `path-copy`. Clipboard paste has a shared identity map and separately remaps text paths (`✏️editor/📋️clipboard/🧵️job/🦀️.rs` and `🟦️.ts`); it is not the same route. Adding the whole batch map to each existing DuplicateLayer identity field is rejected by the exact subtree census. A follow-up remap mutation may solve text paths in one undo batch, but Boolean operands require their own representation and the design must prove retained admission, operation ordering, inverse, redo, and replay for cross-root references. No speculative cross-root production fix was made.

## Same-subtree TypeScript parity fix

The TypeScript `cloneDrawingLayerNode` already remapped Boolean children but did not remap a text path or group mask when the referenced target was inside the same cloned subtree. It now rewrites those local IDs while retaining references outside the subtree, matching the existing Rust clone behavior. The source remains unchanged.

Changed production path relative to `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any`: `🧬️schema/🪪️identity/🟦️.ts`.

The shared neutral fixture `🧬️schema/🪪️identity/🧪️tests/🧫️fixtures/references.json` covers local and external text paths, Boolean operands and a local mask. The actual TS clone test and independent SQLite mapping pass. A Rust parity test was added in `🧬️schema/🧪️tests/🔬️unit/🦀️.rs` but not run. The duplicate selection suite and clone suite passed seven Bun tests together; the cross-root oracle remains a passing characterization of the unresolved behavior.
