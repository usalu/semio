# playbook cells

## Status
Code and tests written; **nothing compiled or run** (waiting for the Cargo.lock refresh). `mesh-matrix.py` reports playbook `complete`.

| cell | state | note |
|---|---|---|
| md / docx / html / txt / json import and export | written, unverified | leaves + editor commands |
| pdf export | written, unverified | |
| pdf import | n/a | PDF text recovery keeps no headings or lists, so chapters and blocks cannot be rebuilt (in mesh fixture `na`) |

## Layout
Mapping: `…/✳️any/🚪️io/🔀️exchange/🦀️.rs`. H1 = playbook title, H2 = step, H3 = block; each followed by a list of `key: value` attributes (schema field names, no language), then prose (step description, block text). Json is the whole composed `PlaybookSpec`. Txt headings are re-inferred from the `id:` line. Hand-written documents become note blocks; losses are reported in en and de.

## Editor
`exportDocument`, `loadDocumentRequest`, `importDocumentFile` (file picker and drop, 4 MiB) in `✏️editor/🎮️commands/📤️media`, own job factory. Import replaces title and steps as one edit; id, version and schema of the open playbook stay.

## Also changed
- `PLAYBOOK_IMPORT_STDIO_KINDS` / `PLAYBOOK_EXPORT_STDIO_KINDS` (snapshot crate) feed artifact_kind() and io.
- Old DSL-printing txt and snapshot-only json leaves replaced; unused `io_registry` and the `composer.txt/json` capability rows removed.
- Mesh fixture: only the playbook row (`na`).

## Tests (not run)
- `🚪️io/🔀️exchange/🧪️tests/🔬️unit`: round trip for md, docx, html, txt, json over the fixture and the demo; oracles comrak, html5ever, zip+quick-xml, lopdf, serde_json.
- `✏️editor/🎮️commands/📤️media/🧪️tests/🔬️unit`: replacement leaves, data url.
- Fixture: `…/✳️any/🧪️tests/🧫️fixtures/🔁️exchange/🔣️.json`.
- Not covered: the import command through a live editor, serializer/deserializer leaves.

## Shared limit (framework, not fixed here)
A leaf cannot decode an archived `flow` child and a `Deserializer` cannot return child content. So leaf export works only for unedited (genesis) children, and leaf import only when the steps equal a genesis flow; otherwise both refuse with a message. The editor commands have full fidelity.

## Next
After the lock refresh:
`repo cargo … test -p semio-s-artifact-playbook-playbook-inferences --lib` and a check of `semio-s-artifact-playbook-playbook`.
