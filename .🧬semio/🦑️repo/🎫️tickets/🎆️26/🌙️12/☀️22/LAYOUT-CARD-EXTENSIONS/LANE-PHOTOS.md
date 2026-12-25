# Photos lane (24 Dec 2026)

Rust is uncompiled and untested (no cargo ran). No app build and no browser run.

`E` = the Layout editor, `R` = the React renderer `…/📺️renderer/🧑‍🎨engine/🧱️elements`.

## Where each path lost a photo without a server

| Path | Trace | Loss |
|---|---|---|
| picker "pick image" | `E/📂️image-picker/🦀️.rs:66-69` issues an original-media intent; `R/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🟦️.ts:194-214` runs the guest upload | The guest's `document-original-upload-*` effects have no handler outside the hub worker (`🎭️actor/🖼️wire-turn` drops unmapped effects): placeholder. Over 8 MiB refused. |
| picker "Import File" | `E/🎮️commands/📂️import-file/🧭️picker/🦀️.rs:15`, then `importFile` | 8 MiB limit; below it the whole file became the preview data URL, more than one stored operation holds. |
| drop | `R/🏛️ShellHost/📤️document-transfer-tabs/…:63,74`, `R/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🟦️.ts:114` | same |
| paste | `…/🧭️input-funnel/🟦️.ts:148` (`routeMediaFilesV1` refused over 8 MiB) | same |
| read back | canvas port was `null` without a hub; guest `document-original-open` effects were dropped | export jobs had nothing to read and no answer |

## Written

1. `R/🛠️ShellHelpers/📷️picture-import`: a command declaring the hidden `pictureOriginalBytes` argument gets every picked, dropped or pasted picture as a preview (longest side 1024, data URL at most 128 KiB, EXIF turned by `createImageBitmap`) plus `original`, `width`, `height`, in one command, so one undo step. PNG, JPEG and GIF originals are kept (64 MiB). "pick image" on a document without a hub takes this path through `importFile`.
2. `R/🛠️ShellHelpers/🗄️document-originals`: the local store, in the browser blob store (IndexedDB) as a byte file of 64 KiB chunks filed under the file's BLAKE3, with progress and cancel. It reads through the existing `CanvasOriginalPort`. The hub side of the same keep interface is `hubDocumentOriginalKeeper` over `ShellOriginalUploads`.
3. Storage refused: the preview is placed and `import-original-not-kept` is shown (English, German).
4. Guest reads without a hub: `R/🔌️PluginRuntime/🛰️runtime-singletons/local-original-effect.ts`, wired in `handle-turn-drive`, `module-loader`, `handle-scope`; receipt frames shared with the hub actor in `🏪️store/👷️worker/🖼️canvas-original/🧾️receipt`.
5. Canvas: `useCanvasOriginalPortV1` answers the local port without a hub; image cards name `documentOriginal` when they show the whole picture; `outgrowsPreview` honours the node transform.
6. Rust: `ActionArgDef::picture_original`; `ImportFile` `original`/`width`/`height`; `canvas_drop::PictureOriginal` fills `hash`, `width`, `height`; `DisplayCard::original`. Export needed no change: image cards already read the stored original and fall back to the preview with `layout.export.original-unavailable`.

## Run

- TypeScript, passed: `🗄️document-originals/🧪️tests` 6, `📷️picture-import/🧪️tests` 9 (sharp, noble), `📥️document-load-effects/🧪️tests` 15, `🖼️media-clipboard` 10, `🛬️file-drop-port` 6, `📐️Canvas2dHost/🧪️tests/🖼️original-cap` 3.
- `repo typecheck` over `R`: exit 1 with 201 errors. None is in the files this lane added or in `📥️document-load-effects`. `🗂️layers-session` reports that `CanvasLayerRecord` lacks `documentOriginal`, `rotation` and `secondaryPresses`, on lines this lane did not write.
- No `repo` runner, not run: `📖️original-read` (its receipt encoders moved), `🖼️canvas-original`, `🗂️byte-file-import`.
- Rust, to run: `semio-s-artifact-layout-layout-editor-commands` (`a_picture_preview_keeps_the_address_and_size_of_its_original_in_one_edit`, the drop tests), `…-layout-editor-tests`, `…-layout-engine` (scene cards), `semio-framework-manifest`.

## Second round

`M` = `🧰️framework/🛍️products/💻️os/🔨️modules`, `P` = the Layout plugin, `Card` = `P/…/🔨️modules/🃏️card`.

### 1. What a reload reads, and each limit

The browser data folder keeps one archive per document (`M/🏪️store/👷️worker/📁️folder/🌐️browser/🟦️.ts`, `PUT`/`GET`; database in `🗄️indexed-db/🟦️.ts:15-60`): the snapshot Pack, the history (SPR) and the child members. A reload hands it to the program in one command.

| Limit | Applies to | Where |
|---|---|---|
| 258 KiB | one stored operation | `M/🏪️store/🎮️one-item/🦀️.rs:21,78` |
| 8 MiB minus 32 B | the whole archive; a larger one is not saved, the last saved one stays and the shell says so | `R/🛠️ShellHelpers/💾️saved-state/📏️document-size/🟦️.ts:11`, `:22-27` |
| 256 KiB | each child member envelope and window record, not the parent | `…/📏️document-size/🟦️.ts:14`, `M/🔌️plugin/🗃️document/🗄️document-archive-load/🦀️.rs:682` |
| 80 MiB file, 1 MiB per text or JSON field | parent history | `…/🗄️document-archive-load/🦀️.rs:49-66` |
| 448 MiB decoded | parent snapshot | `…/🗄️document-archive-load/📥️whole-pack.rs:10` |

So no saved document failed to reopen, but photographs in the document stopped it from being saved: each preview sits in the snapshot and again in the history (more after delete and undo), so 128 KiB previews allow about 30 pictures. Now a browser-saved document holds a preview of at most 16 KiB (longest side 256) and the 1024 px preview lies beside the original by hash. At three copies per picture: 3 pictures about 0.15 MiB, 30 about 1.5 MiB, 100 with a 300 KiB story about 5.4 MiB; the limit is reached near 170 (near 250 without deletes). Hub documents keep the 128 KiB preview. A 300 KiB story cannot arrive in one operation (258 KiB); typing is stored as splices (`EditStory`) and stays small.

Test `📷️picture-import/🧪️tests/♻️reopen` saves and reopens 3, 30 and 100 pictures plus the story through the size check and the browser folder, with a modelled, uncompressed archive, not the real Layout encoding.

### 2. Package export with a missing original

`📦️paged-package.rs` closes the refused read, answers `Missing`, the manifest accepts a link that has a preview, and `layout.export.original-unavailable` is reported. A link without a preview still refuses.

### 3. Clean-up (`🗄️document-originals`)

Documents that keep or show an original are named on it. It is deleted only when none of them is saved in the browser or open in a tab (Web Lock), 7 days after that is first seen; never named means never deleted. It runs once per page, only when documents are saved in the browser. A document whose history holds the original is saved or open, so undo keeps it. Not covered: a link copied into a second document that never showed it, and a document that exists only as a downloaded file.

### 4. Sharp picture cards

`CardImage.window` is the shown part of the source; the canvas node carries `originalWindow` and `documentOriginal` with `grayscale` and `opacity`, and `drawCanvasOriginalV1` cuts the original to it. The canvas reads the 1024 px preview first and the original beyond that.

### 5. WebP

The image card reads still WebP (`semio-framework-pixels-webp`, EXIF turned); originals are kept and exported.

### Also

Preflight no longer reports low resolution from the small preview when the kept original prints at 150 ppi or more. `Cargo.lock` needs the two new card dependencies.

### Run

- TypeScript, passed: document-originals 8, picture-import 11, reopen 2, original-window 2, original-cap 3, ink 10, document-load-effects 15, media-clipboard 10.
- Rust, to run: `semio-s-artifact-layout-card`, `-card-image` (new WebP and window tests; fixtures from `photos-webp-fixtures.mjs`), `-card-model`, `-card-host`, `-layout-engine`, `-layout-engine-export`, `-layout-editor-tests`.
- `repo typecheck` over `R` after this round: 201 errors, none in this lane's files (the `documentOriginal` errors of `layers-session` are gone). The watchdog sent SIGTERM during that run and during the one before it, which stopped before checking.
- Not written: a Rust test for the package fallback.

## Open

- Not seen in a browser.
- Hub documents: canvas reads always fetch the full original (64 MP held, about five photographs sharp at once).
- Off-screen cards also load originals once zoomed.
- The hub keeper has not been run against a hub.
