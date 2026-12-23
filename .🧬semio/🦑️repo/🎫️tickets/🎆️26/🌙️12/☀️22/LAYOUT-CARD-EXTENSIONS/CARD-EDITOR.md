# Card editor: what is open and what behaves differently

## Scrubbing (settled)

A number or colour field sends `patchFrame` with `gesture` and `commit`, so the framework scrub tool holds the ticks as a provisional overlay and publishes one transaction on release. Commands keep deciding over the committed document: `ToolMachineRuntime::overlay_or` is read by render seams only ("A command, a poll and a context menu keep deciding over what landed", `🔌️plugin/🛠️tool-machine/🦀️.rs`). So a release that repeats the last tick still emits its edit, and a release back at the start emits none. Law: `a_card_field_scrub_holds_the_document_until_release_and_undoes_in_one_step` in the editor unit tests.

## Live text typing (not built)

Text and long-text fields keep their draft until Enter or blur. Streaming them needs:

1. A control that sends `typing` (buffer id) and `typingCommit`. No React or wgpu text input sends them today.
2. A local draft in that control. A non-blur React text input is controlled by the published value, so typing would be overwritten between round trips.
3. `original_typing_fold()` answering `ReplaceIncoming` for card fields, because `update-card-frame` carries the whole content and the default `Split` fold cannot merge it.
4. A stamp for long-text chunk edits that survives typing. The path `key.chunk.start.end.stamp` carries a fingerprint of the content the chunk was cut from, which goes stale with the first provisional keystroke that reaches the committed document and must stay valid for the whole typing run.

Idle commit is `TYPING_IDLE_MS` = 750 ms.

## Behaviour changes

- Card catalogue ids are `card-<kind>`, so the catalogue offers the built-in "Text Frame" beside the "Text" card.
- Placing an image frame in a document without a link is refused (`LINK_REQUIRED`).
- A native drop whose preview a card can read becomes a card instead of an image frame.
- Number and colour card fields stream as one scrub press; they no longer commit on blur.

## File drop

- `importFile` takes the staged data URL, the file name and `x`/`y` in page coordinates (the surface-point contract: the surface's own world units). The frame is centred on that point, else on the page.
- Its media types are the union of the registry descriptors' media.
- The shell sends a dropped SVG as a `text.plain` paste, which Layout turns into a vector card.
- `Canvas2dHost` now publishes the surface-point mapper, so every 2D canvas app receives drop positions.
- Limits: a browser that reports no media type for `.obj`, `.stl`, `.ply` or `.glb` falls back to the shell's natural file import. Several non-image files dropped at once are placed 16 units apart and overlap.

## Test runs (frozen clone, `layout-cargo.sh`)

Last completed run of each crate as of 2026-12-23 00:16, before the fixes that followed it.

| Crate | Passed | Failed | Failing tests |
| --- | --- | --- | --- |
| `editor` | 13 | 1 | `store_authority_controls_link_qualification` |
| `editor-tests` | 55 | 2 | `command_ids_are_unique_and_match_the_declared_manifest_actions`, `a_card_field_scrub_holds_the_document_until_release_and_undoes_in_one_step` (refused at `addFrame`) |
| `editor-panels` | 45 | 0 | |
| `clipboard` | 26 | 0 | |
| `editor-commands` | 2 | 0 | |
| `editor-manifest` | 0 | 0 | has no tests |
| `commands-2` | 11 | 0 | |
| `commands-4` | 9 | 0 | |
| `editor-commands-tests` | — | — | does not compile: `export-pdf` unit test misses the `Dxf`/`Dwg` arms |

The scrub law above has not passed yet.

`d-editor-3` (before the clone refresh): `editor` 14/0, `editor-panels` 45/0, `editor-manifest` 0/0, `engine-scene-tests` 54/0, `editor-tests` 56/1.

- Asset qualification: the test issued its read with `SnapshotRead::new`, which captures no publication, while the driver's supplier hands out a captured read. The test now issues `new_captured`.
- Scrub law: the shell dispatches app commands through `handle_command` with their owner address (`resolveProgramCommandAddressV1`), not through the UI action entry. The law now does the same; `d-editor-4` is its first run with the app id in the address.

Not written: tests that drive the card-original branch of the retained export driver. The fixture app serves no document-original reads, and no command sequence yields a ready link without a preview, so they need either that host fixture or a loaded document fixture. The engine-level laws in `⚙️engine/📤️export` cover the job's side only.

`d-editor-4` (after the clone refresh): `editor` 14/0, `editor-tests` 57/0 (the scrub law passes), `editor-panels` 45/0, `clipboard` 26/0, `editor-commands-2` 11/0, `editor-commands-4` 9/0, `engine-scene-tests` 54/0; `editor-commands-tests` aborted after 71 of 116 passed.

### Stack overflow in `layout-window-ownership-law`

No recursion (82 frames in the crash report). The unoptimised frames of the one deep chain add up past the 8 MiB the law gives its thread: about 3.2 MB in the law's own generators (large futures held inline), 3.5 MB in framework typed publication and window-config genesis, 1.6 MB in store-initialisation decoding. The law now builds its large futures on the heap (`on_heap`) and keeps its 8 MiB bound.

Production: the same chain runs on the first write of a window config. Without the law's frames it measures about 4.7 MB in this native debug build, under the plugin guest's 8 MiB shadow stack; optimised builds use less. Not measured in wasm.

**Open framework risk:** the first window-config write needs about 4.7 MiB of the guest's 8 MiB stack in native debug; not measured in wasm. The frames are framework-owned (typed publication, window-config genesis, store-initialisation decoding).

`d-editor-6`: `editor-commands-tests` 115 passed, 1 failed. The stack overflow is gone at the unchanged 8 MiB bound.

**Open export defect (export area):** `every_registered_layout_export_uses_the_actual_retained_host_download` fails with `layout export: unresolved image link-missing`. DXF and DWG go through `card_scene::layout_drawing_scene` → `layout_snapshot_to_scene` (`🧬️schema/📸️snapshot`), which refuses an image link without a preview; the demo document has one. The formats before them in the law export the same document.

`d-editor-7`: `editor` 14/0, `editor-tests` 57/1, `editor-panels` 45/0, `clipboard` 26/0, `editor-commands` 4/0, `commands-2` 11/0, `commands-4` 9/0, `editor-commands-tests` 115/1 (the DXF/DWG defect above), `engine-scene-tests` 54/0.

- Card originals: `🧪️tests/🔬️unit/🖼️card-original.rs` answers the actor's document-original requests from its request registry, as the host does. It showed that no export ever read an original: `LayoutExportJobFactory` declared no `DOCUMENT_ORIGINAL_READ_TOOLS`. Declared now.
- Drop: `importFile` also declares the file drop port (every registry extension and media type), so `.obj`, `.stl`, `.ply` and `.glb` without a media type reach it. A dropped file no longer covers a linked frame: it moves right, then down.
- TypeScript: the file-drop-port suite passes (8/8). The Canvas2dHost and media-clipboard suites do not load: `📡️replication/🟦️.ts` imports `🧪️tests/🧪️history-load` and `🖼️media-clipboard/🟦️.ts` imports `./🧭️route`, both absent from the tree. Neither file is part of this work. No test reads the hub twin's command entries.

### Why no export ever read a stored original

Two causes, each enough on its own. Both failed silently: the refused read fell back to the preview.

1. `LayoutExportJobFactory` declared no `DOCUMENT_ORIGINAL_READ_TOOLS`, so no export command got a read authority.
2. Framework: `DocumentOriginalReadAuthority::matches_work` compared the worker's `StepContext` identity with the app operation id. A mounted worker runs under the identity of the typed caller, so every read was refused (`original read authority belongs to another operation`). The authority now captures that identity at admission; `matches` still binds document, instance, app operation, generation and revision. It affects every plugin that reads document originals.

The framework law used the same numbers for both identities and so could not see the difference. `original-authority.json` now gives them different numbers and drives a work candidate table through `matches_work`.

`d-editor-9`: `editor` 14/0, `editor-commands-tests` 116/0, `editor-tests` 57/1 (the card-original law, before fix 2).

## Export warnings

- Record: `LayoutExportReport { losses: [{code, subject, count}] (at most 8), more }` in the Blueprint window transient (schema beside it). Local, ephemeral, outside document and undo history; every export replaces it and a clean one clears it.
- Source: `export_losses` (io interchange) and `LayoutExportJob::original_fallbacks`, gathered by `LayoutExportJob::losses`; the retained driver publishes them with the download. An image placeholder is dropped from the list for PNG, SVG and PDF when the export read the original. Standing format notes are not part of `export_losses` and so never raise the marker.
- Surface: text lines above the first page in the Blueprint window that ran the export (marker and details in one), visible with every panel closed. It does not open a panel: a panel body has no window transient, and window measures and engagements receive no transient at all. Exporting from a window that is not a Blueprint puts the lines into every Blueprint window of the view.
- The stage `layout.export.original.unavailable` is gone.
- The export tools publish on the `WindowTransient` lane instead of `HostOnly`.

Close hang seen while testing: the law held a `WindowTransientSnapshot` across `close_fixture`; the window transient registry then reports progress for ever instead of `Blocked` (framework, logged as a blocker). Production releases its own captures. `close_registered_fixture_app_within` bounds a close and names the rung.

## command-runtime and create-page-drawing

`semio-s-artifact-layout-layout-command-runtime` was a dead duplicate and is deleted with its workspace, lock and build-owner entries: no crate depended on it, its command rows equalled those of `✏️editor/🦀️.rs` except `createPageDrawing`, and that row imported a module the commands crate does not declare.

`create-page-drawing`: a user should have it, since a layout offers `clearPageDrawing` and nothing that creates a page Drawing. It is not wired: `🎮️commands/🌱️create-page-drawing` and `🌱️page-genesis` are not declared in any crate, its handler refuses outside the retained member-creation route, and it has no manifest row. Left in place; open item.

## Last runs

`d-editor-18`: `editor` 14/0, `editor-commands` 6/0, `editor-commands-tests` 116/0, `editor-panels` 45/0, `editor-tests` 59/1 (the report-replacement law's own document setup); `d-editor-19` after that fix: the three card-original laws 3/0.

`d-original-read-7` (`semio-plugin-decl-original-read`): 6 passed, 2 failed. Both failures are close-terminal assertions (`original-session.rs:786`, `original-wake-test.rs:54`) in laws that use no read authority; the crate’s tests did not compile before (ambiguous `Into`, a changed `accept_document_original` signature, 4 KiB fixture grants), so they had no earlier result.

## Follow-up round

- **Marker** (supersedes "above the first page"): the report lines are fixed to the top left corner of the Blueprint window's viewport, 12 px in, whatever pan, zoom or page fit. A scene layer with `viewportAnchored` is painted in CSS pixels and does not count as page content for framing (`Canvas2dHost/🎨️paint`, law `🧪️tests/📌️viewport-anchored` over three cameras). It takes no pointer events. The wgpu renderer does not know the flag yet. Story text layers now name a font family; the React painter refuses text without one.
- **create-page-drawing** is wired: command, `createPageDrawing` manifest row and hub twin, inspector button, `layout.page.drawing-exists` refusal. The child is emitted with `ChildEmitPreparation::with_genesis`; Layout needed `owned_mutation_batch_birth_bytes` and `admit_owned_mutation_batch` to publish parent and child together. The never-compiled retained runtime and both `page-genesis` files, which needed two undefined types, are deleted. Law: create, refuse, undo, redo, clear, create again.
- **The two framework failures were the fixtures, not an open receiver.** `OriginalJobFixtureCaller` admits one cumulative stock: after the first receiver the trace showed 776 copy bytes left against a demand of 2432, and `close_original_admission` answers such a turn with silent `Pending`. Each receiver now closes under its own caller, as each production turn gets its own grant. `semio-plugin-decl-original-read` 8/0.
- **TypeScript:** 31 files, 290 tests passed (file drop, media clipboard, Canvas2dHost, document load and transfer, catalogue); after the marker change Canvas2dHost 29 files, 273 passed, and `viewport-anchored` 5/5.

## `viewportAnchored` in the wgpu renderer

A canvas record with `viewportAnchored: true` is painted in surface pixels in both renderers, is not part of the content that zoom-to-fit frames and is never picked. It applies to scene-node records (segments, text, image asset), as in React's `drawSceneNode`.

- wgpu: `canvas2d_paint::layer_camera` chooses the map for the draw (`render_canvas_scene_node`) and the scope bounds; the context target and content bounds skip the record.
- React: `canvasContentBoundsV1` and the local hit test skip the record too.
- Shared fixture: `📐️Canvas2dHost/🧪️tests/📌️viewport-anchored/🔣️.json`.
- Exports: Layout's export reads the artifact through its own engine, never the canvas records, so the marker cannot reach an exported file.

Verified (frozen clone, 2026-12-23): `semio-renderer-wgpu-scene-canvas2d` lib tests filtered to `viewport_anchored context_target`: 7 passed, 1 failed (`a_click_selects_what_the_shared_pick_cases_name`, not the marker: its fixture has no anchored record; at [2,2] wgpu takes the upper path within pick tolerance). Both marker tests passed. That crate's test target only compiled with three missing `.tsv` fixtures stubbed empty, and the render test ran from a temporary clone-only module because `semio-renderer-wgpu-scene-ink-tests` does not build (`program-bridge`: unresolved `gateway_exchange`). Stubs and module removed afterwards. TypeScript Canvas2dHost: 274 passed.
