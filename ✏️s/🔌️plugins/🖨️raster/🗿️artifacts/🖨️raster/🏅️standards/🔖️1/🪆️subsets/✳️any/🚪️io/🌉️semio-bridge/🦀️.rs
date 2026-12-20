//! 🌉️ The semio image bridge: dialects, io keys, format conversions and png canonicalization.

use super::*;

//#region 🔖️SemioBridge

const SEMIO_IMAGE_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("image") };
pub const PNG_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.png", standard: StandardId("1.2"), subset: SubsetId::ANY };
/// 🔌️ Registers the image subset and its pixel conversions with PNG once.
pub fn ensure_stdio_image_and_png_registered() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        semio_s_artifact_stdio_semio_image::io::register();
        (semio_s_artifact_stdio_semio_image_import::CONVERSION.register)();
        (semio_s_artifact_stdio_semio_image_export::CONVERSION.register)();
        semio_s_artifact_stdio_png::register();
    });
}

/// 🗝️ Mirrors `io::IoKey::from_owner_counterpart` (private to the io module) for the four fixed
/// owner/counterpart pairs this bridge dispatches.
pub fn semio_io_key(owner: &Dialect, direction: IoDirection, counterpart: &Dialect) -> IoKey {
    IoKey {
        artifact_kind: owner.artifact_kind.into(),
        standard: owner.standard.0.into(),
        subset: owner.subset.0.into(),
        direction,
        format_kind: counterpart.artifact_kind.into(),
        format_standard: counterpart.standard.0.into(),
        format_subset: counterpart.subset.0.into(),
    }
}

/// 🚪️ Dispatches a decoded foreign pixel snapshot (`PngSnapshot`/`BmpSnapshot`/`GifSnapshot`/
/// `JpgSnapshot`/`TiffSnapshot`) → `s.stdio.semio/v1/image` through stdio's own registered
/// deserializer for that dialect — the honest, structured way to reach an image's real
/// width/height/RGBA8 frames without this plugin ever touching the wire format itself.
pub fn semio_image_from_format<T: pack::snapshot::ArtifactPack>(snapshot: &T, format: Dialect) -> Result<SemioImageSnapshot, String> {
    ensure_stdio_image_and_png_registered();
    let payload = IoPayload::Binary(<T as pack::snapshot::ArtifactPack>::encode_pack(snapshot));
    let key = semio_io_key(&SEMIO_IMAGE_DIALECT, IoDirection::Import, &format);
    let composed = ::semio_framework_async::poll::resolve_ready(io_dispatch(&key, &[ErasedComposeSource { dialect: format, payload }])).map_err(|error| error.message)?;
    let IoPayload::Binary(bytes) = composed.payload else { return Err("s.stdio.semio image composer returned a non-binary payload".into()) };
    <SemioImageSnapshot as pack::snapshot::ArtifactPack>::decode_pack(&bytes).map_err(|error| format!("{error:?}"))
}

/// 🚪️ Dispatches `s.stdio.semio/v1/image` → the target format's own typed snapshot through stdio's
/// registered serializer for that dialect. The caller then hands that snapshot to the format's own
/// real byte encoder (`encode_png`/`encode_bmp`/…) — never a hand-rolled writer here.
pub fn semio_image_to_format<T: pack::snapshot::ArtifactPack>(image: &SemioImageSnapshot, format: Dialect) -> Result<T, String> {
    ensure_stdio_image_and_png_registered();
    let payload = IoPayload::Binary(<SemioImageSnapshot as pack::snapshot::ArtifactPack>::encode_pack(image));
    let key = semio_io_key(&SEMIO_IMAGE_DIALECT, IoDirection::Export, &format);
    let composed = ::semio_framework_async::poll::resolve_ready(io_dispatch(&key, &[ErasedComposeSource { dialect: SEMIO_IMAGE_DIALECT, payload }])).map_err(|error| error.message)?;
    let IoPayload::Binary(bytes) = composed.payload else { return Err(format!("{} composer returned a non-binary payload", format.artifact_kind)) };
    <T as pack::snapshot::ArtifactPack>::decode_pack(&bytes).map_err(|error| format!("{error:?}"))
}

/// 🚪️ Dispatches real `png` bytes → `s.stdio.semio/v1/image` through stdio's real PNG deserializer
/// (`io_dispatch`) — the honest, structured way to learn a decoded image's real width/height/pixels.
pub fn semio_image_from_png_bytes(raw_png_bytes: &[u8]) -> Result<SemioImageSnapshot, String> {
    ensure_stdio_image_and_png_registered();
    let png_snapshot: PngSnapshot = semio_s_artifact_stdio_png::standards::v1_2::subsets::any::io::decode_png(raw_png_bytes)?;
    semio_image_from_format(&png_snapshot, PNG_DIALECT)
}

/// 🚪️ Dispatches `s.stdio.semio/v1/image` → real `png` bytes through stdio's real PNG serializer
/// (`io_dispatch`) plus its own real byte encoder — never a hand-rolled PNG writer.
pub fn png_bytes_from_semio_image(image: &SemioImageSnapshot) -> Result<Vec<u8>, String> {
    let png_snapshot: PngSnapshot = semio_image_to_format(image, PNG_DIALECT)?;
    semio_s_artifact_stdio_png::standards::v1_2::subsets::any::io::encode_png(&png_snapshot)
}

/// 🧩️ Ticket `26/08/12/UNIFIED-COMPOSABLE-ARTIFACT-SYSTEM`: real bidirectional CHILD-CONTENT
/// converters between this plugin's own `RasterImageAsset` (mime+bytes, the mutation-payload/
/// working-scene shape) and the composed `s.stdio.semio/v1/image` child's real content
/// (`SemioImageSnapshot`, decoded RGBA8 pixels) — reuses the SAME real png↔semio/image bridge above,
/// never a stub. Only `image/png` is lossless today (the only mime this plugin ever produces, via
/// `raster_document_from_dwg_drawing`/`raster_image_layer_and_asset` below); any other mime is honestly
/// reported as an error, never silently coerced.
pub fn semio_image_snapshot_from_raster_asset(asset: &RasterImageAsset) -> Result<SemioImageSnapshot, String> {
    match asset.mime.as_str() {
        "image/png" => semio_image_from_png_bytes(&asset.data),
        RASTER_IMAGE_PACK_MIME => <SemioImageSnapshot as pack::snapshot::ArtifactPack>::decode_pack(&asset.data).map_err(|error| format!("semio_image_snapshot_from_raster_asset: the image pack does not decode: {error}")),
        other => Err(format!("semio_image_snapshot_from_raster_asset: unsupported mime {other:?} (image/png and {RASTER_IMAGE_PACK_MIME} round-trip)")),
    }
}

/// 🧊️ The media type of an asset whose bytes are the `s.stdio.semio/v1/image` pack of its decoded image: the lossless
/// carrier a replayed `paint-stroke` mints its painted image through and its inverse restores the prior image through
/// — every pixel, profile and metadata entry survives the round trip and no replay ever encodes a PNG.
pub const RASTER_IMAGE_PACK_MIME: &str = "application/x-semio-image";

/// 🧊️ `image` as an asset in the lossless [`RASTER_IMAGE_PACK_MIME`] carrier.
pub fn raster_image_pack_asset(image: &SemioImageSnapshot) -> RasterImageAsset {
    RasterImageAsset { mime: RASTER_IMAGE_PACK_MIME.into(), data: <SemioImageSnapshot as pack::snapshot::ArtifactPack>::encode_pack(image) }
}


/// 🖼️ Encodes the first decoded frame for a layer preview.
pub fn raster_asset_from_semio_image_snapshot(image: &SemioImageSnapshot) -> Result<RasterImageAsset, String> {
    let pixel_count = validate_extent(image.width, image.height).map_err(|error| error.to_string())?;
    let frame = image.frames.first().ok_or("a preview requires a decoded image frame")?;
    if frame.rgba8.len() != pixel_count * 4 {
        return Err("a preview frame must match the RGBA8 extent".into());
    }
    let preview = RasterImage { width: image.width, height: image.height, pixels: frame.rgba8.clone() };
    let data = semio_framework_pixels::encode_png(&preview).map_err(|error| error.to_string())?;
    Ok(RasterImageAsset { mime: "image/png".into(), data })
}

/// 🌉️🌉️ Round-trips raw PNG bytes through `s.stdio.semio/v1/image` (import then export) via the
/// real 2-hop `io_compose_via` seam — canonicalizes a renderer's raw output through stdio's own
/// codec rather than trusting it verbatim.
/// 🌉️🌉️ `pub` (not `fn` as it was inside `⚙️engine`): now called cross-module from `🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/
/// 🦀️.rs`'s `raster_composite_media` (rule 4: `AppIo`-adjacent behaviour lives in the app).
pub fn canonicalize_png_bytes(raw_png_bytes: &[u8]) -> Result<Vec<u8>, String> {
    ensure_stdio_image_and_png_registered();
    let png_snapshot = semio_s_artifact_stdio_png::standards::v1_2::subsets::any::io::decode_png(raw_png_bytes)?;
    let payload = IoPayload::Binary(<PngSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&png_snapshot));
    let hub_key = semio_io_key(&SEMIO_IMAGE_DIALECT, IoDirection::Import, &PNG_DIALECT);
    let target_key = semio_io_key(&SEMIO_IMAGE_DIALECT, IoDirection::Export, &PNG_DIALECT);
    let composed = ::semio_framework_async::poll::resolve_ready(io_compose_via(&hub_key, &target_key, &[ErasedComposeSource { dialect: PNG_DIALECT, payload }])).map_err(|error| error.message)?;
    let IoPayload::Binary(bytes) = composed.payload else { return Err("s.stdio.png composer returned a non-binary payload".into()) };
    let png_snapshot = <PngSnapshot as pack::snapshot::ArtifactPack>::decode_pack(&bytes).map_err(|error| format!("{error:?}"))?;
    semio_s_artifact_stdio_png::standards::v1_2::subsets::any::io::encode_png(&png_snapshot)
}
//#endregion 🔖️SemioBridge
