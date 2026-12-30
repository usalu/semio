# Localized PDF and SVG text fidelity

The neutral English and German fixture tests NFC and NFD spellings, curly quotation marks, apostrophe, en dash, German ß and umlauts, pound and euro signs, punctuation, and XML metacharacters. The actual immutable embedded font, Anta Regular, contains every visible normalized scalar in these four lines.

The PDF writer used to divide the invisible cluster advance by all authored scalars. PDF.js gives nonspacing marks zero advance. It therefore observed an unintended gap after decomposed accents even with copy normalization disabled. For example, the old English copy inserted spaces after the accents in “Café” and “naïve”. The old German copy inserted spaces after the accents in “Äpfel”, “Öl” and “Übung”. The production invisible Encoding now maps the Unicode Combining Diacritical Marks block to dedicated zero-width CIDs. The Tz divisor counts advance-bearing scalars in that block and continues to use the shaped cluster's advance. The ToUnicode data and ordering preserve the original authored Unicode, and the visible path writer uses the existing shaped outline data.

The reference witness builds from the compiled production Rust font face, descriptor, CMaps and semantic properties. Its independent OpenType.js display path uses the same immutable font program and gives PDF.js and XML readers concrete artifacts. The staged mounted fixture uses the actual Layout shaping and PDF/SVG writers. The latter is pending a native Layout slot.

## Verification

- PDF.js copied all four lines exactly with normalization disabled and with ordinary copy. The English canonical pair had the same line extent of 12 to 374.7744 points. The German pair had the same extent of 12 to 459.7129 points. The independent width oracle checked every cluster's declared PDF widths against its shaped advance. Old and repaired PDF rasters were byte-identical. The portable TypeScript and native Rust encoding, widths and scalar predicates agreed. Repo run `20261227T150848602Z-76180-fbsl9q`.
- XML validation and Sharp confirmed visible SVG outlines and matching PDF/SVG ink bounds to within one pixel in the witness. The live SVG path emits outlined shape data without a selectable text element. SVG copy or text extraction remains unavailable.
- Poppler rendered both languages with readable accents, punctuation and ß. The German old/repaired Poppler PNGs were byte-identical. Poppler reported the same 1,024 ToUnicode bfrange warnings per document with both versions. Those diagnostics apply to the existing supplementary-plane ranges and remain outside the Latin advance repair. Repo run `20261227T150900186Z-76864-asl7ux`.
- The changed Rust sources and mounted fixture parsed. There was no whole Layout compile or sealed build change.

## Reproduction

```sh
TICKET='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️23/LAYOUT-FEATURE-COMPLETE'
EDITOR='✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor'
EXPORT="$EDITOR/⚙️engine/📤️export"
OUT="$TICKET/🗑️generated/localized-text"
FIXTURE="$EXPORT/🧪️tests/🗂️pages/localized-text-law.json"

repo tools exec --light --language=en python3 -- "$TICKET/localized-text-native.py" "$EXPORT" "$TICKET" "$OUT"
repo tools exec --light --language=en node -- "$TICKET/localized-text-oracle.mjs" "$FIXTURE" "$OUT" --witness

SEMIO_EXPORT_PAGES="$OUT" repo cargo --language=en --store=shared --configuration=prototype -- \
  test -p semio-s-artifact-layout-layout-engine-export --features testkit --test pages \
  localized_text::bilingual_pdf_svg_keeps_authored_scalars_and_shaped_outlines -- --exact

repo tools exec --light --language=en node -- "$TICKET/localized-text-oracle.mjs" "$FIXTURE" "$OUT" --mounted
```
