# Live Layout editor test custody

The live review resolved all 11 native fixture includes across the recent editor fixes. The longest checked include path was 248 UTF-8 bytes from this workspace root. The live call sites still use the authored command, window config and gesture contracts. The review found no concrete test wiring mistake that needed a source edit.

| Slice | Native witness reaches | Verified independently |
|---|---|---|
| Alignment and distribution | Alignment command helpers, including rotated extents and page-margin targets. The retained arrangement routes call the same helpers. | Three.js corner geometry, 31 of 31 cases. |
| Page duplicate | Arrange Page action helper, actual CreateStory and CreatePage mutations, batch inverse and edit against the copied text. | SQLite copied-story graph and source isolation. |
| Keyboard selection reveal | Addressed typed frame-navigation dispatch and rendered Blueprint camera, with Preview refusal and camera isolation. Keyboard routing remains a browser concern. | SQLite offscreen target and projected center at the saved zoom. |
| Selection duplicate | Duplicate command helper and batch inverse. The pointer test follows real Alt-drag press, drag and release through the shared helper. | SQLite Story, group, thread, undo and drag geometry. |
| Thin-frame resize | Actual press, preview, handle box, cancellation and releases for individual and stacked frames. | SQLite affine projection of frame and selection bounds. |
| Page navigation labels | Actual window measure projection, addressed Preview page changes, and Artifact rows at a nonzero tree-window offset. | SQLite page numbers and Testing Library accessible names. |
| Framing after removal | Scene framing helper and addressed previously fitted Preview after the framework’s reserved Undo, followed by a fresh fit. | SQLite choice between the surviving page and saved framing. |
| Protected group stacking | Actual Order Selection helper for all directions and native batch inverse under locks and visibility. | SQLite stack order. |
| Drag back to origin | Real SnapIndex candidate calculation plus press, drag, preview and release, with a successful nearby snap as a control. | SQLite guide alignment and mutation count. |
| Preview trim | Native page backdrop producers and the real Canvas2D composition session. | Native Canvas2D pixels for direct and grouped spill and clearing the clip on scene change. |
| Captured ShellHost boot | Actual retained and live startup expressions. Standalone fixtures do not open the full shell. | JavaScript VM regression witnesses for both captured missing bindings. |

The repository-pinned Rust grammar parsed all 22 reviewed files in run `20261227T084334115Z-67568-vtuifw`. The current neutral oracles passed in runs `20261227T084019961Z-57938-y2oap9`, `20261227T084153992Z-62612-28gm8c`, and `20261227T084138310Z-61891-r4kh8v`. The Canvas2D and ShellHost runtime tests passed five of five in `20261227T084154000Z-62611-sxtheo`.

Rust parsing and independent witnesses leave native compilation and application-level execution pending. The review launched neither a native build nor Chromium and left the frozen release candidate untouched.


## Refreshed authoring acceptance

The catalogue text and Canvas layer tests are mounted in `semio-s-artifact-layout-layout-editor-commands-tests`, under `add_frame::tests` and `canvas::tests`. Their exact Rust test selectors are:

```text
add_frame::tests::adding_a_text_frame_creates_its_own_story_before_the_frame
add_frame::tests::added_text_frames_edit_independently_of_each_other_and_existing_content
canvas::tests::new_content_targets_a_visible_editable_layer_in_document_order
```

The canonical native command for a selector is `repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-layout-layout-editor-commands-tests --lib <selector> -- --exact`. The selection Duplicate and Clipboard commands are in their own owner reports. [Duplicate](duplicate-threaded-paint-order.md) · [Clipboard](clipboard-layer-paint-order.md) · [Print and export](live-export-acceptance-matrix.md)

`pages-browser-proof.mjs` now accepts `--demo` for the full interactive Demo journey and still defaults to the current Blank-to-export acceptance. The parser and JavaScript syntax check passed (`20261227T130646583Z-9032-2ks6x3`). After the sealed package verifies, the additional journey should exercise editing, history, linked content and save/reopen on that exact receipt. The live File New, touch, explicit layer and final print checks require the subsequent live package.
