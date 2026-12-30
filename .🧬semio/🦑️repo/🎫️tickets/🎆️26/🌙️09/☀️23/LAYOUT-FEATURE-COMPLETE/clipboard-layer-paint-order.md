# Clipboard preserves the source layer stack

Layout paints local frames by the source page’s layer order, then by frame order within each layer. Clipboard Copy previously wrote frames in raw snapshot order. Paste adds all packet frames to one destination layer in packet order, so overlapping content could change which frame appeared in front.

The retained Copy/Cut command has two selection paths. `ClipboardPreparation::SelectionPlan` supplies dependencies and the physical Cut deletion list. The frame bytes in the completed packet come from `FrameSelectionJob → PagedSelection → FrameSection`, with the legacy traversal already advanced to the stories section. The immediate editor trait calls `clipboard::copy` directly. Both output paths now follow the source layer stack.

The retained frame section reads a separate paid index ordered by layer rank and physical selection slot. The physical selection and its source binding remain available to Cut and relationship scans as before. Rank search compares bounded pieces of layer IDs. The rank list and sort permutation use the existing paged storage, the existing paid heap sort cursor, and selection retirement. One-frame and one-layer cases skip the extra index. Paste continues to create operation-derived frames, set all current destination layer IDs, and apply copied threads and groups after creation. Its refusal for a page without an available destination now reads “Clipboard target page has no visible unlocked layer.”

The language-neutral fixture contains two overlapping pairs whose raw array order disagrees with visible layer order, a locked layer, and a duplicate selection ID. In the baseline Skia witness, the pasted samples are red and yellow where the source is blue and green. Invocation `20261227T124337140Z-5436-kpul23`. With the fix, the independent model and Skia matched both source pixel colors and the expected Copy/Cut order. Invocation `20261227T124621460Z-16545-w815it`. Tree-sitter parsed all eight touched Rust files. Invocation `20261227T124621066Z-16546-dkvnt9`.

The mounted native producer fixture tests the immediate packet, resulting paint order on one pasted layer, and exact editable Cut list. The retained frame job fixture drives actual funded encoded packet rows for Copy and Cut, verifies the physical selection independently, and exercises paid retirement. Both native tests and physical paste remain pending for a refreshed live build. The sealed proof guest was untouched.

```sh
repo tools exec --light --language=en node -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️23/LAYOUT-FEATURE-COMPLETE/clipboard-layer-paint-oracle.mjs'
repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-layout-layout-clipboard copy_and_paste_keep_the_source_layers_paint_order
repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-layout-layout-clipboard-job frame_packet_emits_layer_paint_order_without_changing_cut_membership
```

For browser acceptance, build two overlapping color pairs on two visible layers. Create alternating frames so the last-created shape in each overlap is on the lower layer. Copy the selection with Command+C or Control+C, paste offset on an unlocked visible layer, and compare the two overlap colors with the source in Preview. Repeat with Cut, including a locked frame, and verify that the locked frame remains on the source page while the movable frames preserve their composition.
