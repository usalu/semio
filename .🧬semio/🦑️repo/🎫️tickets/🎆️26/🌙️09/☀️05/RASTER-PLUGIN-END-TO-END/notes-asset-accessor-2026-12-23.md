# Package P4: the asset accessor, prepared (2026-12-23)

Patch: `step-d-asset-accessor-2.patch` (43 files, 1284 lines). It supersedes `step-d-asset-accessor.patch`. No file under `✏️s/🔌️plugins/🖨️raster` was changed. **No Rust was compiled or run**; `rustfmt` only parsed the edited files.

`X` = `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any`, `H` = `…/🖨️raster/🔨️modules/🏠️host/🧰️owned`.

## Apply

```
patch -p1 --dry-run < ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/step-d-asset-accessor-2.patch"
```

Re-cut the same evening after colour's publication rework (mark and tests for pending images now theirs, previews encode from a slice, one more read in `image-storage`, law count 3): dry run exit 0, 43 files. First cut: dry run exit 0, 43 files, no offset, fuzz or reject; the copies it was made from were byte-equal to the tree at that moment; applying it to them gives the edited copies exactly. Run the dry run again before applying: sessions still edit these files.

## The door (`X/🧬️schema/🖼️asset-pixels/🦀️.rs`, new, in the model crate)

| Item | Signature |
| --- | --- |
| `RasterAsset` | `= RasterAssetChild` |
| `asset_pixels` | `(&'a RasterAsset, &'a dyn AssetSource) -> Result<Cow<'a, [u8]>, AssetPending>`; empty for an image without a frame |
| `asset_extent` | `(&RasterAsset) -> Result<(u32, u32), AssetPending>` |
| `asset_id_of` | `(&RasterAsset) -> &str` |
| `asset_from_pixels` | `(&str, u32, u32, Vec<u8>) -> RasterAsset` |
| `AssetSource` | `resident(asset_id) -> Option<Cow<[u8]>>`; today `InlineAssets` (holds nothing) |
| `asset_carried` | `(&RasterAsset) -> Result<Arc<SemioImageSnapshot>, AssetPending>`: the whole image, for carriers |
| `asset_residency` | `-> Result<Weak<dyn Any + Send + Sync>, _>`: cache retention without pixels |

`AssetPending::CODE` = `raster.asset.pending`, notice: "Waiting for parts of the image. Try again when the image has loaded." / "Warten auf Teile des Bildes. Nach dem Laden des Bildes erneut versuchen." It converts into `ValueError`.

## Readers and their pending branch

| Reader | While pending |
| --- | --- |
| clipboard source (+ `✂️copy` call sites) | refusal `raster.asset.pending` |
| inspector: mask size fields, histogram, filter preview | size fields blank, no histogram; one row "Waiting for parts of the image." / "Warten auf Teile des Bildes." for the whole document |
| draft preview | no preview (the same inspector row, also in the filter draft view) |
| selection validation, mask from selection (source), select-opaque coverage | refusal `raster.asset.pending` |
| transform selection, resize image | refusal `raster.asset.pending` (was lumped into `raster.paint.target-missing`) |
| `repaint-canvas` (every repaint mutation) | existing `mutation.apply.image-unmaterialized` (already EN/DE) |
| pixel source, pixel compute, alpha lock, region inverse, pixel result source | refusal `raster.asset.pending` |
| composite, stack preparation | refusal `raster.asset.pending` |
| scene projection | the record stays in `assetsJson`, `"pending": true`, no `data`: both hosts keep the picture they show (changed 2026-12-23, `tiles-switch-accessor.patch`; tests in the scene projection and the access law) |
| `raster_asset`, image tiles | image left out; the inspector row is the visible text |
| set-active-example, inferences | predicate only (not loaded = not equal / ask the host for the child) |

Not reachable with inline pixels, so behaviour is unchanged today. The notice row `raster.stack.image-unavailable` is removed: nothing raises that code any more.

Not covered: the dimmed or hatched canvas placeholder of the design, and progress with Cancel. Both belong to the switch and its load trigger.

## Carriers, left on the whole image on purpose

Codecs (record), inverses (add/remove asset, paint stroke), stroke preview seed, `raster_image`, absorb, pixel and asset publication, the two equality checks of mask and flatten, `held_bytes` (a size, counts a pending image as 0 as before). They keep their own refusal codes. Round 2 replaces them with references. Only the blank of `pixel-publication` became `asset_from_pixels`; the other writers hold full snapshots, and building them from pixels would drop profile and metadata.

## Law

`X/🧬️schema/🧪️tests/🚪️asset-door/🟦️.ts` + `🧫️fixtures/🔣️.json` + `🦀️.rs` (mounted in the model-tests companion).

- The TypeScript law lexes every non-test `.rs` of the raster plugin, mounted or not. `local_owner`, `into_typed_retained_parts`, `asset_carried` and `raster_image` may occur only in the door and in the listed carriers, with exactly the listed counts. A new reader, or a new read in a carrier, fails it. It also checks the EN/DE notice and, with `sharp`, the fixture pixels.
- Run: `bun test "./✏️s/🔌️plugins/🖨️raster/…/🧬️schema/🧪️tests/🚪️asset-door/🟦️.ts"`. Like its neighbours it is in no Nx target and `bun test <folder>` does not discover it: name the file.
- The Rust test checks borrowed pixels, identity equal to `mint_raster_image_child`, the pending answers and a source that holds the pixels.

## Test results (on a scratch mirror with the patch applied)

- Law: 4 pass, 0 fail.
- `X/🧪️tests/📢️fault-notices/🟦️.ts`: 6 pass, 1 fail, **the same 15 unclassified identifiers as on the tree without the patch** (`raster.tiles.*`, `raster-inspector.style`, …). Somebody has to classify or declare them.
- `bun test ✏️s/🔌️plugins/🖨️raster/`: 46 pass, 2 fail, 2 errors, identical with and without the patch.
- Stroke command test: 19 pass both ways.

## `Mutation::references()` once assets are references (round 2)

`references(&self)` sees the payload only, not the document. An image reference is `ImageReference { root, width, height }`, and `TileHash` is `[u8; 32]`, so a `TiledImageRef` maps one to one.

One walker in the model, used by every leaf and by the snapshot:

```rust
pub fn image_reference(image: TiledImageRef) -> protocol::ImageReference {
    protocol::ImageReference { root: image.root, width: image.width, height: image.height }
}

pub fn value_references(value: &LayerImage, out: &mut Vec<protocol::ImageReference>) {
    match value {
        LayerImage::Stored(image) => out.push(image_reference(*image)),
        LayerImage::Derived(derived) => {
            value_references(&derived.input, out);
            intent_references(&derived.intent, out);
            out.extend(derived.witness.map(|witness| image_reference(witness.result)));
        }
    }
}

pub fn intent_references(intent: &Intent, out: &mut Vec<protocol::ImageReference>) {
    if let Some(Selection::Mask(mask)) = &intent.selection {
        out.push(image_reference(*mask));
    }
    if let Action::StrokePart { original, .. } = &intent.action {
        value_references(original, out);
    }
}
```

The `input` of a `Witness` is a value id, not necessarily a blob: never list it. A blank input (layer without image, or mask without image) is a pure function of extent and target (`blank_image(w, h, [0;4])`, masks `[255;4]`). Put `from_blank: bool` into the payload's witness; the author stores the blank root with the edit, and `references()` recomputes it. Listing a blank nobody stored would block the upload for ever.

A leaf, sketched:

```rust
fn references(&self) -> Vec<protocol::ImageReference> {
    let mut out = vec![image_reference(self.witness.result)];
    out.extend(self.witness.blank().map(image_reference));
    out.extend(self.split.as_ref().map(|split| image_reference(split.original)));
    out.extend(self.selection.as_ref().and_then(Selection::mask).map(image_reference));
    out
}
```

| Mutation | `references()` |
| --- | --- |
| paint-stroke (brush, pencil, eraser) | result, blank input, mask selection, `split.original` of a later part (`RasterStrokeSplit.original` becomes a `TiledImageRef` instead of a pool key) |
| paint-stroke on a mask | the same; the input is the normalised mask |
| fill-region, fill-selection, gradient-fill, apply-filter | result, blank input, mask selection |
| retouch-stroke, transform-image | result, mask selection |
| erase-similar (second wave) | result, blank input, mask selection |
| magic erase | it authors `erase-similar`; no own row |
| write-pixel-region | delete it (plan). If kept: result and blank input |
| add-layer-asset | `value_references(&self.asset)` |
| remove-layer-asset | none; its inverse `add-layer-asset` names the image |
| set-layer-image (new inverse) | `value_references(&self.image)` |
| change-layer-pixels, change-layer-mask, change-layer-content, create-layer | none while layers name pool keys (the image travels in `add-layer-asset`). If a payload ever carries a `LayerImage`, walk it |
| delete, duplicate, reorder, names, transforms, style, locks, canvas, guides | none |

`line()` sorts and deduplicates. One envelope line holds 8,192 bytes, about 100 images: bound the depth of a `Derived` chain that reaches the wire.

## How the guest lists the image roots of its snapshot and history

```rust
impl RasterSnapshot {
    pub fn image_references(&self, out: &mut Vec<protocol::ImageReference>) {
        for (_, asset) in self.assets.iter() {
            value_references(asset.value(), out);
        }
    }
}
```

The roots a document needs are: the current snapshot, the checkpoint its history starts from, and `references()` of every retained operation, forward and stored inverse (`Edit { forwards, inverse }`). Masks are pool images, so the pool walk covers them. Intermediate values that only exist by replay are the witness results of forward operations.

It needs a framework door (`ArtifactApp::image_references(snapshot)` next to the mutation trait) and a retained job: one edit per step, progress "{done} of {total}", cancellable.

**Framework defect in the way:** `LocalDocumentArchive.references` is one canonical line, and `remember_archive_images` (`store/🔄️sync/🖥️native/🎭️actor/📁️actor-folder-persistence-and-watcher`) reads it with `ImageReference::parse(..).unwrap_or_default()`. `parse` rejects more than 8,192 bytes, so a document with more than about 100 images **silently secures nothing**. The field must become a list of lines (Rust, TypeScript worker, schema), and a line that does not parse must be a fault.

| Consumer | Takes along |
| --- | --- |
| Folder save | the lines above; the worker and the native actor already secure what they are given |
| Copy within a space | nothing, blobs are keyed by space |
| Copy to another space, export to a file | walk each root with `blob_links` and carry the blobs; the archive needs a blob section |
| Clipboard | **nothing new**: `✂️copy` already puts a PNG of the pixels into the fragment, so it stays self-contained and bounded by `CLIPBOARD_FRAGMENT_MAX_WIRE_BYTES`; it only has to read through the accessor, and paste writes blobs as any import does |

## Compile afterwards

Sizes with the patch, measured with `measure-raster-crates-2026-12-23.ts` on the mirror (limits 262,144 bytes, 32 files, 4,000 lines). Nothing is over. Order is the dependency order.

| Crate (`semio-s-artifact-raster-raster-…`) | Why | Free bytes lib / lib-test | Free files | Free lines lib / lib-test |
| --- | --- | --- | --- | --- |
| model | changed | 28,672 / 25,057 | 12 / 11 | 537 / **320** |
| model-tests | changed (test) | — / 213,605 | 20 | — / 3,226 |
| fault-notices | changed | 210,642 | 31 | 3,770 |
| diff | changed | 171,583 / 161,322 | 25 / 24 | 2,406 / 2,205 |
| mutations-pixels | changed | 106,456 | 13 | 1,474 |
| mutations | dependent | 142,355 / 130,797 | 23 / 20 | 2,279 / 1,905 |
| io-media-bridge | changed | 201,439 / 189,099 | 27 / 24 | 3,313 / 3,209 |
| io | changed (+ test) | 248,035 / 231,787 | 24 / 22 | 3,751 / 3,507 |
| io-formats | dependent | 202,029 / 187,485 | 12 / 10 | 3,021 / 2,789 |
| host-pixel-pipeline | changed | 123,857 | 23 | 2,453 |
| host | dependent | 144,055 / 88,938 | 25 / 23 | 2,354 / 1,577 |
| import-ingress | changed | 190,052 / 188,334 | 30 / 29 | 3,466 / 3,299 |
| editor-session | changed | 100,896 / 68,779 | 19 / 14 | 1,673 / 1,272 |
| editor-commands | changed | **8,426 / 2,093** | 15 / 13 | 1,661 / 1,611 |
| editor-commands-2 | changed | 171,123 | **0** | 2,587 / 2,566 |
| editor-geometry | changed | 212,783 / 190,991 | 23 / 16 | 3,103 / 2,694 |
| editor-clipboard | changed | 73,348 | 9 | 998 / 476 |
| editor-panels | changed | 170,175 / 120,070 | 21 / 16 | 2,649 / 1,979 |
| editor-draft-preview | changed | 258,509 | 31 | 3,947 |
| editor | dependent | 39,115 / 24,940 | 17 / 11 | 1,274 / 1,068 |
| viewer | dependent | 225,700 / 220,766 | 23 / 19 | 3,436 / 3,298 |
| `semio-s-artifact-raster-raster` | dependent | 250,150 / 246,766 | 31 / 28 | 3,832 / 3,764 |

Near a limit: editor-commands lib-test (2,093 bytes; the patch does not grow it), editor-commands-2 (32 of 32 files; the patch adds none), model lib-test (320 lines).

Edited but **not compiled by the workspace** because nothing mounts them: `…/🫥️select-opaque-pixels/🧮️coverage` (crate `opaque-coverage`), `X/✏️editor/🫙️image-tiles` (crate `editor-image-tiles`), `H/🔲️pixel-compute/🔒️alpha-lock`. They are checked only once mounted.

## Second feature wave: what needs the accessor

| File and line | Change |
| --- | --- |
| `notes-wave2-panels-2026-12-23.md:28, 39-43` (layer thumbnails, code to paste into `X/✏️editor/📌️panels/🗿️artifact`) | **must change**, the law fails otherwise (code below) |
| `H/🔲️pixel-compute/🔒️alpha-lock/🦀️.rs:34-35` (unmounted; `colour-wave2-lock-eraser-apply.py:280` mounts it) | already changed by the patch. If its author edits it first, that hunk has to be redone |
| `X/✏️editor/🎮️commands/🫥️select-opaque-pixels/🧮️coverage/🦀️.rs` (merge and select) | already changed by the patch |
| `X/🧬️schema/🧬️mutations/🧽️erase-similar/🦀️.rs:44-49`, `colour-wave2-lock-eraser-apply.py:255` | nothing: they read the `Canvas` the door produced |

```rust
let asset = document.assets.get(key)?;
let (width, height) = asset_extent(asset).ok()?;
let pixels = asset_pixels(asset, &InlineAssets).ok()?;
let mut left = budget.get();
let url = THUMBNAILS.with_borrow_mut(|cache| cache.resolve(&asset.child_id, &mut left, || thumbnail::render(&pixels, width as usize, height as usize)));
```

No other unmounted file or `colour-wave2-*apply.py` reads document pixels (searched for the owner, `rgba8`, `canvas`, `assets`, `SemioImageSnapshot`). `--check` of the four apply scripts gives the same result with and without the patch: curves and pressure-presets pass; notices (7 anchors) and lock-eraser (2 anchors, `🎨️paint/⌨️keyboard`) **already fail on the tree as it is**, which their owner should know.

## Unverified

- Rust: nothing compiled or run, including the new test. Types and names were checked by reading.
- Warnings (for instance unnecessary qualification) may appear.
- The pending branches cannot occur with inline pixels, so only the model test exercises the pending answers, and no test drives a reader into its branch.
- The `references()` design and the root listing are sketches; the history walk was not traced to the framework door that would host it.
- `apply-inspector-sections.py` and wave notes without scripts were searched by pattern, not read in full.
