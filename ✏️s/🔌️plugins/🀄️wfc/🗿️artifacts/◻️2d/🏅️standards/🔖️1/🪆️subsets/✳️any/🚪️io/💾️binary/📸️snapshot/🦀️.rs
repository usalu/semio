//! 📦️ WFC 2D artifact — binary document surface + laws (constitutional: pack).

//#region 📡️SemioProtocol
/// 📡️ Normative handcrafted binary protocol for this facet (`dialect protocol`).
pub const COMPONENT_PROTOCOL_SEMIO: &str = include_str!("📡️.protocol.semio");
pub const COMPONENT_PROTOCOL_PATH: &str = concat!(module_path!(), "::📡️.protocol.semio");
//#endregion 📡️SemioProtocol

use crate::schema::snapshot::{Wfc2dBitmapMedia, Wfc2dTileMedia, Wfc2dSnapshot};
use store::PackError;

/// 📦️ Encodes a `Wfc2dSnapshot` to its binary pack form.
pub fn encode(document: &Wfc2dSnapshot) -> Vec<u8> {
    pack::snapshot::ArtifactPack::encode_pack(document)
}

/// 📖️ Decodes a `Wfc2dSnapshot` from its binary pack form.
pub fn decode(bytes: &[u8]) -> Result<Wfc2dSnapshot, PackError> {
    <Wfc2dSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes)
}

//#region 🖼️TileMediaRaster
/// 🖼️ Projects a `Bitmap` tile's palette-indexed pixels into a `data:image/png;base64,…` URL — the
/// exact carrier `Canvas2dHost`'s `kind: "image"` layer reads (`layer.dataUrl`, resolved through its
/// own `imageCache`). Both the editor preview and the viewer board paint through this one function,
/// so a bitmap tile really shows its pixels instead of a labelled rectangle.
///
/// It lives in the BINARY io facet rather than in either window because both surfaces need it and a
/// viewer file may never import through the sibling editor module (`policyViewerPurityBreaches`).
/// Encoding goes through `s.stdio.png`'s own encoder — a hand-rolled PNG writer beside it would be a
/// second, drifting implementation of a format this repo already owns.
///
/// Returns `None` for any media that is not a `Bitmap`, for a zero-sized one, and for a payload whose
/// decoded length is not exactly `width * height` — a malformed tile draws its outline rather than
/// failing the whole surface refresh.
pub fn tile_media_png_data_url(media: &Wfc2dTileMedia) -> Option<String> {
    let Wfc2dTileMedia::Bitmap(Wfc2dBitmapMedia { width, height, palette, pixels }) = media else { return None };
    let (width, height) = (*width, *height);
    if width == 0 || height == 0 || palette.is_empty() {
        return None;
    }
    let count = (width as usize).checked_mul(height as usize)?;
    let indices = base64_codec::base64_standard_decode(pixels).ok()?;
    if indices.len() != count {
        return None;
    }
    let mut rgba = Vec::with_capacity(count.checked_mul(4)?);
    for index in indices {
        let colour = palette.get(usize::from(index)).copied().unwrap_or_default();
        rgba.extend_from_slice(&[colour.r.min(255) as u8, colour.g.min(255) as u8, colour.b.min(255) as u8, colour.a.min(255) as u8]);
    }
    use semio_s_artifact_stdio_png::standards::v1_2::subsets::any::{io::{author_png_projection, PngProjection, PngChunkMarker}, schema::snapshot::PngColorType};
    let raster = PngProjection { width, height, bit_depth: 8, color_type: PngColorType::Rgba, interlace: false, plte: None, trns: None, gama: None, chrm: None, srgb: None, phys: None, time: None, bkgd: None, text_chunks: Vec::new(), pixels: rgba, chunk_order: vec![PngChunkMarker::Ihdr, PngChunkMarker::Idat, PngChunkMarker::Iend], unknown_chunks: Vec::new() };
    let bytes = author_png_projection(&raster).ok()?;
    Some(format!("data:image/png;base64,{}", base64_codec::base64_standard_encode(bytes)))
}
//#endregion 🖼️TileMediaRaster

//#region 🚚️Carrier
/// 🚚️ The carrier this facet's `encode`/`decode` speak, named as the schema names the export.
pub type Wfc2dSnapshotBinary = Vec<u8>;
//#endregion 🚚️Carrier

mod native_codec {
use crate::schema::snapshot::Wfc2dSnapshot;
use crate::standards::v1::subsets::any::io::text::snapshot::{Wfc2dSnapshotDsl,wfc2d_document_to_dsl,wfc2d_document_from_dsl};

impl pack::snapshot::ArtifactPack for Wfc2dSnapshotDsl {
    fn encode_pack_with(&self, options: &store::PackEncodeOptions) -> Result<Vec<u8>, store::PackError> {
        let inner = store::pack_rt::encode_document(&Self::__dsl_spec(), &self.__dsl_to_record(), options)?;
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1).map_err(|error| store::PackError::from(error.into_value_error()))?;
        Ok(store::semio_format::wrap_binary(&envelope, &inner))
    }
    fn decode_pack_with(bytes: &[u8], options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        if bytes.is_empty() {
            return Ok(Self::default());
        }
        let (envelope, inner) = store::semio_format::unwrap_binary(bytes).map_err(|error| store::PackError::from(error.into_value_error()))?;
        if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1) {
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("pack envelope mismatch: expected {0}.pack v1, got {1} / Pack-Umschlag passt nicht: erwartet {0}.pack v1, erhalten {1}", <Self as pack::snapshot::ArtifactDsl>::envelope_id(), envelope.binary_token()))));
        }
        let (record, _report) = store::pack_rt::decode_document(&inner, &Self::__dsl_spec(), options)?;
        Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
    }
    fn decode_pack_from_source<S: semio_framework_value::ByteReadSource + ?Sized>(source: &S, options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        if source.byte_len() == 0 {
            return Ok(Self::default());
        }
        let (envelope, inner) = store::semio_format::unwrap_binary_source(source).map_err(|error| store::PackError::from(error.into_value_error()))?;
        if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1) {
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("pack envelope mismatch: expected {0}.pack v1, got {1} / Pack-Umschlag passt nicht: erwartet {0}.pack v1, erhalten {1}", <Self as pack::snapshot::ArtifactDsl>::envelope_id(), envelope.binary_token()))));
        }
        let (record, _report) = store::pack_rt::decode_document_from_source(&inner, &Self::__dsl_spec(), options)?;
        Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
    }
    fn record_spec() -> Option<semio_framework_dsl_record::RecordSpec> {
        Some(Self::__dsl_spec())
    }
}
impl ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot for Wfc2dSnapshotDsl {
    fn reference_snapshot_codec()->Option<::semio_os_kernel::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>>{Some(::semio_os_kernel::os_store::serialization::reference_snapshot_codec::<Self>())}


}

impl pack::snapshot::ArtifactPack for Wfc2dSnapshot {
    
    fn encode_pack_with(&self, options: &store::PackEncodeOptions) -> Result<Vec<u8>, store::PackError> {
        <Wfc2dSnapshotDsl as pack::snapshot::ArtifactPack>::encode_pack_with(&wfc2d_document_to_dsl(self), options)
    }

    fn decode_pack_with(bytes: &[u8], options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        let parsed = <Wfc2dSnapshotDsl as pack::snapshot::ArtifactPack>::decode_pack_with(bytes, options)?;
        wfc2d_document_from_dsl(parsed).map_err(store::os_store::serialization::text_error_to_pack_error)
    }
    fn decode_pack_from_source<S: semio_framework_value::ByteReadSource + ?Sized>(source: &S, options: &store::PackDecodeOptions) -> Result<Self, store::PackError> { Self::decode_pack_from_source_owned(source, options) }

    fn record_spec() -> Option<semio_framework_dsl_record::RecordSpec> {
        <Wfc2dSnapshotDsl as pack::snapshot::ArtifactPack>::record_spec()
    }
}
impl ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot for Wfc2dSnapshot {
    fn reference_snapshot_codec()->Option<::semio_os_kernel::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>>{Some(::semio_os_kernel::os_store::serialization::reference_snapshot_codec::<Self>())}

fn sqlite_snapshot_codec() -> Option<store::os_store::serialization::ArtifactSqliteSnapshotCodec> { Some(<Self as store::os_store::ArtifactSqliteSnapshotOperations>::sqlite_codec()) }
}
/// 🫴️ Declares this owner's controlled native record factories.
impl pack::snapshot::ArtifactNativeSnapshot for Wfc2dSnapshot {
    fn decode_native_snapshot(payload: pack::snapshot::NativeSnapshotInput<'_>, control: &mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>) -> Result<Self, semio_framework_value::ValueError> {
        store::decode_native_snapshot_record(payload, <Self as pack::snapshot::ArtifactDsl>::envelope_id(), Wfc2dSnapshotDsl::__dsl_spec_producer(), |record, native| {
            let maximum = native.maximum_bytes();
            crate::standards::v1::subsets::any::io::text::snapshot::controlled_native::construct(record, native, maximum)
        }, control)
    }
    fn encode_native_snapshot(&self, encoding: pack::snapshot::NativeSnapshotEncoding, control: &mut semio_framework_value::NativeEncodeControl<'_>) -> Result<store::io_schema::IoPayload, semio_framework_value::ValueError> {
        store::encode_native_snapshot_record(encoding, <Self as pack::snapshot::ArtifactDsl>::envelope_id(), Wfc2dSnapshotDsl::__dsl_spec_producer(), |native| crate::standards::v1::subsets::any::io::text::snapshot::controlled_native::project(self, native), control)
    }
}
}
