//! 🏭️ The vector and gif bridges of the raster format transfer: drawing dialects, page fitting, svg composition, the gif 87a remap and the dwg document builder.

use super::*;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint2;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioTransform;
use semio_s_artifact_stdio_semio_drawing::schema::geometry::{compose_affine, flatten_segments, semio_transform_affine, transformed_segments};
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawCanvas, DrawLayer, DrawNode, SemioDrawingSnapshot, STDIO_SEMIODRAWING_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_svg::SvgSnapshot;

const SEMIO_DRAWING_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("drawing") };
const SVG_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.svg", standard: StandardId("1.1"), subset: SubsetId::ANY };
/// 🪟️ The four other pixel formats stdio's own `s.stdio.semio/v1/image` hub already bridges both
/// ways (`🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/🚪️io/🦀️.rs:91-105` registers
/// all five `SemioImageFrom*`/`SemioImageTo*` pairs in ONE `register_composer_entries` call). Every
/// pixel hop in this subset's io leaves goes through that hub — this plugin never hand-rolls a
/// PNG/BMP/GIF/JPEG/TIFF byte codec of its own.
pub const BMP_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.bmp", standard: StandardId("v3"), subset: SubsetId::ANY };
pub const JPG_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.jpg", standard: StandardId("jfif-1.01"), subset: SubsetId::ANY };
pub const TIFF_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.tiff", standard: StandardId("6.0"), subset: SubsetId::ANY };
/// 🎞️ The hub bridges GIF at **89a** only (that is the standard the `SemioImageFromGif`/`ToGif`
/// leaves declare), while this subset's own gif leaf is declared at `87a`. The gif leaves therefore
/// hop `semio/image ↔ gif@89a` for the palette work (real 1:1 quantization, never a local
/// re-implementation) and then remap the 89a snapshot onto stdio's own `87a` `GifSnapshot`/
/// `encode_gif`, which is what actually writes the `GIF87a` bytes this dialect promises.
pub const GIF89A_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.gif", standard: StandardId("89a"), subset: SubsetId::ANY };

/// 🔌️ Registers the drawing engine and its conversions once, on top of the image and png engines every raster bridge needs.
pub fn ensure_stdio_drawing_registered() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        ensure_stdio_image_and_png_registered();
        semio_s_artifact_stdio_semio_base_registry::io::register();
        semio_s_artifact_stdio_semio_drawing::io::register();
        for conversion in [semio_s_artifact_stdio_semio_drawing_import::CONVERSION, semio_s_artifact_stdio_semio_drawing_export::CONVERSION] { (conversion.register)(); }
    });
}

/// 🌐️ World-space bounds `[min_x, min_y, max_x, max_y]` of everything `world` paints (group
/// transforms applied, arcs and curves flattened, text anchors included); `None` when it paints nothing.
fn world_drawing_bounds(world: &SemioDrawingSnapshot) -> Option<[f64; 4]> {
    fn walk(node: &DrawNode, matrix: [f64; 6], bounds: &mut Option<[f64; 4]>) {
        let mut include = |p: [f64; 2]| {
            let (x, y) = (matrix[0] * p[0] + matrix[2] * p[1] + matrix[4], matrix[1] * p[0] + matrix[3] * p[1] + matrix[5]);
            let b = bounds.get_or_insert([x, y, x, y]);
            *b = [b[0].min(x), b[1].min(y), b[2].max(x), b[3].max(y)];
        };
        match node {
            DrawNode::Group { transform, children } => {
                let inner = compose_affine(&matrix, &semio_transform_affine(transform));
                children.iter().for_each(|child| walk(child, inner, bounds));
            }
            DrawNode::Path { segments, .. } => flatten_segments(segments, 16.0).iter().flat_map(|(points, _)| points).for_each(|p| include(*p)),
            DrawNode::Text { at, .. } => include([at.x, at.y]),
            DrawNode::Image { at, width, height, .. } => {
                include([at.x, at.y]);
                include([at.x + width, at.y + height]);
            }
        }
    }
    let mut bounds = None;
    world.layers.iter().for_each(|layer| walk(&layer.root, [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], &mut bounds));
    bounds
}

/// 🗺️ `node` baked through `matrix` (group transforms folded in, arcs become cubics under the mirror).
fn page_node(node: &DrawNode, matrix: [f64; 6]) -> DrawNode {
    let apply = |p: &SemioPoint2| SemioPoint2 { x: matrix[0] * p.x + matrix[2] * p.y + matrix[4], y: matrix[1] * p.x + matrix[3] * p.y + matrix[5] };
    match node {
        DrawNode::Group { transform, children } => {
            let inner = compose_affine(&matrix, &semio_transform_affine(transform));
            DrawNode::Group { transform: SemioTransform::identity(), children: children.iter().map(|child| page_node(child, inner)).collect() }
        }
        DrawNode::Path { segments, style } => DrawNode::Path { segments: transformed_segments(segments, &matrix), style: style.clone() },
        DrawNode::Text { value, at, style, metadata } => { let mut metadata = metadata.clone().unwrap_or_default(); let inner = metadata.transform.as_ref().map_or([1.0,0.0,0.0,1.0,0.0,0.0], |t| [t.a,t.b,t.c,t.d,t.e,t.f]); let t = compose_affine(&matrix, &inner); metadata.transform = Some(semio_s_artifact_stdio_semio_drawing::schema::snapshot::DrawingTextAffine { a:t[0], b:t[1], c:t[2], d:t[3], e:t[4], f:t[5] }); DrawNode::Text { value: value.clone(), at: at.clone(), style: style.clone(), metadata: Some(metadata) } },
        DrawNode::Image { at, width, height, mime, bytes } => DrawNode::Image { at: apply(&SemioPoint2 { x: at.x, y: at.y + height }), width: *width, height: *height, mime: mime.clone(), bytes: bytes.clone() },
    }
}

/// 📄️ A WORLD drawing (y up, a CAD file's model space) fitted onto a page (y down): the page is the
/// painted bounds (at least 1×1 unit), every vertex moves by `(x − min_x, max_y − y)`. An empty drawing
/// becomes an empty 1×1 page.
pub fn page_drawing_from_world(world: &SemioDrawingSnapshot) -> SemioDrawingSnapshot {
    let [min_x, min_y, max_x, max_y] = world_drawing_bounds(world).unwrap_or([0.0; 4]);
    let matrix = [1.0, 0.0, 0.0, -1.0, -min_x, max_y];
    SemioDrawingSnapshot {
        schema: STDIO_SEMIODRAWING_DOCUMENT_SCHEMA.into(),
        canvas: DrawCanvas { width: (max_x - min_x).max(1.0), height: (max_y - min_y).max(1.0), background: None },
        styles: world.styles.clone(),
        layers: world.layers.iter().map(|layer| DrawLayer { id: layer.id.clone(), name: layer.name.clone(), visible: layer.visible, root: page_node(&layer.root, matrix) }).collect(),
    }
}

/// 🚪️ Dispatches `s.stdio.semio/v1/drawing` → `s.stdio.svg` through stdio's real SVG serializer
/// (`io_dispatch`), then prints the composed `SvgSnapshot` as bare XML (`write_svg_xml`, NOT
/// `ArtifactDsl::print_dsl` — w5b-close fix: `print_dsl` wraps the text in stdio's `.semio`
/// envelope preamble, which `raster_document_from_dwg_drawing`'s `semio_os::
/// rasterize_svg_to_png_base64` call below then fails to parse as XML at all ("unknown token at
/// 1:1"); every downstream consumer of this function's return value wants a bare `<svg>…</svg>`
/// document, matching 🗒️note's/🖍️draw's own `write_svg_xml` usage for the identical bridge).
pub fn dispatch_drawing_to_svg(snapshot: &SemioDrawingSnapshot) -> Result<String, String> {
    ensure_stdio_drawing_registered();
    let payload = IoPayload::Binary(<SemioDrawingSnapshot as pack::snapshot::ArtifactPack>::encode_pack(snapshot));
    let key = semio_io_key(&SEMIO_DRAWING_DIALECT, IoDirection::Export, &SVG_DIALECT);
    let composed = ::semio_framework_async::poll::resolve_ready(io_dispatch(&key, &[ErasedComposeSource { dialect: SEMIO_DRAWING_DIALECT, payload }])).map_err(|error| error.message)?;
    let IoPayload::Binary(svg_bytes) = composed.payload else { return Err("s.stdio.svg composer returned a non-binary payload".into()) };
    let svg_snapshot = <SvgSnapshot as pack::snapshot::ArtifactPack>::decode_pack(&svg_bytes).map_err(|error| format!("{error:?}"))?;
    semio_s_artifact_stdio_svg::standards::v1_1::subsets::base::io::text::snapshot::write_svg_xml(&svg_snapshot.doc)
}

//#region 🔖️Gif87aBridge
/// 🎞️ A pure VERSION remap between stdio's two `GifSnapshot` types. It moves no pixels and quantizes
/// nothing — the palette work stays in stdio's own `SemioImageFromGif`/`SemioImageToGif` leaves,
/// which are declared at `89a` only, while this subset's own gif dialect is `87a`. GIF87a has no
/// Graphic Control Extension, so the 89a-only frame state (`delay_cs`, `disposal`,
/// `transparent_index`, `user_input`, `plain_text`) and the 89a-only document state (`loop_count`,
/// `comments`, `app_extensions`) have no on-disk home in an 87a file and are dropped ON PURPOSE —
/// that is what "this document is GIF87a" means, not a shortcut taken here.
pub mod gif87a {
    use semio_s_artifact_stdio_gif::standards::v87a::subsets::any::schema::snapshot::{GifColorTable as Table87a, GifImage as Image87a, GifRgb as Rgb87a, GifSnapshot as Snapshot87a};
    use semio_s_artifact_stdio_gif::standards::v89a::subsets::any::schema::snapshot::{GifColorTable as Table89a, GifFrame as Frame89a, GifRgb as Rgb89a, GifSnapshot as Snapshot89a};

    fn table_to_87a(table: &Table89a) -> Table87a {
        Table87a { sorted: table.sorted, colors: table.colors.iter().map(|color| Rgb87a { r: color.r, g: color.g, b: color.b }).collect() }
    }

    fn table_to_89a(table: &Table87a) -> Table89a {
        Table89a { sorted: table.sorted, colors: table.colors.iter().map(|color| Rgb89a { r: color.r, g: color.g, b: color.b }).collect() }
    }

    pub fn from_89a(snapshot: &Snapshot89a) -> Snapshot87a {
        Snapshot87a {
            width: snapshot.width,
            height: snapshot.height,
            gct: snapshot.gct.as_ref().map(table_to_87a),
            background_color_index: snapshot.background_color_index,
            pixel_aspect_ratio: snapshot.pixel_aspect_ratio,
            images: snapshot
                .frames
                .iter()
                .filter(|frame| !frame.indices.is_empty())
                .map(|frame| Image87a { left: frame.left, top: frame.top, width: frame.width, height: frame.height, interlace: frame.interlace, lct: frame.lct.as_ref().map(table_to_87a), indices: frame.indices.clone() })
                .collect(),
            ..Snapshot87a::default()
        }
    }

    pub fn to_89a(snapshot: &Snapshot87a) -> Snapshot89a {
        Snapshot89a {
            width: snapshot.width,
            height: snapshot.height,
            gct: snapshot.gct.as_ref().map(table_to_89a),
            background_color_index: snapshot.background_color_index,
            pixel_aspect_ratio: snapshot.pixel_aspect_ratio,
            frames: snapshot
                .images
                .iter()
                .map(|image| Frame89a { left: image.left, top: image.top, width: image.width, height: image.height, interlace: image.interlace, lct: image.lct.as_ref().map(table_to_89a), indices: image.indices.clone(), ..Frame89a::default() })
                .collect(),
            ..Snapshot89a::default()
        }
    }
}
//#endregion 🔖️Gif87aBridge

//#region 🔖️MediaExport
/// 📤️ Embeds the canonical raster composite in SVG using the shared drawing serializer.
pub fn raster_document_json_to_svg(document: &RasterSnapshot) -> Result<(String, u32, u32), String> {
    let image=raster_composite_image(document)?;
    let drawing=SemioDrawingSnapshot {
        schema:STDIO_SEMIODRAWING_DOCUMENT_SCHEMA.into(),
        canvas:DrawCanvas {width:f64::from(image.width),height:f64::from(image.height),background:None},
        styles:Vec::new(),
        layers:vec![DrawLayer {id:document.id.clone(),name:document.title.clone().unwrap_or_default(),visible:true,root:DrawNode::Image {at:SemioPoint2 {x:0.0,y:0.0},width:f64::from(image.width),height:f64::from(image.height),mime:"image/png".into(),bytes:png_bytes_from_semio_image(&image)?}}],
    };
    Ok((dispatch_drawing_to_svg(&drawing)?,image.width,image.height))
}
//#endregion 🔖️MediaExport

//#region 🔖️MediaImport
/// 📥️ A WORLD drawing (what `s.stdio.semio/v1/drawing`'s own dwg import leaf reads out of a DWG
/// file) becomes a one-`Pixel`-layer raster document: fitted onto a page (`page_drawing_from_world`),
/// composed to SVG through stdio's `s.stdio.semio/v1/drawing` → `s.stdio.svg` bridge (`io_dispatch`),
/// rendered by `semio_os_host_media_raster`'s usvg/resvg renderer (no stdio bridge rasterizes vectors — a
/// reported `stdio_gaps` entry), and canonicalized through the `s.stdio.semio/v1/image` ↔ png codec,
/// which also yields the real decoded width/height.
pub fn raster_document_from_dwg_drawing(world: &SemioDrawingSnapshot) -> Result<RasterSnapshot, String> {
    let page = page_drawing_from_world(world);
    let svg = dispatch_drawing_to_svg(&page)?;
    let rendered = semio_os_host_media_raster::rasterize_svg_to_png_base64(&svg, page.canvas.width.round().max(1.0) as u32, page.canvas.height.round().max(1.0) as u32)?;
    let raw_bytes = semio_framework_io_base64::base64_standard_decode(rendered.as_bytes()).map_err(|error| error.to_string())?;
    let image = semio_image_from_png_bytes(&raw_bytes)?;
    let (data, width, height) = (png_bytes_from_semio_image(&image)?, image.width, image.height);
    let asset_key = semio_s_artifact_raster_raster_model::create_raster_id("dwg-asset");
    let mut layer = semio_s_artifact_raster_raster_model::create_pixel_layer("DWG Import", width, height);
    if let RasterLayerNode::Pixel { image_key, .. } = &mut layer {
        *image_key = Some(asset_key.clone());
    }
    let asset = RasterImageAsset { mime: "image/png".into(), data };
    let handle = crate::mint_raster_asset_child(&asset_key, &asset);
    let mut assets = semio_s_artifact_raster_raster_model::RasterOwnedMap::new();
    assets.insert(asset_key, handle).map_err(|rejected| rejected.reason.to_string())?;
    let document = RasterSnapshot { schema: RASTER_DOCUMENT_SCHEMA.into(), id: semio_s_artifact_raster_raster_model::create_raster_id("dwg-import"), title: Some("DWG Import".into()), layers: vec![layer], assets };
    Ok(document)
}
//#endregion 🔖️MediaImport
