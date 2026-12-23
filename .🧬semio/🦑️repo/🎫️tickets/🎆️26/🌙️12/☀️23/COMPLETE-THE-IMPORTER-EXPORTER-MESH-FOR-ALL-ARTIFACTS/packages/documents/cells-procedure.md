# procedure (`📜️imperative`) importer/exporter cells

State (2026-12-23): all code, tests and the fixture row are written. **Nothing is compiled or tested yet**: `📜️procedure/Cargo.lock` is not refreshed (no `exchange-document` entry). `mesh-matrix.py` reports the artifact complete (declared and mounted only).

## Decisions
- The document content lives in the composed `flow`/`text` children, so every format except the registry json leaf works on the scene (steps and variables), not on the two child handles of the parent snapshot.
- Readable form: variables are an unordered list `name = <json>`, steps an ordered list of kinds, parameters and control bodies (`slot:`) nested below. Step ids are renumbered on import (notice `procedure.step-ids-dropped`); other text is reported (`procedure.content-ignored`).
- The registry json leaf stays the exact parent snapshot. The editor's json file is the whole procedure (`schema`, `path`, `seed`).
- Registry imports can only name a program whose children are derivable (empty or bundled demo); other content is refused, not dropped (framework gap: a deserializer cannot emit child content). The editor import is the full path.
- One kinds pair `PROCEDURE_IMPORT_STDIO_KINDS`/`PROCEDURE_EXPORT_STDIO_KINDS` in the snapshot crate.

## Cells
| Format | Import | Export |
|---|---|---|
| md | written, untested | written, untested |
| docx | written, untested | written, untested |
| html | written, untested | written, untested |
| txt | written, untested | written, untested |
| json | written, untested | written, untested |
| pdf | n/a: pdf keeps positioned text lines only, so the nesting of control bodies and slots cannot be recovered | written, untested |

## Where
Under `…/📜️procedure/🏅️standards/🔖️1/🪆️subsets/✳️any/`:
- mapping `🚪️io/🔀️exchange/🦀️.rs`; tests `🚪️io/🔀️exchange/🧪️tests/{🔬️unit,🧫️fixtures}` (oracles comrak, html5ever, zip + quick-xml, lopdf, serde_json)
- leaves `🚪️io/{📥️import/🧩️deserializers,📤️export/🧵️serializers}/🗿️artifacts/*`, composition and registry `🚪️io/🦀️.rs`
- editor `✏️editor/🎮️commands/📤️media/🦀️.rs` (`exportDocument`, `loadDocumentRequest`, `importDocumentFile`, EN/DE), wired in `✏️editor/🦀️.rs`; route fixture and unit test extended
- mesh fixture row: `import pdf` moved to `na`

## Next
After the lock refresh, one batch: test the `…-procedure-schema` and `…-procedure-editor` crates, then fix. Unverified assumption the tests will check: the exchange codecs return nested lists from md, docx and html without losses.
