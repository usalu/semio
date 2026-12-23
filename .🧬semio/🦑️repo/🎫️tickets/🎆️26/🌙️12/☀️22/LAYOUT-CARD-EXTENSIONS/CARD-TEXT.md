# Text card (`text`)

`K` = `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🔨️modules/🃏️card/🧩️extensions/🔤️text`.

## Files

| Path | Content |
|---|---|
| `K/🦀️.rs` | descriptor, entry, job (columns, alignment, markers, quote bars, shrink to fit, issues) |
| `K/📖️markdown/🦀️.rs` | Markdown subset parser and its language-neutral dump |
| `K/↩️wrap/🦀️.rs` | break opportunities, greedy line filling, cluster-safe cutting of long words |
| `K/🧫️fixtures/` | `🔣️cases.json` (card contents), `🔣️markdown.json` with `🔣️parsed.json`, `🔣️wrapped.json` |
| `K/🧪️tests/` | `🦀️.rs` laws and closed forms, `🟦️.ts` markdown-it and wrap-ansi |
| ticket `text-view/view.sh` | renders the cases with the real outlines of the four engine faces and writes a contact sheet |

Registrations: `L/Cargo.toml` members, registry `Cargo.toml` dependency, one entry in the registry's `ENTRIES`.

## Decisions

- Families are the engine's own: `Layout Sans` (default), `Anta`, `Kelly Slab`, `Share Tech Mono` (also inline code).
  No face has a bold or italic, so weight (four offset copies of the contours, 0.03 em) and slant (shear 0.2) are
  synthesised. Everything stays filled vector paths; translucent bold does not darken where the copies overlap.
- Glyph runs are shaped once per word at 1000 units and scaled, so shrink-to-fit reshapes nothing.
- One unit of budget is one line. Shrink to fit is 8 bisection trials down to 1 unit of font size; later trials send no partial.
- Overset: the line crossing the bottom edge is drawn and clipped, the rest is dropped, warning `text-overset`.
- A missing face falls back to `Layout Sans`, then to blank half-em advances, warning `text-face-missing`.
- Column gap is one em. Vertical alignment applies per column.

## Outside the subset

Fenced and indented code, setext headings, thematic breaks and tables read as ordinary text. Two directly consecutive
quotes share one bar. Line breaking is a part of UAX 14 (spaces, hyphens, dashes, CJK with opening and closing
punctuation, zero-width space); there is no hyphenation dictionary, no bidirectional text and no kerning between words.

## Needed from the host

- `CardServices::outline` must accept the four family names above and return `None` for any other.
- The four faces cover Latin only. CJK wraps correctly but has no glyphs unless the host adds a fallback face; how a
  missing glyph looks (tofu, blank, `None`) is the host's choice. `None` shows as blank plus `text-face-missing`.

## Tested (26-12-22)

- `card-tests.sh 🔤️text`: contract 6/6, text 8/8 (laws on 15 cases covering every field and construct, turn-size
  independence, parsing, breaking, alignment, spacing, columns, overset, shrink, missing faces, hostile input).
- `bun test K/🧪️tests/🟦️.ts`: 2/2. `parsed.json` was produced by markdown-it (CommonMark), `wrapped.json` by wrap-ansi.
  Hyphen, CJK, long-word and cluster breaks are closed-form checks, as no line breaking library is installed.
- `SEMIO_CARD_SVG=… bun test C/🧪️tests/🟦️.ts`: 4/4, librsvg and Skia agree on the box-glyph SVGs.
- Real-glyph SVGs looked at: lists, quotes, headings, emphasis, inline code, justify, columns, alignment, long words,
  overset, shrink. CJK showed the viewer's placeholder boxes. Slowest case (shrink to fit) about 2 ms.
- rustc with the workspace's Rust lints: no warnings.

## Not tested

- No cargo build or `cargo metadata`: other card manifests name a wrong `workspace` depth (see the image session's note);
  the text manifest is corrected. Clippy is not installed in the toolchain.
- The real host `CardServices`, editor, canvas preview and PDF, PNG, DXF and DWG export.
- Windows and Linux.
