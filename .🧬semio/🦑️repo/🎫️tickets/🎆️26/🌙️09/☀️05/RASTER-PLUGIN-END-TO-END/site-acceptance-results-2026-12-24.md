# Acceptance run on variant 2 (port 6177: host-crossing patch + turn budget), 2026-12-24

Built-in browser, 1024×768, `http://127.0.0.1:6177` (own storage). Test images were generated in the page and handed to the app's own file input (formula: r=(7x+3y)&255, g=(x^y)&255, b=(xy>>4)&255, a=255). Exports were captured in the page, nothing was downloaded.

## Photo import

| Size | Result | Visible | History | `backbone` message | Survives reload | Undo | PNG export equal |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 500² PNG | **works** | ~2 s | "Add asset image-in-asset…", Check In 1 | yes | **no** | not tried | **not compared** |
| 1000² PNG | **works** | about 30–40 s (progress + cancel shown; first backbone message 8 s) | yes | yes | not tried | **works** (Edit › Undo) | not compared |
| 3900×3000 PNG | **fails**: plugin crashes ("Plugin Recovery") | – | – | – | – | – | – |
| 3000² PNG, 12 MP JPEG | not tested (this build lacks the image-limits patch: 12 MP is expected to be refused) |

Import commits, although a brush stroke does not.

**Reload of a document with an imported image fails.** Stored (2,050,093 bytes), then:
`[os-shell] a folder read-back could not be restored … plugin.document-load.failed: document archive parent hydration stood still for 30 s in RetireHistory while its turns spent fuel: hydration[phase=RetireHistory record=0 operation=0 edit=2 fold_completed=7 … completed: 9, total: 9 … fold_job=none]`, and on the second try `plugin.document-load.other-document: the persisted pair holds document X, not X` (identical ids). The page shows "This document was attached to the folder … Reconnect folder"; reconnect replays and ends without the image.

**Crash at 3900×3000:** `WorkLimit: original close demand exceeds the remaining Source grant: demand release_bytes 1572864 … maximum_release_bytes 441858` (version 1: grant 1,526,592).

The first PNG export after the 500² import produced no file and showed "Document restore failed: “Editor” could not be loaded: the previous document is unchanged." On a layer-only document PNG export works.

Each import shows the notice "stays on this device and will not sync: … at most 258048 [bytes]", which means nothing on a site without sync.

## Commands without strokes

| Item | Result |
| --- | --- |
| Add layer (Actions › Add Layer), duplicate (⌘J), group (⌘G) | **works**, history rows |
| Blend mode (Multiply), opacity 0.5 | **works** (two "Set layer" rows); effect on pixels not compared |
| Undo (⌘Z, three times), history list | **works** |
| Reload after these layer edits | **works** (layers and history back) |
| Layer list after grouping | **fails**: the Artifact tree is empty until the group is undone |
| Catalogue entry "pixel" (click) | nothing happens |
| Export Document | **works** (`.semio-archive`, 1,051,177 bytes) |
| Export SVG | **works** (13,860 bytes; content not checked) |
| Export PNG | **works** on layers only (11,992 bytes); pixels not compared |
| Export parameters | the panel presets Width, Height and Scale to "1"; the output size was not checked |
| SVG import | not offered by "Import Image" (its accept list has no SVG) |
| Text | no text layer kind or tool found |
| Filters (adjustment layers), masks, merge, flatten, shadow, outline | not tested |
| Import Document (archive round trip) | not tested (needs a file from disk: list for the user) |
| German | **works** (menus, panels, settings); the layer name "Background" stays English |
| Keyboard | ⌘J, ⌘G, ⌘Z work; B needs canvas focus (coordinator's finding) |

## For the user

Importing real files from disk (photos, the 12 MP JPEGs, an exported archive) has to be done by hand.
