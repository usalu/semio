# 🧊️ What later features need from the stored form (interim, from reading; nothing compiled)

## Answer

**No feature below needs a change of what an existing drawing stores, so no feature needs its own seam.** One seam is needed for all of them, and it must be in the first release: **the first build refuses what it does not know.** Today it does not for archives.

## The one seam (list `format-steps`, third build)

| Today | Effect in the first-release page |
|---|---|
| A pack field with an unknown id is noted in `DecodeReport`, then thrown away (`…/🚪️io/💾️binary/📸️snapshot/🦀️.rs` reads `_report`) | a newer drawing opens without its new content and is written back: silent loss |
| An unknown **column of a table-encoded list** (`#[dsl(table)]`, gradient stops) is not even noted (`🎒️pack/🌱️value/🧮️table-soa`) | the same, for any later field on a gradient stop, such as a stop's spot colour |

Fix: both refuse with `format.newer`. About 25 lines of Rust. Unknown enum values, unknown layer kinds and mutation variants, unknown mutation fields and unknown SQLite tables are already refused.

## The rule later features must keep

1. A new field is optional, absent when unused, and **last** in its struct or struct variant (the field number is the declaration position). Never `required`, never a bare list.
2. New enum variants, mutation variants and command rows go last.
3. A released value keeps its meaning. What becomes "one of many" stays the first one.
4. SQLite: new tables, or nullable columns appended to a table, in a new format step.

## Feature by feature

| # | Feature | Stored as | Pure addition | Meaning kept by rule 3 |
|---|---|---|---|---|
| 1 | Several artboards or pages | document: optional `artboards` (further boards with position and name) and `pages` (further layer trees) | yes | `artboard` is the first board, `layers` the first page |
| 2 | Mixed styles, paragraphs, lists | text layer: optional `runs` and `paragraphs` over `content` | yes | `content` stays the whole plain text; `size`, `fontFamily`, `typography` are the default run |
| 3 | Components or symbols | document: optional `components`; new layer kind `instance`; table `draw_instance` | yes | — |
| 4 | Several fills and strokes | attributes: optional `morePaints` (each above or below the base) | yes | `fill` and `stroke` are the base paints |
| 5 | Shared styles, colour variables | document: optional `swatches` and `styles`; optional reference beside each colour or paint | yes | the literal colour stays, as the resolved value |
| 6 | Export slices | document: optional `slices` | yes | — |
| 7 | Live corners | path: optional `corners` (segment, radius); rectangle: optional `radius` | yes | segments stay the unrounded path |
| 8 | Repeat and symmetry | new layer kind `repeat`, or optional field on a group | yes | symmetry while drawing is editor state |
| – | CMYK and spot colours | optional `ink` reference beside each colour, naming a swatch with space and components | yes | the stored `[r,g,b,a]` stays the screen preview |

Why no colour seam: every colour sits in a record with room for a field (solid fill, stroke, gradient stop, shadow). A tagged colour value from the start would rewrite every colour in schema, codecs, SQLite, TypeScript, mutations and renderers for a feature ranked 11th.

## The two hardest, concretely

Names are proposals; what counts is the shape. "Old page" means a first-release page with `format-steps` applied.

### Several fills and strokes on one object

```
DrawingAttributes { fillRule, fill?, stroke?, compositing?,          (released, unchanged)
                    morePaints?: [ { id, on: fill|stroke, place: below|above, paint?, stroke?,
                                     opacity?, blendMode?, visible? } ] }     (new, last, absent when unused)
SQLite step 2:  draw_more_paint(id, layer, ordinal, target, place, opacity, blend_mode, visible)
                draw_fill, draw_fill_solid, draw_gradient_stop, draw_stroke  reused, keyed by the paint row,
                in new tables draw_paint_fill…, because a fill row's identity today is layer*2+target
Mutations:      addPaint, removePaint, reorderPaint, updatePaint               (appended variants)
```

`fill` and `stroke` stay what they are: the base paints. Every released command and mutation keeps acting on them.

### Mixed styles in one text, paragraph settings

```
DrawingTextBody { base, x, y, content, size, fontFamily, typography?, path?,   (released, unchanged)
                  runs?:       [ { length, size?, fontFamily?, weight?, italic?, fill?, tracking?, decoration? } ],
                  paragraphs?: [ { length, align?, leading?, spaceBefore?, indent?, list? } ] }
                  (new, last, absent when unused; lengths count Unicode scalar values and sum to that of content;
                   an absent run field means the layer's own value)
SQLite step 2:  draw_text_run(id, layer, ordinal, length, size, font_family, weight, italic, …)
                draw_text_paragraph(id, layer, ordinal, length, align, leading, …)
Mutations:      setTextRuns, setTextParagraphs                                  (appended)
```

`content` stays the whole plain text, so search, export as text and the released text commands keep working. An old `editText` on a newer build must shift run lengths; that is behaviour of the newer build.

### What an old page does with them

| It meets | Where | What happens |
|---|---|---|
| `morePaints` or `runs` in the document | archive genesis pack or head snapshot | unknown field id: `format.newer`, the drawing does not open, nothing is written |
| a new mutation in the history | journal | unknown variant ordinal or unknown field: the load fails |
| a new column on a gradient stop | any pack | unknown table column: `format.newer` |
| `draw_more_paint`, `draw_text_run` | `.sqlite` import | unknown table: import refused |
| the same, pasted as JSON or text | import | unknown member: refused |
| a newer drawing with none of the new content | any | the fields and tables are absent: it opens and looks the same |

It never draws such a drawing with the new content left out. To check this claim for a new feature: add the field to the golden document in a scratch build, and give its bytes to the released build.

**One exception to watch:** free strings (`blendMode`, `shapeKind`, `operation`, a `list` kind if stored as a word) are not refused. A new word there must come with a new field or a new variant, never alone.

## Costs of staying additive

- Rows 1 and 4 read as "one plus more" instead of one list. Making `fill` a list or `artboard` a list now would touch the whole stored form and most editor code, and does not fit the third build.
- A later op that replaces a whole record (a stroke, typography) must carry the new optional fields, or it drops them. That is behaviour, not format.
- `blendMode`, `shapeKind` and the boolean `operation` are free strings: an older page would keep an unknown word and write it back unchanged, but not draw it as meant. A later new word there should come with a new format step or a new field.

## Recommendation for the freeze

Freeze the form as the third build leaves it. Add `format-steps` (unknown field and column refusal, the step reader, the golden archive law). Change no feature shape now.

List `format-steps` is prepared (nothing compiled). The saved head snapshot is dropped by the loader when it does not decode, which is harmless: newer content always sits in the genesis pack or in an operation, and both refuse (by reading).

Not checked: that the store never overwrites a drawing it refused to open (with the store side), and the SQLite column rule against the third build's `text-weight` and `picture-bytes` columns, which are part of step 1.
