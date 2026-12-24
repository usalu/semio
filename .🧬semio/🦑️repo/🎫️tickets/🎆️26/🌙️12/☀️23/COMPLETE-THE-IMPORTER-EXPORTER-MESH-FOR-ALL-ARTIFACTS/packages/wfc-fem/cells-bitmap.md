# wfc bitmap cells

Workspace: `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap`, package `semio-s-artifact-wfc-bitmap-bitmap`.

Status: written, NOT compiled and NOT tested (lock of the workspace not refreshed since 16:53; manifests changed 22:13). No cell is done yet.

Tests (all in `…/✳️any/🚪️io/🔀️exchange/🧪️tests/🔬️unit/🦀️.rs`, fixture `…/🔀️exchange/🧫️fixtures/🔣️.json`):

| cell | test | oracle |
|---|---|---|
| import png, gif, bmp, tiff, jpg | a_third_party_picture_becomes_the_exact_sample (jpg: size only) | image |
| import losses | what_the_sample_cannot_hold_is_named, further_gif_frames_are_named | image |
| export png, gif, bmp, tiff, jpg | every_picture_export_is_read_by_the_third_party_decoder_and_imports_again | image |
| export svg, pdf | drawing_exports_are_read_by_third_party_parsers | usvg, lopdf |
| export/import json, txt | text_exports_hold_the_whole_document_without_a_solve | none |
| import is one undoable edit | a_picture_import_is_one_undoable_mutation_batch | none |

Editor: commands exportMedia (format select), loadMediaRequest, importMediaFile (file drop, 4 MiB), en and de.

Matrix fixture: the bitmap row needs export svg and export pdf added (both declared and implemented).

Shared issue: `SemioImageToGif` maps transparent and opaque black to one slot (opaque black turns transparent when both occur). The bitmap export writes black as (0,0,1) and reports it.
