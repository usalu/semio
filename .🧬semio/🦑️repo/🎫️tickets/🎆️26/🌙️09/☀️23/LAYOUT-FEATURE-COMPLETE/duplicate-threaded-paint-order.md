# Duplicating threaded frames preserves the composition

Keyboard Duplicate Selection and Alt-drag use the same copy planner. The planner must create a text thread’s destination before its predecessor because frame creation validates the destination. It used to append each copy at that moment. If the selected stack was **thread head, opaque rectangle, thread tail**, the new stack became **rectangle copy, tail copy, head copy**. This changed which ink remained visible when the frames overlapped. The defect also affected Preview and export, which read the stored frame order.

The planner now keeps dependency-safe creation and gives each frame an explicit paint-order insertion index. During each insertion, the source position minus the frame’s position among pending copies counts the lower copies already created. This puts each new frame above all originals while keeping the selected frames in their authored relative order. Alt-drag still obtains those same mutations and applies its existing offset.

The neutral `paint-order.json` fixture supplies the source stack, selected frames, outgoing copied thread, expected stack, expected Undo state and a paint sample. The native command fixture checks frame order, the layer’s derived object order, copied thread references, selection and the inverse transaction that restores the complete original snapshot.

The independent Skia witness reproduced the old stack change and black sample where the original composition yielded red at `(18,18)`. Invocation `20261227T123801794Z-83028-2sa0bl`. With the fix, the same sample remained red. The independent witness also tested every nonempty selection across all permutations of a four-frame stack with two independent text threads, totaling 360 cases. Invocation `20261227T123931492Z-87955-lypthx`. Tree-sitter parsed both changed Rust files. Invocation `20261227T123931493Z-87957-02cict`.

```sh
repo tools exec --light --language=en node -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️23/LAYOUT-FEATURE-COMPLETE/duplicate-composition-oracle.mjs'
```

The native integration and browser verification remain pending for a refreshed live build. The active frozen build was kept untouched.

```sh
repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-layout-layout-editor-commands duplicating_overlapping_threaded_frames_preserves_paint_order_and_undo
```

For physical acceptance, use two text frames on one layer and thread the first into the second. Put an opaque rectangle above part of the first frame and behind the second. Select all three with a marquee, then use **Duplicate Selection** with Command+D or Control+D. Deselect to inspect the copied stack in Preview and check the same region in an exported PDF. The copied rectangle should cover the same local text region. Undo must remove all copies and restore the original stack. Repeat by Alt-dragging the same selection.
