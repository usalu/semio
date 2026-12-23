# Slice: large workbooks, save in turns, paste in turns (2026-12-23)

Stage `/private/tmp/claude-501/s/120007659144/scratchpad/feat-large` (`tree/`, `base/`, `base.sha256`, `registration.md`). Layered over the merge agent's `features/tree`, `next/a/tree` and the live tree. **No Cargo was run; only this note was written to the live tree.**

## The 50 MB / 1 000 000 cell target is not reached

A workbook of 1 000 000 filled cells does not fit the 512 MiB component, and no limit change can make it fit. The estimate comes from the data structures, not from a measurement of a running component:

| Held per numeric cell `<c r="A1" t="n"><v>1234.56</v></c>` | Bytes (about) |
| --- | --- |
| `c` node in its row page (`XmlNode`), name, attribute vector of two, four short strings | 250 |
| child page of `c` with the `v` node, name | 170 |
| child page of `v` with the text node, text | 170 |
| source XML kept for a byte-exact save | 40 |
| **total** | **about 620** |

1 000 000 cells: about 590 MiB, more than the component. Measured with openpyxl: 1 000 000 numeric cells are 6.9 MiB of file and 37.7 MiB of XML; estimate 693 MiB, refused. A 50 MiB file of cells would be about 6.5 million cells.

**Real limits now** (`budget`): file <= 128 MiB, and `2 x file + binary parts + 18 x XML <= 448 MiB` (512 less 64 for program, stack and views).

| Workbook | Verdict |
| --- | --- |
| 100 000 numeric cells (0.7 MiB, 3.7 MiB XML) | opens, about 68 MiB |
| about 600 000 numeric cells (about 24 MiB XML) | the practical ceiling |
| 1 000 000 cells | refused |
| 50 MiB, mostly pictures, 4 MiB XML | opens, about 218 MiB (refused before this slice) |
| 50 MiB of cells | refused |

Cell capacity did not grow. The old limits (16 MiB file, 32 MiB output) admitted up to 32 MiB of XML, which by this estimate exhausts memory on dense sheets. Reaching 1 000 000 cells needs a compact cell store in place of the element tree (row arrays of typed values with shared attribute names, the tree materialised only for edited rows). That is a redesign of the XLSX snapshot, mutations and projections and was not attempted.

## Limits found and what was done

| Limit | Where | Why it exists | Now |
| --- | --- | --- | --- |
| 16 MiB paged source | XLSX controlled importer | archive is gathered in the component | 128 MiB |
| 32 MiB retained import output | `NATURAL_SOURCE_TOOL_CONTRACT`, twice | bounds what a decoder keeps | 256 MiB; XLSX admission is stricter |
| 32 MiB segmented download | plugin media, actor segmented-download (Rust, TS, fixture) | output pages live in the component | 128 MiB |
| 512 MiB total zip expansion | zip `admit_zip_expansion` | bombs | unchanged, plus ratio: at most 16 MiB + 200 x compressed |
| 512 MiB paged transport, 512 MiB linear memory | natural-source gate, `.cargo/config.toml`, wasmtime | component memory | unchanged |
| 120 s Save deadline | wgpu `peer.rs` | stuck exports | 900 s |

Not examined, and able to stop a large document earlier: persistence and hub size limits of the stored snapshot, `max_decoded_items` 8192 members, non-paged command payloads, clipboard text capacity, MCP export, projection and window budgets.

## Refusal

The package directory is read and the sizes are decided before anything is inflated. The message names the file size, unpacked size, estimated need and limit in English and German and says the file was not changed; nothing writes to the picked file. React refuses an over-ceiling file before reading a byte (the Open command now states `maximumBytes`). In the guest the decision needs the file bytes in memory (the directory is at the end of the file).

## Save and export in turns

- Framework: `NaturalFileEncodeCursor`, `STEPPED_NATURAL_FILE_EXPORT`, retained job `NaturalFileExportJob` on `export-media:artifact:native`: 4 KiB pages, a checkpoint every 64 turns, cancel between turns.
- XLSX: `XlsxSaveCursor`: member by member, 64 KiB deflate chunks, changed parts written 512 XML nodes a turn (`XmlTextSteps`, byte for byte the whole writer), unchanged parts from the held bytes.
- Single turns that remain: opening the writer (authority check, clone of the content-type and relationship tables, calculation of formulas without results, pruning a stale calculation chain, which projects the workbook) and validating a changed XML part.
- The writer's buffers (one member's compressed bytes, one chunk) are not declared to the retained allocation ledger.
- The finished archive is held in the component as pages until the host has taken it.
- The job has no host clock: a volatile formula without a stored result is calculated without one.
- The one-turn `encode_natural_file` remains for MCP and the guest natural port (`produce_media`).

## Paste in turns

- Framework: `PasteSteps`, `ArtifactEditor::paste_steps`; the clipboard work runs one step a turn, publishes progress, cancel commits nothing, one emission so one undo step.
- XLSX (base, strict, transitional; Strict and Transitional saves check conformance before the writer opens): **only plain text** (tab separated, no quoted field) over 200 lines, to a single cell, not transposed; paste special included. A copy made inside semio (native packet) and HTML tables are still pasted in one turn: their formulas, merged areas and cut ranges span rows.
- Each block is an ordinary paste, so it projects and recalculates the sheet once per block: total work grows with blocks x sheet size.

## Checked

- Python (openpyxl, zipfile): memory admission oracle (generated 100 000 and 1 000 000 cells outside the repository, 6 cases agree), stepped paste oracle (7 sampled cells; the fixture was generated by it).
- bun: the over-limit notice text (scratch extraction, 1 test). `tsc`: no errors in the three edited TypeScript files (225 errors elsewhere in the mirror).
- `rustfmt` parses all staged `.rs`; staged JSON parses; no path over 256; no drift against the sources at the time of writing.

## Not run

All Rust compilation and every Rust law (stepped save equals whole save, large member over many turns, stepped XML writer, admission cases, stepped paste), the browser, wgpu, Excel, any memory or time measurement. There is **no law for the retained export job or the clipboard work's turns**: both need the framework's job harness. They follow existing retained patterns but were written without a compiler and should be expected to need fixes.

## Targets

- `cargo check -p`: `semio-framework-deflate`, `semio-s-artifact-stdio-xml` (and its snapshot package), `semio-s-artifact-stdio-zip`, `semio-plugin-decl-natural-file-media`, `semio-plugin-decl-app`, `semio-plugin-decl-surface`, `semio-plugin-builder`, `semio-plugin-instance-surface`, `semio-plugin`, `semio-s-artifact-stdio-xlsx-base-model`, `-base-io`, `-base-clipboard`, `-base`, `-strict`, `-transitional`, the wgpu renderer (native)
- `cargo test`: `-base-io --lib the_shared_cases`, `-base-clipboard --lib a_stepped_paste`, xml snapshot `stepped_writing`, `semio-s-artifact-stdio-xlsx --test base_io_laws`, the actor segmented-download laws
