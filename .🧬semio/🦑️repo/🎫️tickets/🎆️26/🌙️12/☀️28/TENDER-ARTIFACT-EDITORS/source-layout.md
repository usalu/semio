# Commercial review in Semio Layout

The commercial review export writes a native `layout.layout` snapshot with editable source-value stories on A4 pages. The project, source format and review notice lead into localized column headings. The headings repeat on later data pages. Long cells use ordinary linked text frames and the existing 20-point tender line grid. The ordinary tender Layout exporter shares this pagination and document construction.

A dedicated `s.tender.layout.commercial-source` data field contains a versioned envelope with the original basename, byte count, SHA-256 digest and canonical base64. The export has no editable Tendering data field. Reopening the source verifies the envelope, source extension, byte length, base64 boundaries and SHA-256. It reads no display stories. Editing a printed figure or caption therefore leaves the original source byte-identical.

The complete Layout has the existing 32 MiB import ceiling. Base64 and page overhead count toward that ceiling. The tests reject unsafe names, hybrid editable Tendering fields, malformed or duplicate source entries, noncanonical base64 and altered source bytes.

All 23 focused tests passed, including commercial publications from real GAEB, ÖNORM, E1S and CRBX sources. The native Layout JSON parser checked both languages, A4 geometry and threaded stories. Ajv validated the attachment envelope against its JSON Schema. Node’s independent SHA-256 and base64 implementations verified the enclosed source. Existing ordinary Layout and graphics tests exercised the shared pagination changes. The final strict application and commercial test check passed using the workspace compiler with dependency declarations skipped. Earlier transient diagnostics did not recur.

```sh
tender='✏️s/🔌️plugins/📑️tender'
node --test "$tender/🧪️tests/commercial-layout.test.ts" "$tender/🧪️tests/commercial-publications.test.ts" \
  "$tender/🧪️tests/pages.test.ts" "$tender/🧪️tests/print-layout.test.ts" "$tender/🧪️tests/precise-pages.test.ts"
```
