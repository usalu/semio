//! 🧿️ The conversion-graph edges between `s.raster.raster` and `s.stdio.semio@v1/image`.
//!
//! Export composites the visible layers over the canvas rectangle into one RGBA8 frame; a document that is exactly one
//! untouched image layer hands back that layer's image unchanged. Import makes one canvas-centred pixel layer per frame,
//! the first one visible. Pixels are straight-alpha RGBA8, row-major from the top left, y down, one pixel per document unit.

use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_framework_diagnostic::{Diagnostic, FaultCode, FaultScope, Severity, TextSpan};
use semio_framework_pixels::editing::validate_extent;
use semio_framework_value::{NativeEncodeControl, ValueError, ValueRefusalKind};
use semio_framework_value_native_owned::native_decoding::NativeDecodeControl;
use semio_os_kernel::io::io_mechanism::{deserializer_entry, serializer_entry, ArchiveChildren, Deserializer, IoEntry, IoRunControl, Serializer};
use semio_os_kernel::io::io_schema::{IoError, IoFidelity, IoOutcome, IoPayload, IoResult};
use semio_s_artifact_raster_raster_io::{raster_composite_image_with, raster_document_from_semio_image, raster_view_bounds};
use semio_s_artifact_raster_raster_model::io::text::snapshot::record::RasterNativeDocument;
use semio_s_artifact_raster_raster_model::snapshot::{retire_raster_snapshot, RasterSnapshot};
use semio_s_artifact_raster_raster_model::{create_pixel_layer, create_raster_id, image_content_child_handle, RasterBlendMode, RasterCanvas, RasterLayerNode, RasterTransform, RASTER_DIALECT, RASTER_OWNED_MAP_CAPACITY};
use semio_s_artifact_stdio_semio_image::schema::snapshot::{SemioImageMetadataEntry, SemioImageSnapshot};
use std::sync::{Arc, OnceLock};

/// 🖼️ The image hub dialect.
pub const IMAGE_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("image") };

const DEFAULT_TITLE: &str = "Image";
const TITLE_KEY: &str = "title";

//#region 🔖️Owner
/// 🧹️ A decoded raster document that retires its fail-closed owned maps when the edge is done with it.
pub struct RasterDocumentOwner(Option<RasterSnapshot>);

impl RasterDocumentOwner {
    /// 🏗️ Takes ownership of a document.
    pub fn new(document: RasterSnapshot) -> Self {
        Self(Some(document))
    }
    /// 👁️ The owned document.
    pub fn document(&self) -> &RasterSnapshot {
        self.0.as_ref().expect("a raster owner holds its document until drop")
    }
}

impl Drop for RasterDocumentOwner {
    fn drop(&mut self) {
        if let Some(document) = self.0.take() {
            retire_raster_snapshot(document);
        }
    }
}

impl pack::snapshot::ArtifactPack for RasterDocumentOwner {
    fn encode_pack_with(&self, options: &store::PackEncodeOptions) -> Result<Vec<u8>, store::PackError> {
        self.document().encode_pack_with(options)
    }
    fn decode_pack_with(bytes: &[u8], options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        RasterSnapshot::decode_pack_with(bytes, options).map(Self::new)
    }
    fn decode_pack_from_source<S: semio_framework_value::ByteReadSource + ?Sized>(source: &S, options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        RasterSnapshot::decode_pack_from_source(source, options).map(Self::new)
    }
}

impl pack::snapshot::ArtifactNativeSnapshot for RasterDocumentOwner {
    fn decode_native_snapshot(payload: pack::snapshot::NativeSnapshotInput<'_>, control: &mut NativeDecodeControl<'_>) -> Result<Self, ValueError> {
        store::decode_native_snapshot_record(payload, envelope_id(), RasterNativeDocument::__dsl_spec_producer(), |record, native| RasterNativeDocument::__dsl_from_record_controlled(record, native)?.into_snapshot(usize::MAX, native).map(Self::new), control)
    }
    fn encode_native_snapshot(&self, encoding: pack::snapshot::NativeSnapshotEncoding, control: &mut NativeEncodeControl<'_>) -> Result<IoPayload, ValueError> {
        store::encode_native_snapshot_record(encoding, envelope_id(), RasterNativeDocument::__dsl_spec_producer(), |native| RasterNativeDocument::from_snapshot(self.document(), usize::MAX, native)?.__dsl_to_record_controlled(native), control)
    }
}

fn envelope_id() -> &'static str {
    <RasterSnapshot as pack::snapshot::ArtifactDsl>::envelope_id()
}
//#endregion 🔖️Owner

//#region 🔖️Conversion
/// ⚠️ One kind of information a conversion left behind.
fn loss(code: &'static str, en: String, de: String) -> Diagnostic {
    Diagnostic { code: FaultCode::new(code), severity: Severity::Warning, span: TextSpan::at(1, 1), message: format!("{en} | {de}"), expected: None, scope: FaultScope::default() }
}

/// 🎯️ The image of a document that is nothing but one untouched image layer on its own canvas.
fn plain_source(document: &RasterSnapshot) -> Option<Arc<SemioImageSnapshot>> {
    let [RasterLayerNode::Pixel { visible: true, clipping: false, opacity, blend_mode: RasterBlendMode::Normal, transform, mask: None, width, height, image_key: Some(key), content: None, .. }] = document.layers.as_slice() else { return None };
    let image = document.assets.get(key)?.local_owner::<SemioImageSnapshot>()?;
    let untouched = *opacity == 1.0 && *transform == RasterTransform::default() && width.is_none_or(|width| width == image.width) && height.is_none_or(|height| height == image.height);
    let frame = image.frames.first()?;
    (untouched && document.canvas == RasterCanvas::centered(image.width, image.height) && frame.rgba8.len() == image.width as usize * image.height as usize * 4).then_some(image)
}

fn title_of(image: &SemioImageSnapshot) -> &str {
    image.metadata.iter().find(|entry| entry.key.eq_ignore_ascii_case(TITLE_KEY)).map_or(DEFAULT_TITLE, |entry| entry.value.as_str())
}

fn set_title(image: &mut SemioImageSnapshot, title: &str) {
    match image.metadata.iter_mut().find(|entry| entry.key.eq_ignore_ascii_case(TITLE_KEY)) {
        Some(entry) => entry.value = title.into(),
        None => image.metadata.push(SemioImageMetadataEntry { key: TITLE_KEY.into(), value: title.into() }),
    }
}

#[derive(Default)]
struct Census {
    hidden: usize,
    editable: usize,
    asset_extras: bool,
}

fn census(document: &RasterSnapshot, layers: &[RasterLayerNode], found: &mut Census) {
    for layer in layers {
        if !semio_s_artifact_raster_raster_model::layer_visible(layer) {
            found.hidden += 1;
            continue;
        }
        match layer {
            RasterLayerNode::Group { children, .. } => census(document, children, found),
            RasterLayerNode::Pixel { content, image_key, .. } => {
                found.editable += usize::from(content.is_some());
                let image = image_key.as_ref().and_then(|key| document.assets.get(key)).and_then(|asset| asset.local_owner::<SemioImageSnapshot>());
                found.asset_extras |= image.is_some_and(|image| image.frames.len() > 1 || image.icc.is_some() || !image.metadata.is_empty());
            }
            RasterLayerNode::Adjustment { .. } => {}
        }
    }
}

/// 📤️ The document as one image, with a diagnostic for every kind of information the image cannot hold.
pub fn raster_to_image(document: &RasterSnapshot, checkpoint: &mut dyn FnMut() -> Result<(), String>) -> Result<(SemioImageSnapshot, Vec<Diagnostic>), String> {
    let title = document.title.as_deref();
    let mut diagnostics = Vec::new();
    let image = if let Some(source) = plain_source(document) {
        let mut image = SemioImageSnapshot::clone(&source);
        image.frames.truncate(1);
        if source.frames.len() > 1 {
            diagnostics.push(loss("raster.image.asset-frames-dropped", "only the first frame of the layer image is kept".into(), "nur das erste Einzelbild des Ebenenbilds bleibt erhalten".into()));
        }
        if let Some(title) = title.filter(|title| *title != title_of(&source)) {
            set_title(&mut image, title);
        }
        if let [RasterLayerNode::Pixel { name, locked, .. }] = document.layers.as_slice() {
            if name != title.unwrap_or_default() || *locked {
                diagnostics.push(loss("raster.image.layer-properties-dropped", "the layer name and lock are left out".into(), "Ebenenname und Sperre werden weggelassen".into()));
            }
        }
        image
    } else {
        let mut image = raster_composite_image_with(document, checkpoint)?;
        if let Some(title) = title.filter(|title| *title != DEFAULT_TITLE) {
            set_title(&mut image, title);
        }
        let mut found = Census::default();
        census(document, &document.layers, &mut found);
        diagnostics.push(loss("raster.image.layers-flattened", "layers, their names, masks, adjustments and blending are composited into one image".into(), "Ebenen samt Namen, Masken, Korrekturen und Mischmodi werden zu einem Bild zusammengerechnet".into()));
        if found.hidden > 0 {
            diagnostics.push(loss("raster.image.hidden-layers-dropped", format!("{} hidden layer(s) are left out", found.hidden), format!("{} ausgeblendete Ebene(n) werden weggelassen", found.hidden)));
        }
        if found.editable > 0 {
            diagnostics.push(loss("raster.image.editable-content-rasterized", format!("{} text or shape layer(s) become pixels", found.editable), format!("{} Text- oder Formebene(n) werden zu Pixeln", found.editable)));
        }
        if found.asset_extras {
            diagnostics.push(loss("raster.image.asset-metadata-dropped", "colour profiles, metadata and further frames of layer images are left out".into(), "Farbprofile, Metadaten und weitere Einzelbilder der Ebenenbilder werden weggelassen".into()));
        }
        let canvas = document.canvas;
        let (right, bottom) = (canvas.x + f64::from(canvas.width), canvas.y + f64::from(canvas.height));
        if raster_view_bounds(document).is_some_and(|[left, top, far, low]| left < canvas.x || top < canvas.y || far > right || low > bottom) {
            diagnostics.push(loss("raster.image.outside-canvas-clipped", "pixels outside the canvas are cut off".into(), "Pixel ausserhalb der Arbeitsfläche werden abgeschnitten".into()));
        }
        if canvas != RasterCanvas::centered(canvas.width, canvas.height) {
            diagnostics.push(loss("raster.image.canvas-origin-dropped", "the canvas position is left out".into(), "die Lage der Arbeitsfläche wird weggelassen".into()));
        }
        image
    };
    if !document.guides.is_empty() {
        diagnostics.push(loss("raster.image.guides-dropped", format!("{} guide(s) are left out", document.guides.len()), format!("{} Hilfslinie(n) werden weggelassen", document.guides.len())));
    }
    Ok((image, diagnostics))
}

/// 📥️ One document whose layers hold the frames of `source`, with a diagnostic for every loss.
pub fn image_to_raster(source: &SemioImageSnapshot) -> Result<(RasterSnapshot, Vec<Diagnostic>), String> {
    let pixels = validate_extent(source.width, source.height).map_err(|error| error.to_string())?;
    if source.frames.is_empty() || source.frames.iter().any(|frame| frame.rgba8.len() != pixels * 4) {
        return Err("the image needs at least one frame of width x height RGBA pixels | das Bild braucht mindestens ein Einzelbild aus Breite x Höhe RGBA-Pixeln".into());
    }
    let mut diagnostics = Vec::new();
    if source.bit_depth > 8 {
        diagnostics.push(loss("raster.image.bit-depth-reduced", format!("{} bits per channel are reduced to 8", source.bit_depth), format!("{} Bit je Kanal werden auf 8 reduziert", source.bit_depth)));
    }
    let kept = source.frames.len().min(RASTER_OWNED_MAP_CAPACITY);
    if kept < source.frames.len() {
        let dropped = source.frames.len() - kept;
        diagnostics.push(loss("raster.image.frames-dropped", format!("{dropped} frame(s) beyond the first {kept} are left out"), format!("{dropped} Einzelbild(er) nach den ersten {kept} werden weggelassen")));
    }
    let frame_image = |index: usize| SemioImageSnapshot {
        schema: source.schema.clone(),
        width: source.width,
        height: source.height,
        colorspace: source.colorspace,
        bit_depth: source.bit_depth.min(8),
        frames: vec![source.frames[index].clone()],
        icc: source.icc.clone(),
        metadata: source.metadata.clone(),
    };
    let title = title_of(source).to_owned();
    let mut document = raster_document_from_semio_image(frame_image(0), "image", &title)?;
    for index in 1..kept {
        let image = frame_image(index);
        let key = create_raster_id("image-asset");
        let mut layer = create_pixel_layer(&format!("{title} {}", index + 1), image.width, image.height);
        if let RasterLayerNode::Pixel { visible, image_key, .. } = &mut layer {
            *visible = false;
            *image_key = Some(key.clone());
        }
        let handle = image_content_child_handle(&key, &image).with_local_owner(Arc::new(image));
        if let Err(rejected) = document.assets.insert(key, handle) {
            retire_raster_snapshot(document);
            return Err(rejected.reason.into());
        }
        document.layers.push(layer);
    }
    Ok((document, diagnostics))
}
//#endregion 🔖️Conversion

//#region 🔖️Edges
fn refused(message: impl Into<String>) -> IoError {
    IoError::from_value_error(ValueError::new(ValueRefusalKind::InvalidValue, message.into()))
}

/// 📤️ `s.raster.raster` → `s.stdio.semio@v1/image`.
pub struct RasterIntoImage;

impl Serializer<RasterDocumentOwner> for RasterIntoImage {
    const INTO: Dialect = IMAGE_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &RasterDocumentOwner, _: &ArchiveChildren, control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let (image, diagnostics) = raster_to_image(from.document(), &mut || control.checkpoint().map_err(|error| error.to_string())).map_err(refused)?;
        Ok(IoOutcome { value: IoPayload::Binary(pack::snapshot::ArtifactPack::encode_pack(&image)), diagnostics })
    }
}

/// 📥️ `s.stdio.semio@v1/image` → `s.raster.raster`.
pub struct ImageIntoRaster;

impl Deserializer<RasterDocumentOwner> for ImageIntoRaster {
    const FROM: Dialect = IMAGE_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn deserialize(payload: &IoPayload, control: &mut IoRunControl<'_, '_>) -> IoResult<RasterDocumentOwner> {
        control.checkpoint().map_err(IoError::from_value_error)?;
        let IoPayload::Binary(bytes) = payload else { return Err(refused("the image hub payload is binary | die Nutzlast des Bildformats ist binär")) };
        let image = <SemioImageSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes).map_err(|error| refused(format!("{error:?}")))?;
        let (document, diagnostics) = image_to_raster(&image).map_err(refused)?;
        Ok(IoOutcome { value: RasterDocumentOwner::new(document), diagnostics })
    }
}

/// 🚪️ The raster edges of the conversion graph.
pub fn io_entries() -> &'static [IoEntry] {
    static ENTRIES: OnceLock<Vec<IoEntry>> = OnceLock::new();
    ENTRIES.get_or_init(|| vec![serializer_entry::<RasterDocumentOwner, RasterIntoImage>(RASTER_DIALECT), deserializer_entry::<RasterDocumentOwner, ImageIntoRaster>(RASTER_DIALECT)]).as_slice()
}
//#endregion 🔖️Edges
