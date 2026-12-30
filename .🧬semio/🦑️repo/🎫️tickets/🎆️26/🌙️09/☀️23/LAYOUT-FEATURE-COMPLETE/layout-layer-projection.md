# Layer paint-order projection

Layout rebuilt every layer's object list by scanning every frame for that layer. The same geometry was inspected repeatedly during layer and arrangement edits. The live model now indexes existing layer IDs once and visits each frame once. It preserves frame paint order within each layer, authored layer order, empty and duplicate layer rows, and the old treatment of frames that have no matching layer. The usual single-layer case still scans without allocating an index.

`layout-layer-projection-oracle.mjs` compiles the actual Rust function and independently compares its five neutral cases with Lodash. The pre-change function needed 15 reads for five frames with three layers in `20261227T162928632Z-13969-cjw24a`. The updated function used exactly 8,192 membership reads for 8,192 frames on 128 layers in `20261227T163027869Z-16509-n884ou`, where the previous loop performed 1,048,576 reads. This is operation-count evidence. The model's native test consumes the same fixture and compares each complete layer list. Mounted editor verification remains pending, and the already-running sealed proof build uses its original source.

## Page duplication with a Drawing

The mounted `Arrange Page` action preserves frame order, remaps same-page story threads and builds the copied page event. When the source page contains an owned Drawing, the current action deliberately omits that child and reports a partial arrangement. The child handle cannot be reused on the new page because it names the original independently editable artifact. A complete copy should acquire the exact source Drawing through the current child-reader capability, derive a new artifact identity from the admitted Arrange operation, and prepare its canonical genesis beside the page-creation event under the same retained finish barrier. A failed, stale, or cancelled child read must settle before any page mutation. The issue is separate from the layer projection change.

A mounted test should duplicate a page that includes two native Drawing shapes and placed Layout frames, compare original and copy export paint, edit one Drawing without affecting the other, repeat under authored page reorder, then inspect undo, redo, and restored document roots for exact independent children. For scale, drive the reserved Drawing reader through multiple funded turns, cancelling during body and publication.

## Page-copy graph indexing

The normal page duplicate now indexes authored frame and story IDs once before remapping groups and links. Minting still follows the source frame order, the first authored story with a given ID remains authoritative, and outgoing story links terminate at the copy. A mixed shape and text fixture and an 8,192-frame fixture agreed with the independent Lodash graph reference in `20261228T013856482Z-83790-6yruwm`. The real Rust page-copy function compiled inside the small reference harness. The separate owned Drawing copy is still pending.
