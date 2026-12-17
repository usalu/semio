# Reserved Paste Text Materialization

The staged materializer reserves the UTF-8 length already certified by the parser, writes bounded ASCII windows or Unicode scalars into that allocation, and transfers the resulting String once. The reserved worksheet child can now pass that text into the exact qualified cell as an `XlsxCellValue::InlineString`. It rechecks the held packet route and the worksheet's Store revision before decoding or transferring the value.

A cancelled decoder closes its held character and releases only its own remaining string allocation before the worksheet probe is closed. A successful transfer leaves only decoder metadata for cleanup. The returned string stays with the typed cell, and a second transfer is refused.

## Verification

- `20261212T231311466Z-17311-0hr13c` ran two fixture tests. It matched Python on the exact decoded bytes for 454 JSON encodings across three source page widths. Each nonempty value used one reported allocation of the verified length. The fixture also exercised held Unicode scratch, source mismatch, one-byte-short allocation and release grants, cancellation, and repeat transfer refusal.
- The same run exercised the text handoff for a routed worksheet cell within the modeled eight-unit Work limit. The resulting inline string retained the correct row, column, route episode, and worksheet presence. The packet cell remained held through materialization and decoder cleanup.
- The exact framework and worksheet candidate hashes are recorded in `🗑️generated/json-text-materializer/inputs.json`. These tests use modeled Store and allocation interfaces around the staged source. Native Cargo and mounted edit execution remain unverified.

Object cells containing formulas or errors still need a bounded member decoder and formula translation. The materialized text and fixed cells still need the exact Store mutation receipt before the route can acknowledge the edit.

The earlier 3,701 MB parent-growth request disappeared from the latest queue snapshot. The 2,048 MB installer remained live and queued. One capacity sample judged the worksheet check a fit with 101 MB spare. The command had not yet reported a grant at that sample. The full English and German browser session still lacks a current published session and preview. [Scheduler ownership](mcp-install-growth-ownership-dec13.md), [browser readiness](full-s-browser-readiness-2309.md).
