# Export lane (24 Dec 2026)

**Nothing here is compiled or tested.** Only `rustfmt` parsed the Rust (syntax, no types), the fixtures parse as JSON,
`node --check` passed on the oracle and `tsc --noEmit` on the metadata twin.

`ENG` = `…/✏️editor/⚙️engine`, `X` = `ENG/📤️export`, `E` = `…/✏️editor`.

## Written

1. **Page choice.** `exportPdf`, `exportSvg`, `exportPng` take `pages`: `all`/`alle`, `active`/`aktiv`, or `1-3, 5`. Empty:
   PDF all pages, PNG/SVG the active one. Several PNG/SVG pages: `<document>.png.zip` / `.svg.zip` with
   `<document>-page-NN.<ext>`. A range together with `pageId`, or a page the document lacks, is refused with
   `layout.export.pages-invalid` (EN/DE), checked in the retained job before any work. Report losses cover chosen pages only.
2. **PNG resolution.** `dpi` (72, 150, 300, 600) or `scale` (above 0, at most 16), not both; 72 dpi is one pixel per page unit.
   PNG is compressed by the framework's `PngRowEncoder` (row by row: Sub filter, fixed Huffman or stored, 4 KiB blocks); no
   new encoder. Memory is one row, one 4 KiB page and the compressed output. Refused before work only when a side exceeds
   16384 px. Past the download cap (24 MiB compressed) it stops with the same `layout.export.raster-dimension-limit`; the
   dpi it names is then projected from the bytes so far ("about"), not exact. Pixel painting runs 256 units a turn (was one
   pixel a turn).
3. **Images.** Decoded up to 16 MP (was 4 MP), then reduced in bounded turns to the output's need (PNG: its pixels;
   PDF: 300 dpi; SVG embeds the source, so the unused raster shrinks to one pixel) and to a fair share of the 4 MP budget.
   The sum no longer fails. Loss `layout.export.image-downscaled` for PDF, and for PNG only when the budget forced it.
4. **`action_destructive` kept.** It guards something real: `effects.destructive` makes the MCP gateway and the agent
   route ask a human before an agent writes a file to the user's disk. A person clicking sees no confirmation. The MCP
   catalogue also infers it for every `export*` shell verb and audits a missing declaration (`UnmarkedUserPathWrite`), so
   removing it changes nothing at runtime and fails that gate.
5. Labels "Export PNG/SVG/PDF" in EN and DE; the two hub browser journeys follow.
6. Every new step is one job turn, so cancellation holds inside and between pages.
7. **Progress** of a multi-page export publishes the preview `{"en":"Page 3 of 12","de":"Seite 3 von 12"}`, the form the
   framework uses for its own previews. Not seen in a running shell.

## The export dialog

The argument form stays (coordinator's decision). Defaults are filled in: `Pages` (PDF "All pages", PNG/SVG "Active page"),
an empty `Page range` that overrides it, and for PNG `Resolution` "72 dpi (screen)" to "600 dpi (fine print)", all
localized. `scale` is hidden (agents). A list such as `1-3, 5` is passed as `range`.

Enter: the React staged form had no Enter handling. `buildCommandCategoryTree`
(`🧰️framework/…/🛠️ShellHelpers/🎛️command-registry/🟦️.tsx`, shared file) now runs Execute on Enter in any input of the
form, and no longer draws hidden arguments. Transpiles; not typechecked, not run, no test. The wgpu shell's form was not
checked. On a select field Enter opens the list, as usual.

## Limits: content and large documents

Identifier strings (ids, names, families) stay at 8 KiB. Story text, image previews, link paths, card content and data
text share one budget of 1 GiB (`MAX_LAYOUT_EXPORT_CONTENT_BYTES`); package JSON writes them 1 KiB a turn.

| Where | Was | Now |
|---|---|---|
| export validation: every string | 8 KiB | content budget (ids unchanged) |
| `📤️export` image proxies together | 2 MiB | removed |
| decoded image | 4→16 MP, 512 chunks | 64 MP, 65536 chunks; undecodable or other media: placeholder + loss `image-unreadable` (SVG embeds it undecoded) |
| pages / parents / spreads / pages per spread | 64 | 512 |
| stories / styles | 512 / 256 | 4096 / 1024 |
| items; painted elements (glyphs); path segments | 131072; same; ×8 | 524288; 8 Mi; ×32 |
| JSON fragment bytes / nodes | 64 KiB / 2048 | 4 MiB / 131072 |
| `🔀️interchange` content, output | 8 MiB, 8 MiB | 1 GiB, 256 MiB |
| interchange pages / items / card content / link path | 64 / 16384 / 64 KiB / 4 KiB | 512 / 524288 / content budget |
| package and IDML unpacked (import) | 8 MiB | 1 GiB |

A file past the 32 MiB download cap is refused with `layout.export.output-limit` naming the page (PDF, PNG, SVG), else
`layout.export.file-too-large`. SVG and packages are not reduced to fit.

**Seen, not changed** (none is hit by 200 pages with 100 photos):
- `📂️import-file` `MAX_FILE_BYTES` 8 MiB per file (also import-document and interchange input): larger photos are refused
  on the way in.
- `📋️clipboard/🧠️core` `MAX_ITEMS` 1024 (selection, styles, story runs per copy), ids 4096.
- `🃏️card/…/📐️vector` source 256 KiB, asset 8 MiB: the card is refused and reported, the export goes on.
- `🎞️reserved-import-job` 4096-byte header scan: JPEG metadata is skipped incrementally, so large EXIF is fine.
- `🔀️interchange/📕️pdf` 4 MP per image (PDF import).
- Preflight and render work: no document-size bound found.

## Why 2048 px was the limit

Not render memory: rows were already written one at a time. An authored constant sized to an uncompressed RGBA PNG inside
the framework's 32 MiB segmented download (base64).

## Open

- `exportJson` is still a synchronous reducer that holds the whole document as one string in one turn. Chunking it means
  moving it onto the retained export job (a new export kind); not done. Whether the host bounds that download effect is
  not checked.
- PDF, PNG and SVG plan all chosen pages in memory before writing.
- The page set is now 512 bits; retained work reserves 513 drawing sources (about 4 KiB inline). Whether production grants
  cover the larger quotes is untested.
- `🌎️hub/…/🧩️component/🔣️.json` is left to the coordinator (generated).
- The hub journeys were relabelled, not run, and not adjusted for the form.
- No document schema change was needed.

## Run (crates and tests)

- `semio-s-artifact-layout-layout-engine-export`: lib `options::tests` (`page_choices_name_exactly_the_listed_pages`,
  `resolutions_become_pixels`, `only_a_side_beyond_the_encoder_is_refused_before_work`,
  `progress_names_the_page_in_both_languages`, `page_files_have_stable_readable_names`), `reduce::tests`
  (`pictures_keep_what_the_output_shows_within_the_budget`); `--features testkit --test pages`
  (`chosen_pages_download_as_one_archive_with_readable_names`, `one_chosen_page_is_a_plain_file`,
  `a_multi_page_export_runs_in_turns_and_stops_between_pages`,
  `a_picture_beyond_the_output_resolution_is_reduced_and_reported`, `print_resolutions_download_as_compressed_png` (A4 at
  300 and 600 dpi, slow in a debug build), `a_png_past_the_download_cap_stops_with_the_same_refusal`,
  `a_multi_page_export_names_the_page_it_is_on`), `--test content` (`a_large_preview_and_a_long_story_export_to_every_format`,
  `two_hundred_pages_with_a_hundred_pictures_pass_every_count`; slow in debug), `--test cards`, and the existing lib tests.
- `semio-s-artifact-layout-layout-export-sources` (metadata): `a_multi_page_download_is_named_and_typed_as_a_zip_of_its_page_format`.
- `…-engine-export-primitives` (zip, output), `…-editor-commands`, `E` unit tests, `export-tool-job`.
- Third-party readers: run `--test pages` with `SEMIO_EXPORT_PAGES=<folder>`, then `node T/export-pages-oracle.mjs <folder>`
  (fflate, sharp, node:zlib, pdf.js; pako is not in the repo).

## Files

- New: `X/🧪️tests/🧱️content/{🦀️.rs,🔣️.json}`, `X/🎯️options/{🦀️.rs,🧪️tests.rs,🧫️fixtures/🔣️.json}`, `X/📚️pages/🦀️.rs`,
  `X/🪆️reduce/{🦀️.rs,🧪️tests.rs,🧫️fixtures/🔣️.json}`, `X/🧪️tests/🗂️pages/{🦀️.rs,🔣️.json}`, `T/export-pages-oracle.mjs`.
- Engine: `X/🦀️.rs`, `📜️export-contract-and-state`, `🏗️job-admission-and-close`, `⏭️advance-commit-and-codec`,
  `✅️validate-plan-and-svg`, `📕️pdf-png-and-package-encoding` and its `📦️zip`, `📤️output`, `🎨️faithful-primitives`,
  `🖼️original-image`, `🃏️cards`, `🖼️frame-planning`, `📖️drawing-read`, `🧪️testing`, `📦️packages/🦀️rust/Cargo.toml`,
  two existing raster tests (new field and argument).
- Editor: `E/📤️export-tool-job/{🧵️retained/🦀️.rs,🧾️metadata/{🦀️.rs,🟦️.ts,🧪️tests.rs},🧪️tests/🦀️wire-page.rs}`,
  `E/🎮️commands/{🌄️export-png,🎨️export-svg,📕️export-pdf}` (and its unit test).
- Shared: `E/🔀️args-bridge`, `E/🧱️create-layout-app`, `E/🕹️layout-play-app` (notices), Blueprint `🫧️transient` (one report
  line), `IO/🔀️interchange/{🦀️.rs,🧵️export,🗜️package,📦️idml}`, the framework `command-registry` above, `X/🔣️json` limits,
  `E/🧪️tests/🔬️unit/{🧪️cases.rs,🖼️card-original.rs}`.
