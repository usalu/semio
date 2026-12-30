# Wave 3 content: comparison, alternative text, Arabic font files (2026-12-24)

Apply from the repository root, in order, with `patch -p1`: `1-document-compare.patch`, `2-alt-text-accessibility.patch`, `3-arabic-font-substitution.patch`.
Checked on a copy of `🧱️base` taken from the live tree: all three apply in sequence with `-F0`, and the result equals the work copy.
`B` = the `🧱️base` subset, `P` = `B/✏️editor/🖼️page`.

## Not verified: compilation

No cargo command was run (the gate had a running job and a queue of about seven; a cold check of a copied workspace did not fit the free disk of 15 GB).
All changed Rust files pass `rustc -Z parse-crate-root-only` (pinned nightly, edition 2021). Parsing proves no types, borrows or imports.
Expect to fix compile errors in the glue on the first check. The in-repository Rust tests below have never run.

## 1 Document comparison

- New window "Compare" (`pdf.compare`), openable from the window menu of the 1.7 editor; not in a default layout.
- "Compare with PDF…" picks a file with the merge picker. `CompareWork` runs decode, words per page (one page per step), page alignment (one row per step), word comparison (one page pair per step), with stage names and cancellation.
- Differences: text added, removed, changed; page added, removed. Activating a row goes to the page and highlights the text objects. A removed page or removed text marks the nearest current place only.
- The report lives in the view transient (new field `comparison`), at most 100 rows.
- Limits: words are compared in painting order; moved text shows as removed plus added; images and formatting are not compared; after an edit the highlight can be stale until the next comparison. The 1.7 kit subsets declare the tools and run them in one turn, but get no window.
- Also: `ImportJob` now decodes through the shared `SourceJob`.

Tested: the pure diff core against `🆚️compare/🔣️.json` with a standalone harness, 3 of 3 cases; jsdiff (`📜️oracle.mjs`) agrees on added and removed word counts.
Unproven: whether a retained work's `DispatchAction` reaches the view action, argument size limits for the report, stage display in the host, the highlight on screen.

## 2 Alternative text and accessibility check

- New window "Accessibility" (`pdf.accessibility`): title and language inputs, findings (no title, no language, not tagged, figures without alternative text, images outside any figure per page), one alternative text input per `Figure` or `Formula`, and "Show page".
- `set-alt-text` changes only the `Alt` entry of the element (`SetObjectValue`), so the tree keeps its shape. `RoleMap`, `MCR`, inline elements and page mapping by `StructParents` are handled.
- It does not tag untagged documents, and it shows the page of a figure but does not select the image.
- Images inside form XObjects and marked content with a named property list are not followed.

Tested: the structure module against stub types, 3 of 3 (read, edit and remove, inline element); pdf.js (`📜️oracle.mjs`) reads the fixture `📄️tagged.pdf` as expected.
Unproven: the lift of this PDF into the snapshot (`catalog_extra`, `objects`), survival of the edit through both Save routes (the Rust test `♿️accessibility.rs` covers the full encode only), the panel.

## 3 Arabic in font files

Already in the tree before this wave: bidirectional ordering, Arabic presentation forms, Hebrew through the bundled face, Arabic through a document font or font file whose character map has the presentation forms.

Added: a font file that reaches the joined forms only through `GSUB` (`init`, `medi`, `fina`, lam-alef through `rlig` or `liga`) now gets those glyphs named in `ToUnicode`, so the existing shaper can type with it.

Still refused, on purpose: harakat, niqqud and other combining marks, direction controls, and every script that `needs_shaping` lists. No mark positioning (`GPOS`) exists, and no OCR was attempted.
Still limited: a font file is applied to an existing text run, so a font without the glyphs of that run (an Arabic-only font on Latin text) is refused. Fonts that compose a letter from several glyphs stay refused.

Tested: the `GSUB` reader against the synthetic fixture (plain and extension lookups, every truncation) with a standalone harness; opentype.js agrees on the plain table (it does not resolve extension lookups).
On `DejaVuSans.ttf` with the presentation forms hidden from the character map, all 15 derived glyphs equal the font's own character-map glyphs; on Arial the derived glyphs are those Arial's `GSUB` names (shared shapes, so not always the character-map copies).
Unproven: duplicate `ToUnicode` codes (one glyph for two forms) through the writer and reader, and the embed path end to end.

## To run

- `page-editor-tests`: `compare`, `accessibility`; fonts crate: `substitution`; the existing view action, window, transient and unicode-text tests.
- Oracles: `node` on each `📜️oracle.mjs` under `B/🧪️tests/🧫️fixtures/{🆚️compare,♿️accessibility,🔀️substitution}` (passed from a scratch copy).
- No `Cargo.toml` changed. New window kinds and actions may need the descriptor regenerated.
