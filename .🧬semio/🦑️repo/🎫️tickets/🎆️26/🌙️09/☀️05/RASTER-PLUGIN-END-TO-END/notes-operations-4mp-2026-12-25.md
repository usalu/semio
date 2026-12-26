# Merge down, flatten, resize, transform on page 6194 (2026-12-25, core c465d1cc…)

Separate headless Chrome 159, one run per cell, seconds from the click until the browser's renderer processes are quiet. Canvas drawing runs in software there.

| Operation | 700×700 | 2000×2000 (4 MP) |
| --- | ---: | --- |
| Import (first layer) | 3–4 s | 15–18 s |
| Rotate 90° | 2 s | 27–28 s (two runs) |
| Undo of the rotate | 4 s | 26–28 s |
| Resize image (to 70 %) | 10.2 s | 29 s |
| Undo of the resize | – | 19 s |
| Merge down | 25.2 s (two 700² layers) | **plugin crashes after 151 s** (700² onto 2000²) |
| Flatten image | 25.2 s (two layers) | **refused after 132 s** (`completion-unconfirmed`, one layer) |

One run with two 2000×2000 imports ended with only one usable layer; the cause of that was not captured.

## The crash

`memory allocation of 85341788 bytes failed`, then `plugin.actor-trapped`; every later action is refused. Stack (names from `function-names-03-21.txt`): `Vec<u8>::reserve` ← `print_document_pack` ← `ChildComposition::document_archive` ← `arm_read_document_archive`. So it dies while **saving** the document after the merge, not while merging.

`print_ops_log` (store, `📝️text/🗒️text-files-parsed-document-and-ops-log`) builds the whole history as one `String`; an image carried by an edit (import, merge, flatten, with its inverse) is in it as text. A growing string needs the old and the new buffer at once. The guest already uses 332 MB of its 512 MB budget after one 4 MP import.

Not checked: that flatten's refusal has the same cause (its allocation line was not captured).

## Where rotate's time goes

About 21 of 28 s is the page thread in the engine module's `renderFrame` (software drawing in the headless browser); the plugin worker is busy about 3.5 s. With a graphics card these numbers should be much lower: not measured. Resize: the worker is busy about 3 s, the page thread was not sampled.

## What would fix it

Larger runs or a time bound do not help here. The history has to stop holding image bytes as one text: store image content once by its digest and let edits refer to it, or write the archive in pieces instead of one buffer. Both change the shared store. Not done.
