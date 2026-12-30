# Text in every script in the PDF editor (2026-12-22)

## What changed for the user

| Text | Insert | Change existing text | Font used |
| --- | --- | --- | --- |
| Latin Extended, Greek, Cyrillic | yes | yes | URW Nimbus in the run's style (sans, serif, mono; bold; italic) |
| Chinese, Japanese, Korean | yes | yes | Noto Sans CJK SC subset |
| Hebrew letters | yes | yes | Libertinus Serif subset |
| Arabic, Persian | only with a document font that has the joined forms | same | the document's own font |
| Emoji, rare Han characters | refused | refused | none in the repository |
| Combining marks, Hebrew points, Arabic vowel signs, Devanagari, Thai and similar, direction controls | refused | refused | needs shaping that is not implemented |

A run in a standard font without a program (Helvetica, Times, Courier and aliases) switches to an embedded font of the same style when its text leaves the encoding. Only that run switches; its place and size stay, and the next run keeps its own font and position. A font another program embedded still refuses characters it has no glyph for. Form fields and form XObjects now pick a font that can show their text.

## Fonts

Both new files come from fonts the repository already ships, under the SIL Open Font License 1.1. Nothing was downloaded and no dependency or lockfile changed. Provenance, hashes, licences and the cutting script are in `🔨️modules/🔤️fonts/🧩️embedding/🌏️fallback/`.

- `NotoSansCJKsc-Subset.otf`: 3,761,616 bytes, 23,260 glyphs (GB 2312, Shift JIS, Big5 level 1, KS X 1001, all Hangul syllables, kana, bopomofo, full-width forms). It adds about 3.8 MB to the application binary. Han characters have the simplified Chinese glyph shapes.
- `LibertinusSerif-Hebrew.otf`: 4,232 bytes.
- The repository ships no font with Arabic letters.

A saved PDF contains only the glyphs it shows. Glyph ids are given in the order characters were added, so growing a subset never moves one.

## Direction and shaping

`🔨️modules/🔤️fonts/↔️direction` holds the `LineLayout` interface and its Unicode implementation: UAX #9 without explicit controls, plus Arabic joining into presentation forms with lam-alef. The document model keeps logical text; `FontCodec::encode_line` writes painted order and `decode_line` reads it back. Items of a positioned `TJ` array stay in painted order.

Some mixed lines paint identically for two different logical texts. For those the embedded font writes zero-width direction marks (U+200E, U+200F), so Semio reads the exact text back. A document font without these marks refuses such a line with its own message.

## Reader limits that remain

- pypdf and MuPDF guess the order of mixed lines. Pure Hebrew and lines that start with Latin text come out exact. For a line that starts with Hebrew and continues in Latin or digits, they return the words intact but can swap their order.
- MuPDF reverses the two letters of a lam-alef ligature even though the Unicode map is correct; pypdf reads it correctly.

## Messages (English and German)

`stdio.pdf.no-font-covers`, `stdio.pdf.no-arabic-font` (new), `stdio.pdf.mixed-direction` (new), `stdio.pdf.script-unsupported`, in `✏️editor/📄️document/🚨️faults/🦀️.rs`.
