# 🚧️ 3D file import cap at channel 27

Not raised: no contained change admits files of a few MB.

| Limit | Value | Where |
|---|---|---|
| Converted model as note text (`MODEL_NOTE_MAXIMUM_WIRE_BYTES`, quotes and breaks 4 bytes) | 30 720 | generation3d `🚪️io`, refused in `📥️import-document` `append_model` |
| Picked payload, a data URL (`GENERATION3D_IMPORT_TOTAL_BYTES`) | 65 536 | `📥️import-document` `admit_payload` |
| One extension request, one contiguous guest allocation (`GUEST_CONTIGUOUS_REQUEST_CEILING_BYTES`) | 65 536 | `⏱️trace/🧮️memory` |

What binds: an imported file is planted in the graph as the text of an `InputNote` (STL and the other mesh formats as converted mesh JSON, STEP as its text). The text is part of the document and of each artifact edit, and every `evaluate` request of the B-Rep extension carries it twice (`input_json`, `dependency_json`), so it must stay below half a wasm page. That is roughly 23 KB of binary STL.

Raising a constant only moves the failure into evaluation. Removing the duplicate from the request would at most double the cap.

What unblocks it: content references end to end.
- `📡️replication/🎮️mutation/🧱️byte-reference` and `🫙️blob-port` exist; only the raster plugin uses them.
- Missing: `Widget::InputContent`, the content feed crate, the extension content store and the shell write door (`flow-extensions-next/11` to `19`, unfinished, app wiring not written), shell delivery `generation3d-next/440` to `444`, hub admission `430`/`431`, and importer operators that read a reference and decode in pages.

See `../content-reference.md` and `../flow-content-evaluation.md`.
