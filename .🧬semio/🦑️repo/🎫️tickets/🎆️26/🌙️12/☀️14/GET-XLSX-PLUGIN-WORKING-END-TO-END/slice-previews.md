# Slice: rich previews (2026-12-23)

Stage `/private/tmp/claude-501/s/120007659144/scratchpad/feat-previews` (`tree/`, `base/`, `stage.json`). Its bases are the `features-large` files, because the preview lane lives there and not yet in the live tree. It lands after the first landing. Nothing compiled.

## Survey

| Surface | Live tree today | `features-large` | With this stage |
| --- | --- | --- | --- |
| Files on this device | names only | XLSX card on a button press | plus a miniature per row, prepared on sight |
| Spaces browser | spaces, no documents | same | same |
| Search, command palette | icon and title | same | same |
| Tabs, hover, link embeds, export dialogs | no document picture; no recent list and no link embed found | same | same |

- Plugins offering a preview: XLSX only (`features-large`, by a2c83, `slice-files.md`). Images, PDF and 3D offer none. `ui/row-thumbnail` makes a 16 x 16 PNG of pixels; no importer of it was found.

## Design: extend the existing lane, add no second one

- Contract `semio.artifact-preview.v1` on `document_query`, domain neutral: title, facts, section names, a styled table, a text alternative (en, de); paged, cancelable, keyed by revision.
- XLSX fills the table from the first visible sheet, 20 rows by 12 columns (was 12 by 8), with formats and stored values; rows are dropped from the bottom until the preview fits 64 KiB. Nothing is recalculated beyond missing results of the shown cells (as `features-large` did).
- Cache: local only, by the digest of the stored bytes and the language. In memory 64; on the device the latest 16 through the shell's storage port. Never synced.
- When: on first sight for the first 8 listed files, one after another, cancelable, never blocking; on request for any file. Saving changes the digest, so the next sight prepares the new one.
- Alt text: the miniature is an image named by the preview's `text`.
- Framework touch: the preview module (limits, kept cache), the files list, one line in the transfer scope, the schema.

## Checks

- openpyxl oracle rewritten and run: 218 cells agree.
- bun: artifact preview lane 5 of 5 (limits, kept cache). The three TypeScript files parse; not type checked. Rust parses with rustfmt only.
- Not run: browser, Rust laws (`preview` in `xlsx-base-print`, `artifact_preview` in `plugin-decl-app`).

## Open

- Other kinds: images and PDF pages need a `picture` member (bounded PNG with alt text) in the contract before their plugins can answer; 3D likewise from the software viewer.
- Other surfaces: tab hover and search results can read the same cache; space documents have no list to show them in yet.
- Preparing on sight loads the owning plugin and, for a closed file, a throwaway instance. Measure it in the browser; if it slows the shell, restrict it to kept previews.
- wgpu shows no preview.
