# 🛟️ File fidelity: open, edit, save (stage `Z/fidelity`, 2026-12-22)

Method: source reading of the live tree (none of the affected files is in `stage-full`). **Nothing was compiled or run in Rust.** "Code" = the behaviour follows directly from the cited lines; "inferred" = depends on how a spreadsheet application reacts, not tried. Line numbers are the live, unfixed tree.

Paths: `B` = the XLSX base subset, `XML` = `stdio/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base`, `ZIP` = `stdio/🎒️zip`.

## How a workbook travels

- Open: ZIP (`ZIP/…/🔍️inspect-decode-and-sniff`) → OPC (`ZIP/📦️opc` `decode_opc`) → every XML part into a logical tree, other parts as bytes (`B/🚪️io/📥️import/🧩️deserializers:21`). Larger files take the paged twin `B/🚪️io/📥️import/🔁️controlled`.
- Edit: typed mutations patch the trees.
- Save: every XML part is re-serialized, content types and relationships are regenerated, the archive is rewritten (`B/🚪️io/📤️export/🧵️serializers`).

**Preserved by this design (code):** all unmodelled parts and their relationships (charts, drawings, pivot caches, comments, threaded comments, VBA, custom XML, external links, printer settings), `extLst`, x14/x15, `mc:AlternateContent`, styles, themes, indexed colours, `date1904`, rich text and phonetic runs that are not edited, number spellings of untouched cells, defined names, tables, validations, conditional formats, merges, document properties. Data descriptors, ZIP64 reading, duplicate members and unsafe names are handled (refused where unsafe).

**Normalized (not data):** ZIP member order and metadata, deflate level, comments/namespaces inside `[Content_Types].xml` and `.rels`, attribute quoting and wrapping.

## Loss and corruption cases

| # | Severity | Case | Evidence | State |
| --- | --- | --- | --- | --- |
| 1 | High (code; damage report inferred) | A value replaces a formula; `xl/calcChain.xml` still lists the cell, which Excel reports as damaged | no `calcChain` handling anywhere in `B` | fixed: stale entries pruned on save, empty chain part removed |
| 2 | High (code) | Rename sheet left defined names, conditional-format and validation formulas, internal hyperlinks, chart series and pivot sources pointing at the old name | `B/🧬️schema/🧬️mutations/🧮️recalculation:305` rewrites cell formulas only; `canonical-edit` `rename_sheet_plan:1272` | fixed |
| 3 | High (code) | Rename accepted names Excel rejects (`/ \ ? * [ ] :`, >31, case-only duplicates) | `rename_sheet_plan` had no validation | fixed; insert shares the check |
| 4 | Medium (code) | Literal CRLF in text was written back as `&#13;` + LF, changing cell and custom-XML values | `XML/🚪️io/📝️text/📸️snapshot:221`, `:569` | fixed (XML 1.0 §2.11, §3.3.3) |
| 5 | Medium (code; Excel trim inferred) | Edited or constructed text with edge spaces lacked `xml:space="preserve"` | `B/…/🧮️cell-nodes:8,45`, `rich-text.rs:15`, `🏗️construction:101` | fixed |
| 6 | Low (inferred) | A replaced rich-value cell kept its `vm` metadata | `cell-nodes` `rebuilt_cell` | fixed |
| 7 | High (inferred) | Editing a table header cell does not update `tableColumn@name`; Excel repairs the table | no `tableColumn` handling in `B` | **open** |
| 8 | High (code; damage inferred) | Removing a sheet leaves global defined names, chart series, validations and pivot sources pointing at it (cell formulas become `#REF!`) | `🗣️vocabulary/📑️sheet-metadata:14-44` only reindexes `localSheetId` | **open**: `removal_metadata` also proves the undo slot, so it needs the sheet order on both sides |
| 9 | Low | A rich shared string edited as plain text puts the whole value in the first run and drops phonetics | `rich-text.rs` | open (by design) |

## Legal files that were or are refused

Fixed: UTF-8 byte order mark in any XML part (`XML …/📸️snapshot:756`, document cursor `new`; `str::trim` keeps U+FEFF); non-ASCII XML names in custom XML (`lexemes:102`, ASCII only); ZIP folder records (`ZIP/📦️opc` `decode_opc` asked them for a content type).

Open:
- A sheet or other part larger than 32 MiB, or more than 8192 members, on the paged route (`NATURAL_SOURCE_TOOL_CONTRACT`, framework `🧵️reserved-tool-job:73`; `controlled` `begin`), and sources above 16 MiB (`XLSX_PAGED_NATURAL_SOURCE_MAXIMUM_BYTES`). Real large workbooks exceed this.
- VML with unclosed `<br>` as Excel writes for some form controls (inferred): `.vml` is parsed strictly as XML (`📸️snapshot` `xlsx_part_is_xml`).
- Part names whose case differs from the relationship target (OPC names are case-insensitive; lookup is exact).
- UTF-16 XML parts.

## Hostile input

| Input | Before | Now |
| --- | --- | --- |
| Deeply nested XML | unbounded recursion (`parse_node`, stack overflow) | refused above 512 levels, both parsers |
| Zip bomb | `inflate_raw` unbounded on the whole-buffer route; declared total unbounded on both | inflation stops at the declared size; total declared ≤ 512 MiB |
| Huge ZIP64 offsets | `off + n` could wrap on wasm32 and panic | checked |
| Entity expansion | custom DTD entities are refused (`lexemes:30-38`) | unchanged, safe |
| Path traversal, duplicates, truncation, CRC | refused | unchanged; truncation law added |

Open gaps:
- Open refusals are English only (`XlsxError`/`OpcError`/`ZipError` `Display`, wrapped into `MediaError::Payload`); **no German message**. An encrypted or legacy `.xls` file reports a ZIP signature error. Needs a typed, localized refusal at the natural-file port.
- XML tree memory is many times the text size; 512 MiB expanded can still exhaust wasm32. The paged route's 32 MiB per member limits it there.
- Recalculation over huge ranges and the array-group scans were not audited.
- The TypeScript XML twin does not yet have the BOM, line-end, name and depth rules.

## Staged changes (`Z/fidelity`, 15 files, none shared with `stage-full`)

- `XML`: `📸️snapshot/🔤️lexemes`, text snapshot codec, `🧵️document-cursor`
- deflate zlib `🔓️inflate-and-zlib-frame`; ZIP `inspect-decode-and-sniff`, `byte-primitives-and-text`, `📦️opc`
- `B`: `controlled` import, serializers, `cell-nodes`, `rich-text.rs`, `🏗️construction`, `canonical-edit`, `🔬️canonical-save-laws`, new `🧫️fixtures/🛟️fidelity/🔣️.json`

Fixtures come from `T/fidelity-fixtures.py` (handcrafted XML, no outside workbooks); openpyxl 3.1.5 opened every input and expected package. The four new Rust laws check saved output with the `zip` and `quick-xml` crates. `rustfmt` parses every staged file; types and signatures were checked by reading only.

## Verification still to run

- `-p semio-s-artifact-stdio-xlsx-base --test canonical_save_laws --test mutation_laws --test array_mutation_laws --test formula_mutation_laws --test mounted_store --test editor_laws`
- `-p semio-s-artifact-stdio-xml -p semio-s-artifact-stdio-xml-schema -p semio-s-artifact-stdio-xml-tests`
- `-p semio-s-artifact-stdio-zip -p semio-s-artifact-stdio-zip-opc -p semio-s-artifact-stdio-zip-tests`
- `-p semio-s-artifact-stdio-deflate-zlib -p semio-s-artifact-stdio-deflate`
