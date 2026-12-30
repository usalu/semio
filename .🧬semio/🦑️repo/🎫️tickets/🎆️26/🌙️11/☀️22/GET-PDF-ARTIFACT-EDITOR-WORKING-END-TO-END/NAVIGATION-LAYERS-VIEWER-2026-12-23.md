# 🧭️ Navigation, layers, attachments and viewer (2026-12-23)

Paths are relative to `…/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base`; P = `✏️editor/🖼️page`.

| Item | Behaviour | Files |
| --- | --- | --- |
| Layers | Painting, hit test, thumbnails and text layer honour the default configuration, OFF, BaseState, OCMD policies and visibility expressions. Layers window: view-only show/hide and a separate default-visibility edit. | P/🧅️layers, P/🗺️scene, P/🧽️redaction, P/🗂️panels, ⬇️lift, ⬆️lower (OCMD round trip) |
| Outline | Bookmark tree: go to, rename, add, child, delete, move, indent, outdent. | P/🗂️panels, P/🧭️navigation |
| Links | Mod+click on canvas, "Follow link" in the text layer; only http, https, mailto leave the app. | P/🧭️navigation, P/♿️text-layer, P/🖐️manipulation, ✏️editor/🫧️transient |
| Attachments | List with name, size, description; add, describe, download, remove. | P/🗂️panels, P/🧭️navigation |
| Pages | Multi-selection: duplicate, rotate left/right, move, extract, delete. The extra picker shows once a page is selected. | P/🔭️view/🖼️thumbnails, P/✍️authoring |
| Viewer | Real pages, thumbnails, zoom, navigation, search, outline, layers, links, attachment download; no document edits. | 👁️viewer, ✏️editor/🫧️transient/🔭️reader |
| Layout | Desktop 20/58/22 with tabbed side stacks; phone uses the framework's single tab strip; tablet equals desktop. | P/🪟️windows, 👁️viewer/🎭️modes/👁️view |

Tests: P/🧪️tests/🔬️unit/🧭️navigation (language-agnostic fixture; outline, rotation, membership and attachments read back with lopdf), 👁️viewer/🧪️tests.

## Unproven or missing
- `/OC` on an image, form or annotation that names an OCMD is still dropped by the lifter.
- Extract of several pages runs in one bounded step (no progress).
- Nothing was checked visually in a browser.

## Runs
- Page editor tests built from sources of 06:35 (test binary run directly): filters `navigation thumbnail strip layouts text_layer redaction` 22 passed, 0 failed. Whole crate 152 passed, 4 failed, none in these items: `a_double_click_on_a_run_opens_its_field_in_the_overlay`, `printing_hands_the_host_one_svg_per_page`, `text_and_svg_export_carry_the_page_words`, `arrangements_restack_duplicate_and_align_without_changing_paint`.
- Viewer: `viewer::pdf17` (`nav-viewer3.log`) and the thesis text-layer budget test (`nav-thesis.log`) were queued behind other builds and have **not** run. The two fixes they check: the viewer's attachment download is classified as an interactive job; "Follow link" rows are now rows of `text_layer_lines`, so they count toward the window node budget (103 rows against 99 lines before).

## Follow-up: closing the unproven items

- `/OC` on images, forms and annotations is kept on import and save (group or OCMD property list); policies and `/VE` are evaluated. PDFium agrees on forms and images in all four views (`📜️membership-oracle.py`); MuPDF differs on `/VE` and `/P`; neither applies annotation `/OC` properly.
- Search, listing, handles and nudge ignore hidden objects (`page::visible_objects`, view layers in `🖐️manipulation`).
- Destinations (XYZ, Fit, FitH, FitV, FitR, FitB, FitBH, FitBV) frame the named place. This needed `Canvas2dFramePin` in the shared canvas framing (Rust and TypeScript). Checked with `🧪️destinations.json` and PDF.js (`📜️destinations-oracle.mjs`, 17/17); shared framing fixtures in TypeScript 22/22. The Rust framing fixture tests have not run.
- Multi-page extract from the thumbnail strip runs as the retained `extract-pages` work (progress, cancel).
- Editor suite, sources of 07:55: 159 passed, 3 failed. `search_and_listing_skip_what_the_view_hides` was a test error (search spans all pages; page 2 "SECOND" contains "ON"), fixed, not rerun yet. The two `carry_export` failures are outside these items.
- Tablet layout (replaces "not done"):
  - Declaration: a named layout whose id is the device class or ends in `-<device>` (existing manifest schema). `ShellHost/🖥️device-layout` seeds it, falls back to `defaultLayout`, and on a device change reseeds only an untouched seed.
  - PDF editor, PDF 1.7 kit and viewer declare `pdf-tablet` / `pdf-viewer-tablet`: page beside one tab pane; maximizing the page collapses the pane. Touch sizes are the framework's coarse-pointer styles, not checked visually.
  - Tests: `🧪️tests/🖥️device-layout-seed` 4 passed (1024×768 is desktop by the shared width policy, 768×1024 tablet, 375×812 mobile, rotation); React package `tsc` clean before the test file was added.
  - wgpu: prepared as `🖥️wgpu-device-layout-seed.py`, **not applied** until the editor is served. The plugin's Rust layout changes are not compiled yet.
