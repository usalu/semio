# Tile switch, part A (diff and mutations), 2026-12-23

## For part D: payloads (current, replaces every earlier list)

Wire form, camelCase; Rust fields are the snake_case twins. `selection` = `RasterSelectionSpans`, at most 512 runs. `selectionMask` = reference line of a tiled mask of the target's extent whose alpha is the coverage (use it above 512 runs; never both).

**`witness` = `{ input, result, base }`, required on every pixel mutation.** `fromBlank` is gone.

- `input`: the id of the edit, `value.edit(intent, None)?.id()`, hashing the input value id and the intent.
- `result`: reference line of the image you computed.
- `base`: reference line of the stored image you computed it from (the settled form of what you saw; for a layer without image the blank). Store its blobs; `references()` names it.

```rust
let shown = shown_image(layer_id, target, base_document)?;           // shown.value
let intent = payload.intent();                                       // split part: payload.intent_over(Some(original))
let input = materialize(&shown.value);                               // TiledImageRef
let result = materialize(&shown.value.edit(intent.clone(), None)?);
payload.witness = RasterWitness::authored(&shown.value, &intent, input, result)?;
```

| Kind (binary tag) | Payload |
| --- | --- |
| paint-stroke | layerId, target, tool, brush, points, selection?, selectionMask?, split?, witness |
| fill-region | layerId, target, seed, tolerance, color, selection?, selectionMask?, witness |
| fill-selection | layerId, target, color, selection?, selectionMask?, witness |
| apply-filter | layerId, filter, params, selection?, selectionMask?, witness |
| gradient-fill | layerId, target, gradient, selection?, selectionMask?, witness |
| retouch-stroke | layerId, retouch, stroke, selection?, selectionMask?, witness |
| transform-image | layerId, operation, x, y, width, height, bilinear, witness |
| write-pixel-region | layerId, target, x, y, width, height, samples, runs, witness |
| add-layer-asset | assetId, image, childId (`image` = reference line or `unsettled:…`) |
| set-layer-image (31; 33 with the wave) | layerId, target, assetId?, childId?, image?, width?, height?, transform?, removedAssetId?, **replaced?**, **unwind?** |
| seal-layer-image (32; 34 with the wave) | layerId, target, expected, image |
| remove-layer-asset | assetId |

Rules:

1. **Every producer authors tiles** (import, paste, text, shape, examples, flatten, mask from selection, resize image, transform selection). Inline images can be read, not edited or removed.
2. Mask images are normalised (white, coverage in alpha) when made or imported.
3. **A producer that replaces an image that is still unsettled with `set-layer-image` states `replaced`** (the reference line of its computed form). Without it the inverse carries the whole chain.
4. **Seal** an unsettled head once it has been quiet (about a second, nobody painting): `expected` = the value id (hex), `image` = the computed line. After a history edit or a revert this happens at once on every touched layer. It has no inverse and must not be an entry of the author's undo stack. A stale one does nothing.
5. Split strokes: witness each part against the document after the earlier ones.
6. An unsettled image that is shown is not removed (`remove-layer-asset` warns and does nothing).
7. New refusal needing a notice: `mutation.apply.image-inline`, "This image is not stored as tiles yet. Reload the document, then try again." / "Dieses Bild ist noch nicht in Kacheln gespeichert. Das Dokument neu laden und erneut versuchen."

## Bounded undo steps (implemented)

The inverse of a pixel mutation never grows with the number of unsettled edits:

| Before the edit | After it | Inverse |
| --- | --- | --- |
| stored | any | `set-layer-image` naming the stored line |
| unsettled | unsettled | `set-layer-image` with `unwind` = the value made: drop the last edit (byte-exact) |
| unsettled | stored (the author saw it) | `set-layer-image` naming `witness.base` (same pixels, settled form) |

`🧬️mutations/🧪️tests/🧱️tile-history`: 500 strokes, stroke 10 reverted (chain of 490, which as an inverse would exceed the limit), 200 more, undo and redo by replay, the same pixels as whole-image painting; two painters with a lag of 3 strokes; a sealed head. Every operation plus inverse stays under 262,144 bytes. TypeScript passes (its own model of the fold); the Rust twin over the real leaves is written, not compiled.

**Limit of the inverse steps:** the store undoes and redoes by replaying the log, which is exact. Applying the *recorded inverses one by one* across a collapse (third row, or a seal) on a replayed history cannot step back through the edits behind it: their `unwind` finds another value and does nothing, until an earlier step names a stored line again. The state after all steps is right, the ones in between are not. Making that exact needs the store to keep the chain, which no payload can do in bounded size.

## Smudge under alpha lock

**Decided: lock after every stamp.** Editors that offer this lock (GIMP, Krita; from my knowledge, not checked here) apply it each time a dab is put down, so the next dab picks up what is on the layer. Locking once at the end lets the smudge carry colour through pixels whose alpha is about to be restored: it picks up states the layer never has, and colour under transparency bleeds into edges. Now the same in the materializer, the TypeScript oracle and the live preview (`LiveRetouch::alpha_locked(lock_alpha)`, in the wiring patch with a test). The preview in `surface-paint` `retouch-preview` does not yet call it: part D passes the layer's lock there. The wave on its own, before the tiles, still locks at the end.

## With the second wave

Order: tile stages and part A (and C …), then the wave, then materializer, then wiring:

```sh
prepare-check-copy.sh <live> <copy> all
for n in 1-colour 2-geometry 3-content; do patch -p1 -E -f < second-wave-mount/part-$n.patch; done
find . -name '*.rej' -delete; find . -name '*.orig' -delete
patch -p1 < tiles-switch-materialize-wave.patch
patch -p1 < tiles-switch-wave-wiring.patch
```

The wave does not apply cleanly on the tile stages. The wiring patch carries the resolutions for the mutation vocabulary, codecs, diff, the pixel leaves, `mutate-raster-1` and `✍️editing`. **Still to resolve by whoever mounts both** (rejected hunks, not part of the wiring): editor app and commands, the wire-and-action-bridge law, `composite-and-media`, the io unit test, the SQLite snapshot (Rust and TypeScript), fault notices, `📜️script.ts`, lock files, surface paint (`✍️gesture`, `raster-host`, `compositing`; `live-stroke` still calls `stroke_segment_coverage` with six arguments), the wgpu paint2d and `Paint2dHost`. The raster asset-door law then lists one new reader (`📌️panels/🗿️artifact`). The wave's host `pixel-compute` computes pixels in the fold and goes with part B.

In the wiring: alpha lock in one place (`Shown::intent`, used by the fold and every author), the wave's refusals (eraser stroke, filters that move alpha, magic eraser), pen pressure in `operation()`, codecs and fingerprint, the magic eraser leaf on tiles, tags 33 and 34 (proto 34, 35), `mutate-raster-1` rows for the magic eraser and the alpha lock.

## Where the plan or brief was wrong

- A witness bound to the input id alone is unsound: `input` is the edit id.
- `references()` returns `StoredReference`.
- "Keep the behaviour of a document with inline pixels" cannot hold for edits once folds compute nothing.
- Sealing uses the verb `seal` (`settle` is not an approved verb).

## State

`tiles-switch-part-a.patch` (148 files): `prepare-check-copy.sh … all` runs through without a reject, part C included (its two obsolete hunks on the binary unit test were removed; its notes say so). **No Rust was compiled or run.** `rustfmt` parsed the changed Rust files. TypeScript tests run, not type-checked: 196 pass. Size check: nothing over, `raster-model` lib-test has 71 free lines.

Found and fixed in my own earlier patch: the pixel test crate's `Cargo.toml` was corrupt (the two added dev-dependencies had broken it), and the stroke-history law still used an old witness signature. Both would have failed the first build.

Fixtures from Rust after the first build: `regenerate-tile-fixtures.sh`.

## Old tests (ported)

Dropped, because the behaviour is gone:

| Dropped | Why |
| --- | --- |
| "the diff is the bounded pixel region" (paint-stroke, write-pixel-region) | no pixel regions in a diff; replaced by "files one image, releases one" |
| "inverts with the base samples" (write-pixel-region, pixel cases) | the inverse of every pixel edit is `set-layer-image` |
| resize row of the transform operation table | a resize is `Action::Resize`, not a `PixelOperation`; the two resize quintets cover it |
| "an asset over one retirement grant applies and retires" | no bytes travel in `add-layer-asset` |
| "inverse refuses a detached asset" (add-layer-asset) | an attach stores no prior bytes; the declined attach has an empty inverse |
| bridge "inverse of remove-layer-asset refuses the detached owner" | replaced by the refusal `mutation.apply.image-inline` |
| image octet and paged frame cases of the binary receiving fixture | replaced by the stored-image and `set-layer-image` cases |

Editor command tests (flatten, geometry, transform) still read inline images and builders; they belong to part D.

## Written

- Delta: `RasterAssetsDelta` entries are `RasterAssetRecord { child_id, image }`; `RasterPixelRegion` and `RasterDiff.pixels` are gone. A delta never replaces or removes an inline image (`mutation.apply.image-inline`).
- `repaint-canvas` is replaced by `🔺️diff/🧱️tile-repaint`: `bound_image`, `shown_image`, `pool_value`, `asset_record`, `blank_value`, `edited`, `released`, `repaint_diff`, `Refusal`, `Reshape`.
- The eight pixel leaves state intent plus witness and compute nothing. `kernel-job` (Rust) is gone. Shared laws in `🧬️mutations/🧱️tile-edit`.
- Inverse of every pixel mutation: one `set-layer-image`, bounded as above (a split stroke's opening part also removes the kept original).
- `references()` on the pixel leaves, `add-layer-asset`, `set-layer-image` and `seal-layer-image`; `Vec<protocol::StoredReference>`.
- Text, binary and borrowed codecs, grammars, leaf schemas, TypeScript, GraphQL, Protobuf, descriptors.
- Model: re-exports (`blank_image`, `Filter`, `PixelWrite`, `Run`, `Span`, `MAXIMUM_INLINE_SPANS`), `RasterWitness::{authored, seen}`, `asset_from_line`.
- One line in `✏️editor/🎚️config/🧬️schema/🟦️.ts` (part D's file): it validated a filter through `parseApplyFilter`, which now needs a witness. It calls `parseRasterFilterSettings`.

## For part B

`RasterAssetsDelta` and `RasterDiff` changed shape; host code over `SemioImageSnapshot` entries and pixel regions goes. `references()` no longer computes a blank: the witness states `base`. Two more variants: `SetLayerImage`, `SealLayerImage`.

## Needed in framework files (not edited)

- `🗣️dsl/✨️derive/🗂️schema-document-index/✏️s/🔌️plugins/🖨️raster.json`: add the `set-layer-image` and `seal-layer-image` schema ids, for example `…/s/raster/raster/mutation/set-layer-image/schema.json` → `X/🧬️schema/🧬️mutations/🎞️set-layer-image/🧬️schema/🔣️.json`.
- Regenerate the schema catalog.
- Binary tags 31 and 32 (33 and 34 with the wave).

