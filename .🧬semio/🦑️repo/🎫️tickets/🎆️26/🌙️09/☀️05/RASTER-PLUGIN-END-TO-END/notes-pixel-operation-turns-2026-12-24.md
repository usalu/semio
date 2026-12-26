# ⏱️ Turns per raster operation (raster-colour, 2026-12-24)

By reading `l2n`; **nothing measured**. Turns = pixels × passes ÷ work units per turn, at 12 ms a turn. "One work unit per pixel and pass" is an assumption, not traced through every job: treat the times as order of magnitude, and as lower bounds where an operation composites several layers. Please measure the top rows on 6179.

## A. Paced by work units (the JPEG pattern), slowest first

| Operation | Units per turn | Turns 1 / 12 / 24 MP | Time at 24 MP | Patch | Turns after | Time after |
| --- | --- | --- | --- | --- | --- | --- |
| Merge down, flatten, rasterize layer (bake) | 1,024 | 977 / 11,719 / 23,438 | ~280 s | `bake-turn-work` | 16 / 184 / 367 | ~4 s |
| Select pixels: magic wand, by colour, opaque, shapes, invert | 1,024 | 977 / 11,719 / 23,438 | ~280 s | `select-turn-work` | 16 / 184 / 367 | ~4 s |
| Export PNG, JPEG, WebP, TIFF, GIF, BMP, PDF (composite + scale/encode, 2 passes) | 4,096 | 489 / 5,860 / 11,719 | ~140 s | `export-turn-work` | 31 / 367 / 733 | ~9 s |
| Mask from selection (one row per unit) | 3 | 334 / 1,000 / 1,334 (rows) | ~16 s | none: the 3 is bound to the publication turn by schema and law | – | – |
| Import (JPEG, PNG) | 1,048,576 | done in `jpeg-runs` | – | – | – | – |

## B. Not paced at all: one blocking step (worse for responsiveness)
Apply filter, gradient fill, fill region, fill selection, transform / resize image, paint stroke, retouch stroke, erase similar, write pixel region. Their mutation `diff` computes the whole layer in one call (`painted_diff`), and the inverse computes it again. The JPEG method cannot bound these: the diff has to become a paged job. Duration not known; it grows with the pixels.

## C. Display composite
Surface side, 2¹⁹ steps per frame: about 2 / 23 / 46 frames. Left as is.

Not looked at: clipboard copy / cut / paste pacing, PSD / ORA export. Crop and canvas size are parametric (no pixel pass seen).

## The patches (apply in this order: bake, select, export)
| Patch | sha256 | Change |
| --- | --- | --- |
| `bake-turn-work-on-l2n.patch` | `26099b7e` | contract 1,024 → 65,536; composite action 65,536 → 16,384 pixels; JSON fixtures |
| `select-turn-work-on-l2n.patch` | `d9447236` | same contract for select pixels; coverage batch 1,024 → 16,384 |
| `export-turn-work-on-l2n.patch` | `43207a9f` | export units 4,096 → 65,536; scale batch 4,096 → 16,384 |

A visit's length is bounded by the deadline check between steps (geometry's many-steps loop); one action is at most 16,384 pixels. **Not compiled or run**; no timing law.

## Computed twice (diff and inverse), for version 2
| Edit | Twice? |
| --- | --- |
| Apply filter, gradient fill, transform / resize image, retouch stroke, erase similar, fill region, fill selection | yes: `diff` and `inverse` each call the same pixel function |
| Paint stroke | yes (`painted_change`, then `paint_inverse` computes again; a bounded-region case is cheaper) |
| Write pixel region | no |

Can the inverse reuse the original tiles instead? The **old** pixels are already reused (it points the layer back at the previous asset). It recomputes only to learn the **new** asset's id, which is a hash of the new pixels (`apply-filter`: "filed under its content key"), to remove it, and whether anything changed. So it cannot simply skip the computation. Cheap relief: keep the last computed result (one entry, keyed by the operation's bytes and the base asset key) so `inverse` reuses what `diff` made: about half the freeze, at the price of holding one result. The store's order of the two calls was not checked. Not written.

## Relief patch: `computed-once-on-l2n.patch` (sha256 starts `39d86f7c`, build after 23:00)
Filter, gradient, retouch, erase, fill region, fill selection: the diff's result is held for the inverse of the same mutation step (`protocol::mutation_step`), released when the step ends, and not held above 128 MiB of pixels. 16 files; parses, not compiled or run. Law: twenty replayed steps keep at most one result, none afterwards (in the mutation crate).

## Measured in the browser by raster-site (6179, 2026-12-24, 700×700 layer, before colour's patches)
Built-in browser, background pane, busy machine, one run each. "Done" = last worker answer after the click; "page freeze" = longest gap of the page's own event loop (over 200 ms).

| operation | done | longest worker turn | page freeze |
| --- | ---: | ---: | --- |
| fill (Fill Selection, whole layer) | 1.3 s | 0.27 s | 2.4 s |
| linear gradient (Shift+G, drag) | 1.0 s | 0.17 s | 2.4 s |
| layer resize 700 → 500 wide | 1.0 s | 0.22 s | 1.2 s twice |
| merge down (two 700² layers) | 25 s | 1.1 s | 1.25 s |
| magic wand (one click) | 0.9 s | 0.10 s | none |
| export PNG | 0.7 s | 0.08 s | none |
| PNG import of a 700² image as second layer | 54 s | 1.4 s | none |
| blur, amount 5 | **stops the plugin** | | `Raster owned map reached Drop before every entry and page backing was explicitly retired`, `owned-map/🦀️.rs:303:9` |

Not measured: flatten, larger images (until the next build).

## The measurements correct the table (raster-colour, after raster-site's before-numbers, 700² ≈ 0.49 MP)
| Operation | Table said (scaled to 0.49 MP) | Measured | Reading |
| --- | --- | --- | --- |
| Magic wand | ~6 s | 0.9 s | estimate wrong: not one work unit per pixel |
| PNG export | ~3 s | 0.7 s | estimate wrong, same reason |
| Merge down | ~6 s | 25 s, one turn of 1.1 s | worse than estimated; a turn of 1.1 s is one indivisible step that no work limit splits |

So do not use the absolute times of section A. `select-turn-work` and `export-turn-work` may gain little; only an after-measurement tells. Merge down needs a profile: find the 1.1 s step before claiming anything for `bake-turn-work`.
