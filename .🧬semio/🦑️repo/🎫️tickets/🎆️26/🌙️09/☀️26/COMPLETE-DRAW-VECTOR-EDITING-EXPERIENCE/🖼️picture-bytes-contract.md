# 🖼️ Contract of `picture-bytes-core` (pictures stored as their original bytes)

Version 2, 2026-12-24 12:45 (changes: limits, tagged source, shared original, no hashing per frame). A = list `picture-bytes-core` and producers; B = list `picture-bytes-readers`.
`ANY` = `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any`.

## Asset

```rust
pub struct DrawingImageAsset {             // derives and serde casing as today
    pub width: u32,                        // upright: EXIF orientation applied
    pub height: u32,
    pub media_type: PagedUtf8<{usize::MAX}>,   // "image/png" | "image/jpeg"
    pub source: DrawingImageSource,
}
#[value(tag = "kind", rename_all = "camelCase")]   // derives like FillStyle (DslEnum)
pub enum DrawingImageSource {
    Inline {                               // stage 2 ADDS `Reference { hash, byte_size }`
        hash: PagedUtf8<{usize::MAX}>,     // SHA-256 of `data`, 64 lower-case hex digits, set at admission
        #[dsl(base64)]
        #[value(with = "semio_framework_value::bytes::text")]
        data: Vec<u8>,                     // the original file, private metadata removed, orientation kept
    },
}
```
```ts
export type DrawingImageSource = { kind:"inline"; hash:string; data:string /* base64 */ };
export interface DrawingImageAsset { width:number; height:number; mediaType:"image/png"|"image/jpeg"; source:DrawingImageSource }
```
`samples` and `drawing_image_samples` are gone. **Raw or base64:** `data` is an intrinsic bytes value: the binary codec carries it raw, JSON as base64. **SQLite** asset row: `kind` text, `hash` text, `byte_size` integer, `data` blob (NULL once a `reference` variant exists).

## Module (new, A writes it)

Rust `semio_s_artifact_draw_drawing_model::picture_pixels` (`ANY/🧬️schema/🖼️picture-pixels/🦀️.rs`); TS `ANY/🧬️schema/🖼️picture-pixels/🟦️.ts`. `🖼️picture-original` stays unmounted (stage 2).

```rust
pub enum PictureFault { Unreadable, Variant, TooManyPixels, FileTooLarge }
impl PictureFault { pub const fn code(self) -> &'static str }   // drawing.import.image-unreadable | -variant | -pixel-limit | -file-limit
pub const PICTURE_PIXEL_LIMIT: u64 = 50_331_648;
pub const PICTURE_FILE_LIMIT: usize = 26_214_400;      // base64 34.9 MB, inside the 64 MiB edit
pub struct PictureInfo { pub media_type: &'static str, pub width: u32, pub height: u32, pub orientation: semio_framework_pixels::Orientation }
pub fn probe(bytes: &[u8]) -> Result<PictureInfo, PictureFault>;          // header only, no decode
// JPEG decodes at 1/2, 1/4 or 1/8 in the DCT when `longest_side` allows; PNG has no scaled decode (48 MP costs about 200 MB while it decodes).
// Exports ask with the size they actually paint; only a picture painted at full size is decoded at full size.
pub fn data_uri(asset: &DrawingImageAsset) -> String;                      // the original file, no re-encode
pub fn content_hash(data: &[u8]) -> String;                               // admission only
pub fn original(asset: &DrawingImageAsset) -> Arc<[u8]>;                  // one shared copy per content per process (registry of weak handles): a plan clones the handle, never the bytes
pub fn key(asset: &DrawingImageAsset) -> [u8; 32];                         // the STORED hash, parsed; hashes nothing
pub fn cached(key: &[u8; 32], longest_side: Option<u32>) -> Option<Arc<RasterImage>>;
pub struct PixelsProgress { pub completed: usize, pub total: usize, pub done: bool }
pub struct AssetPixelsJob;                                                  // RetireOwned
impl AssetPixelsJob {
    pub fn new(asset: &DrawingImageAsset, longest_side: Option<u32>) -> Result<Self, PictureFault>;   // copies what it needs
    pub fn next_copy_byte_demand(&self) -> Result<usize, PictureFault>;
    pub fn next_capacity_byte_demand(&self) -> Result<usize, PictureFault>;
    pub fn next_depth_demand(&self) -> Result<usize, PictureFault>;
    pub fn advance(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<(PixelsProgress, RetainedCloneProgress), PictureFault>;
    pub fn result(&self) -> Option<Arc<RasterImage>>;                      // upright straight RGBA; also cached
    pub fn cancel(&mut self);
}
```
TS: `probePicture(bytes)`, `pictureDataUri(asset)`, `pictureContentHash(bytes)`, `pictureOriginal(asset)`, `pictureKey(asset)`, `cachedPicture(key,longestSide?)`, `class AssetPixelsJob { constructor(asset,longestSide?); advance(grant:RetainedCloneGrant):{progress,receipt}; result():RasterImage|undefined; cancel() }`; faults are `RangeError(code)`.

**Cache rule:** per process, never persisted, key = (content hash, longest_side). Screen asks with `longest_side` rounded up to a power of two, at most 2048 (the picture is averaged down, never up); exports and trace ask `None`. Least recently used entries go first above 96 MiB. A reader that finds nothing starts a job, shows its progress and paints a placeholder ("Picture is loading" / "Bild wird geladen"; on a fault "Picture unavailable" / "Bild nicht verfügbar"). SVG and PDF embed the file (`data_uri` / the JPEG bytes) and apply `orientation` as a transform; they decode only where they must re-encode.

**Faults to sentences:** the codes go into the draw fault notices (A writes EN and DE).

## Added with the producers

`PICTURE_SIDE_LIMIT = 16_384` (a longer side is `TooManyPixels`). Admission for every producer: `AdmissionJob::new(file_bytes)?` then `advance()` until it answers the asset (metadata removed, hashed); `asset_name(&asset)` = `image-asset-<hash>`.

## Files A edits (B stays out)
`ANY/🧬️schema/{🦀️.rs,🟦️.ts,🔣️.json,🛰️.proto,🔗️.graphql,✅️validation,📸️snapshot,🔺️diff,📢️fault-notices,🖼️picture-pixels}`, `ANY/🧱️…/📥️import-image-asset`, `ANY/🚪️io/{🖼️image,💾️binary,🪶️sqlite,📝️text,📥️import}`, `ANY/✏️editor/**`, `🔨️modules/🏠️host/**`.
B: `ANY/🧬️schema/{🎬️scene,🎨️fill,🧵️vector,🧮️geometry}`, `ANY/🚪️io/📤️export`, the painter. `🚪️io/🖼️image` disappears: B replaces its uses (`drawing_image_png`, `drawing_image_data_uri`) with this module.

## Fixtures (both use them)
`ANY/🧬️schema/🖼️picture-pixels/🧫️fixtures/🔣️.json`: a 3×2 RGBA PNG and a 16×8 JPEG, both tagged orientation 6, with the upright pixels `sharp` gives (`tolerance` per channel).

List path when written: `T/🧾️edits/picture-bytes-core.json`, ordered after `orientation` and `picture-metadata`; it replaces `picture-asset` in the checker.
