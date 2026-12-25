# 📋️ stdio-docs cells

State: **done** only with a command and result. `untested` = code written, nothing has compiled it yet.

## Where we are (2026-12-24)
- exchange-table: passed 10 of 10 on the fleet, run 20261224T050257437Z-34714-pnkiss (third-party oracles csv, calamine, rust_xlsxwriter, html5ever, serde_json).
- Document and deck tests: in the coordinator's fleet batch; not passed yet.
- Value, presentation, document hub leaves and media oracle tests: written, not run.

## Exchange crates
| Crate | State | Evidence |
|---|---|---|
| exchange-table (csv, tsv, xlsx, json, html) | done | tests `🔁️exchange/📊️table/🧪️tests/🔬️unit`; oracles csv, calamine, rust_xlsxwriter, html5ever, serde_json |
| exchange-document (md, docx, html, pdf, txt) | untested (manifests ready, waits for lock refresh of 🧿️semio) | tests `🔁️exchange/📑️document/🧪️tests/🔬️unit`; oracles html5ever, pulldown-cmark, zip+quick-xml, docx-rs, lopdf |
| exchange-deck (pptx, pdf, md) | untested (written, proofread; waits for the 🧿️semio lock) | tests `🔁️exchange/📽️deck/🧪️tests/🔬️unit`; oracles zip+quick-xml (pptx, both directions), lopdf (pdf export), pulldown-cmark (md export) |

## Hub cells
| Subset | Format | I | E | Note |
|---|---|---|---|---|
| value | csv, json, xml | existing | untested | export oracles csv, serde_json, roxmltree written; import covered by existing unit and round-trip tests |
| value | tsv, xlsx, html | untested | untested | new leaves; oracles csv, calamine, html5ever |
| document | md, docx, pdf, txt | untested | untested | leaves delegate to exchange-document; losses are not surfaced by the hub leaf signature |
| document | html | untested | untested | new edge: leaves mounted, registered, manifests |
| presentation | pptx | untested | untested | leaves delegate to exchange-deck (`deck_to_pptx` / `deck_from_pptx`); leaf tests rewritten |
| presentation | pdf | untested | untested | new leaves, mounted, in `entries()`, conversions catalog and manifests; import is text only |
| audio | wav | untested | untested | oracle riff |
| audio | mp3 | untested | n/a | import oracle id3; export of raw samples refused: no MP3 encoder |
| video | mp4 | existing | untested | export oracle mp4; import covered by round trip only |
| video | avi | existing | untested | export oracle riff; import covered by round trip only |
| animation | gif | untested | n/a (bytes) | import oracle gif; export yields timing only, a GIF needs pixels, so `encode_gif` refuses it |
| animation | mp4 | untested | existing | import oracle mp4; export is a timing-only track, no oracle |
| animation | gltf | existing | existing | no third-party oracle; round trip only |
| flow | json | untested | untested | oracle serde_json |

## Codec artifacts in scope that need no work here
- idf: n/a, stdio only declares the format; the energy model owns the typed conversion (io-building).
- inventory: n/a, a TypeScript format registry, not a format.
- idml: n/a for the hub; consumed by layout (io-drawing).
- zip: used directly by container packages; no change.
