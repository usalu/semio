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
