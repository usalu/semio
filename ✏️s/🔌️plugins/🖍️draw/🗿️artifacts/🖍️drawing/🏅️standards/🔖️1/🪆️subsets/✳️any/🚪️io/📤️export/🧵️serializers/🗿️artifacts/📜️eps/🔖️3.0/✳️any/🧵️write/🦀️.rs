//! 📜️ Prepared scenes become one EPSF-3.0 program (PostScript Language Level 3). PostScript has no transparency: every scope with real transparency is composited, with all paint below it, into one opaque image and counted.
//!
//! <https://www.adobe.com/jp/print/postscript/pdfs/PLRM.pdf>
use semio_s_artifact_draw_drawing_scene::picture::{PageFilter, PageImage, ScenePicture};
use semio_s_artifact_draw_drawing_scene::preparation::{advance_original_scene, SceneUnit, DocumentScenePlan, DocumentSceneNode, DocumentSceneContent, DocumentSceneError};
use semio_s_artifact_draw_drawing_scene::raster::{RasterSceneAsset, RasterSceneContent, RasterSceneInput, RasterSceneJob, RasterSceneNode, RasterSceneRetirement};
use semio_s_artifact_draw_drawing_geometry::{ArcGeometry, arc_geometry};
use semio_s_artifact_draw_drawing_model::{DrawingSceneEffect, FillStyle, GradientStop, StrokeStyle, PathSegment};
use semio_s_artifact_draw_drawing_io::byte_writer::{Fragment, PAGE};
use crate::writer_work::Storage;
use crate::scope_geometry::{add_effect_insets, apart, conic_wedge, effect_raster_extent, extend_point, hard_outline, paint, place, ConicPathReach, PaintPathCursor, scaled, spread, CONIC_WEDGES, UNPAINTED};
use semio_framework_job::{OriginalWorkFailure, StepContext};
use semio_framework_value::{RetirementDemand, ValueError, retirement::RetireOwned, work::RetainedWorkLedger};
use semio_framework_value_persistent::list::PagedList;
use std::fmt::Write;

type WriteResult<T> = Result<T, &'static str>;
type Pages = PagedList<Vec<u8>, {usize::MAX}>;

#[derive(Clone, Copy)]
pub struct EpsWriteLimits { pub view_box: [f64; 4], pub max_output_bytes: usize, pub max_work: u64 }
/// 📊️ `rasterised` counts the scopes that had to become opaque images.
#[derive(Clone, Copy, Debug)]
pub struct EpsWriteProgress { pub phase: &'static str, pub nodes: usize, pub bytes: usize, pub work: u64, pub rasterised: usize, pub done: bool }

/// 📷️ Pixels per document unit of a rasterised scope.
pub const EPS_RASTER_RESOLUTION: f64 = 2.0;
/// 🧮️ Largest raster of one scope; larger regions are sampled coarser.
const MAX_RASTER_PIXELS: f64 = 4_194_304.0;
const MAX_DEPTH: usize = 32;
const MAX_NODES: usize = 1024;
const MAX_ASSETS: usize = 1024;
const MAX_OUTLINES: usize = 64;
const MAX_STOPS: usize = 64;
const MAX_TITLE_BYTES: usize = 4096;
const MAX_NUMBER: f64 = 1e9;
const MESH_BYTES: usize = CONIC_WEDGES * 220;
const SCAN_PIXELS: usize = 4096;
const DATA_PIXELS: usize = 2048;
const FILE_PLANE: char = 'J';
const PACKED_BYTES: usize = DATA_PIXELS + DATA_PIXELS / 128 + 8;
const PLANES: [char; 3] = ['R', 'G', 'B'];
const LINE: usize = 75;
const KEY: [u8; 3] = [255, 0, 255];
const MASKED: u8 = 1;
const PARTIAL: u8 = 2;
const SCALAR: &str = "drawing.export.eps-number-limit-exceeded";
const OUTPUT_LIMIT: &str = "drawing.export.eps-output-byte-limit-exceeded";
const WORK_LIMIT: &str = "drawing.export.eps-work-limit-exceeded";
const TITLE_LIMIT: &str = "drawing.export.eps-title-limit-exceeded";
const DEPTH_LIMIT: &str = "drawing.export.eps-scope-depth-exceeded";
const STOP_LIMIT: &str = "drawing.export.eps-gradient-stop-limit-exceeded";
const MESH_LIMIT: &str = "drawing.export.eps-conic-mesh-limit-exceeded";
const IMAGE_LIMIT: &str = "drawing.export.eps-embedded-image-limit-exceeded";
const RASTER_LIMIT: &str = "drawing.export.eps-rasterised-scope-limit-exceeded";
const RASTER_REFUSED: &str = "drawing.export.eps-rasterised-scope-refused";
const MISSING_IMAGE: &str = "drawing.export.missing-authoritative-eps-image";
const UNRESOLVED: &str = "drawing.export.eps-unresolved-geometry";

/// 🔢️ Nine decimals, so both implementations print the same token and no line can grow past the DSC bound.
#[derive(Clone, Copy)]
struct Num(f64);
impl std::fmt::Display for Num {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = self.0;
        if !(value.abs() <= MAX_NUMBER) { return Err(std::fmt::Error); }
        let magnitude = (value.abs() * 1e9 + 0.5).floor() / 1e9;
        let rounded = if magnitude == 0.0 { 0.0 } else if value < 0.0 { -magnitude } else { magnitude };
        write!(out, "{rounded}")
    }
}

#[derive(Clone, Copy)]
enum Ink { Blank, Solid([f64; 4]), Gradient, Conic, Tile(usize) }

#[derive(Clone, Copy, Default)]
struct Scope { node: usize, clip: bool }
#[derive(Clone, Copy, Default)]
struct Scan { at: usize, segment: usize, masked: bool, hard: bool, bounds: [f64; 4] }
/// ✂️ The hard outlines of one clipping mask: disjoint under one winding rule, so their paths add up to the mask.
#[derive(Clone, Copy)]
struct Clip { count: usize, at: usize, even_odd: bool, nodes: [usize; MAX_OUTLINES], boxes: [[f64; 4]; MAX_OUTLINES] }
/// ✨️ One transparent scope on its way to pixels: its node range, painted extent, raster region and placement.
#[derive(Clone, Copy)]
struct Flat { depth: usize, first: usize, end: usize, at: usize, segment: usize, member: [f64; 4], bounds: [f64; 4], effects: usize, halo: f64, region: [f64; 4], origin: [f64; 2], width: u32, height: u32, scale: f64 }
/// 🧩️ One transparent scope found by the planning walk: its node range, the innermost hard clip around it and the image its group will paint.
#[derive(Clone, Copy, semio_framework_value::RetireOwned)]
#[doc(hidden)]
pub struct Flattened { end: usize, clip: usize, union: [f64; 4], area: f64, scale: f64, effects: usize, halo: f64, earliest: usize, absorbed: bool, empty: bool }
/// 📷️ One image being written as three run-length colour planes: an authored asset or the raster of a transparent scope.
#[derive(Clone, Copy)]
struct Samples { asset: Option<usize>, masked: bool, plane: usize, at: usize, column: usize, carry: [u8; 3], carried: usize, back: Phase }

#[derive(Clone, Copy, PartialEq)]
enum Phase { Assets, Header, Title, Page, Node, Parent, Scan, ClipOpen, ClipPath, ClipEnd, Extent, Merge, Collect, Raster, Data, RasterPlace, RasterClose, Leaf, ImageDefine, ImageDraw, Pass, Style, Dash, PassPath, Path, Paint, Shading, Function, Bounds, Encode, Reach, Wedges, PassEnd, LeafEnd, Footer, Complete }

#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
#[doc(hidden)]
pub struct Owners { plan: DocumentScenePlan, title: String, output: Pages, spare: Vec<u8>, raster_nodes: Vec<RasterSceneNode>, raster_assets: Vec<RasterSceneAsset>, raster: Option<RasterSceneJob>, raster_close: Option<RasterSceneRetirement>, flattened: Vec<Flattened> }

/// 🖨️ Resumable EPS writer: one bounded unit per step, with progress, cancellation and typed refusals.
pub struct EpsWriteJob { owners: Owners, failure: Option<&'static str>, limits: EpsWriteLimits, pending: Fragment, phase: Phase, length: usize, work: u64, cancelled: bool, rasterised: usize, node: usize, part: usize, asset: usize, pixel: usize, title_at: usize, classes: [u8; MAX_ASSETS], defined: [bool; MAX_ASSETS], scopes: [Scope; MAX_DEPTH], depth: usize, scan: Scan, clip: Clip, flat: Option<Flat>, samples: Option<Samples>, pass: usize, ink: Ink, stops: [usize; MAX_STOPS], stop_count: usize, spans: [(f64, f64, usize, usize); MAX_STOPS + 1], span_count: usize, reach: f64, conic_path_reach: ConicPathReach, paint_path_cursor: PaintPathCursor, pen: [f64; 2], start: [f64; 2], open: bool, arc: Option<ArcGeometry>, arc_piece: usize, arc_pieces: usize, arc_to: [f64; 2], path_node: usize, path_map: Option<[f64; 6]>, path_back: Phase, planning: bool, plan_at: usize, merging: bool }

impl RetireOwned for EpsWriteJob {
    type RetirementCursor = <Owners as RetireOwned>::RetirementCursor;
    fn retirement_seed(self) -> Self::RetirementCursor { self.owners.retirement_seed() }
    fn retirement_ready(&self) -> bool { self.owners.retirement_ready() }
    fn retirement_birth_bytes(&self) -> Option<usize> { self.owners.retirement_birth_bytes() }
    fn controlled_retirement_supported() -> bool { true }
}
semio_framework_2d::physical_work_retirement!(EpsWriteRetirement, EpsWriteJob);

fn segments(node: &DocumentSceneNode) -> Option<&Vec<PathSegment>> {
    match &node.content { DocumentSceneContent::Path { segments, .. } | DocumentSceneContent::Glyphs { segments, .. } => Some(segments), _ => None }
}
fn stroked(node: &DocumentSceneNode) -> Option<&StrokeStyle> { paint(node).1.filter(|stroke| stroke.width > 0.0) }
/// 🖌️ The authored paint of one pass; a stroke without a paint keeps its plain colour.
fn source(node: &DocumentSceneNode, pass: usize) -> Option<&FillStyle> { if pass == 0 { paint(node).0 } else { stroked(node).and_then(|stroke| stroke.paint.as_ref()) } }
fn stops(fill: &FillStyle) -> Option<&PagedList<GradientStop, {usize::MAX}>> {
    match fill { FillStyle::LinearGradient { stops, .. } | FillStyle::RadialGradient { stops, .. } | FillStyle::ConicGradient { stops, .. } => Some(stops), _ => None }
}
fn asset_of(plan: &DocumentScenePlan, matches: impl Fn(&str) -> bool) -> WriteResult<usize> { plan.assets.iter().position(|asset| matches(&asset.id)).ok_or(MISSING_IMAGE) }
fn solid(color: [f64; 4]) -> Ink { if color[3] > 0.0 { Ink::Solid(color) } else { Ink::Blank } }
/// 🔢️ Stop indices in stable offset order.
fn ordered(stops: &PagedList<GradientStop, {usize::MAX}>) -> WriteResult<([usize; MAX_STOPS], usize)> {
    if stops.len() > MAX_STOPS { return Err(STOP_LIMIT); }
    let mut order = [0; MAX_STOPS];
    for index in 0..stops.len() {
        let mut at = index;
        while at > 0 && stops[order[at - 1]].offset > stops[index].offset { order[at] = order[at - 1]; at -= 1; }
        order[at] = index;
    }
    Ok((order, stops.len()))
}
fn resolve(plan: &DocumentScenePlan, node: &DocumentSceneNode, pass: usize) -> WriteResult<Ink> {
    if pass == 1 && stroked(node).is_none() { return Ok(Ink::Blank); }
    let Some(fill) = source(node, pass) else { return Ok(match stroked(node) { Some(stroke) if pass == 1 => solid(stroke.color), _ => Ink::Blank }); };
    Ok(match fill {
        FillStyle::Solid { color } => solid(*color),
        FillStyle::Pattern { asset, width, height, .. } => { let index = asset_of(plan, |id| asset.eq_str(id))?; if *width > 0.0 && *height > 0.0 { Ink::Tile(index) } else { Ink::Blank } }
        FillStyle::LinearGradient { stops, .. } | FillStyle::RadialGradient { stops, .. } | FillStyle::ConicGradient { stops, .. } => {
            let (order, count) = ordered(stops)?;
            let degenerate = match fill { FillStyle::LinearGradient { x1, y1, x2, y2, .. } => x1 == x2 && y1 == y2, FillStyle::RadialGradient { r, .. } => *r <= 0.0, _ => false };
            if count == 0 { Ink::Blank } else if count == 1 || degenerate { solid(stops[order[if degenerate { count - 1 } else { 0 }]].color) } else if matches!(fill, FillStyle::ConicGradient { .. }) { Ink::Conic } else { Ink::Gradient }
        }
    })
}
/// 🌫️ Whether a leaf needs transparency of its own: opacity, blending or partly transparent paint or samples.
fn translucent(plan: &DocumentScenePlan, classes: &[u8; MAX_ASSETS], node: &DocumentSceneNode) -> WriteResult<bool> {
    if node.opacity < 1.0 || node.blend_mode != "normal" { return Ok(true); }
    if let DocumentSceneContent::Image { asset, .. } = &node.content { return Ok(classes[asset_of(plan, |id| id == asset)?] & PARTIAL != 0); }
    for pass in 0..2 {
        let partial = match resolve(plan, node, pass)? {
            Ink::Blank => false,
            Ink::Solid(color) => color[3] < 1.0,
            Ink::Tile(asset) => classes[asset] & PARTIAL != 0 || matches!(source(node,pass),Some(FillStyle::Pattern{opacity:Some(opacity),..}) if *opacity<1.0),
            Ink::Gradient | Ink::Conic => source(node, pass).and_then(stops).is_some_and(|stops| stops.iter().any(|stop| stop.color[3] != 1.0)),
        };
        if partial { return Ok(true); }
    }
    Ok(false)
}
fn active(effect: Option<DrawingSceneEffect>) -> bool { effect.is_some_and(|effect| effect.blur > 0.0 || effect.shadow.is_some()) }
/// 📐️ Grows a node's painted extent by one unit of its geometry; `false` once the node is covered.
fn cover(node: &DocumentSceneNode, at: usize, bounds: &mut [f64; 4], cursor: &mut PaintPathCursor) -> bool {
    let m = node.transform;
    if let DocumentSceneContent::Image { width, height, .. } = &node.content { for to in [[0.0, 0.0], [*width, 0.0], [0.0, *height], [*width, *height]] { extend_point(bounds, m, to, 0.0); } return false; }
    let Some(segment) = segments(node).and_then(|segments| segments.get(at)) else { return false; };
    let pad = paint(node).1.map_or(0.0, |stroke| stroke.width * stroke.miter_limit_or_default().max(2.0) * (m[0] * m[0] + m[1] * m[1] + m[2] * m[2] + m[3] * m[3]).sqrt());
    cursor.extend(bounds, m, segment, pad);
    true
}
fn inflated(node: &DocumentSceneNode, bounds: [f64; 4]) -> [f64; 4] {
    let mut reach = [0.0; 4];
    for effect in node.groups.iter().filter_map(|group| group.effect) { add_effect_insets(&mut reach, effect); }
    [bounds[0] - reach[0], bounds[1] - reach[1], bounds[2] + reach[2], bounds[3] + reach[3]]
}
fn area_of(rect: [f64; 4]) -> f64 { (rect[2] - rect[0]) * (rect[3] - rect[1]) }
fn shown(node: &DocumentSceneNode) -> bool {
    let [a, b, c, d, _, _] = node.transform;
    node.visible && node.opacity > 0.0 && a * d - b * c != 0.0 && !matches!(node.content, DocumentSceneContent::Group { .. }) && node.groups.iter().all(|group| group.opacity > 0.0)
}
/// 🔤️ One ASCII85 character, broken into short lines that never start a DSC comment.
fn glyph(out: &mut Fragment, column: &mut usize, byte: u8) -> std::fmt::Result {
    if *column >= LINE { out.write_bytes(b"\n")?; *column = 0; }
    if *column == 0 && byte == b'%' { out.write_bytes(b" ")?; *column = 1; }
    out.write_bytes(&[byte])?;
    *column += 1;
    Ok(())
}
/// 📦️ ASCII85 of whole four-byte groups, or of the final short group of a stream.
fn ascii85(out: &mut Fragment, column: &mut usize, bytes: &[u8]) -> std::fmt::Result {
    for group in bytes.chunks(4) {
        let mut word = [0; 4];
        word[..group.len()].copy_from_slice(group);
        let mut value = u32::from_be_bytes(word);
        if group.len() == 4 && value == 0 { glyph(out, column, b'z')?; continue; }
        let mut digits = [0; 5];
        for digit in digits.iter_mut().rev() { *digit = b'!' + (value % 85) as u8; value /= 85; }
        for &digit in &digits[..group.len() + 1] { glyph(out, column, digit)?; }
    }
    Ok(())
}
/// 🏃️ `/RunLengthDecode` packets of one chunk appended at `length`: runs of three and more repeat, the rest is literal.
fn run_length(data: &[u8], out: &mut [u8; PACKED_BYTES], mut length: usize) -> usize {
    let triple = |at: usize| at + 2 < data.len() && data[at] == data[at + 1] && data[at] == data[at + 2];
    let mut at = 0;
    while at < data.len() {
        let mut end = at + 1;
        if triple(at) {
            while end < data.len() && end - at < 128 && data[end] == data[at] { end += 1; }
            out[length] = (257 - (end - at)) as u8;
            out[length + 1] = data[at];
            length += 2;
        } else {
            while end < data.len() && end - at < 128 && !triple(end) { end += 1; }
            out[length] = (end - at - 1) as u8;
            out[length + 1..length + 1 + end - at].copy_from_slice(&data[at..end]);
            length += 1 + end - at;
        }
        at = end;
    }
    length
}
fn stream_name(out: &mut Fragment, asset: Option<usize>, plane: char) -> std::fmt::Result {
    match asset { Some(asset) => write!(out, "SemioImage{asset}{plane}"), None => write!(out, "SemioRaster{plane}") }
}
/// 🖼️ Paints one image from its three reusable plane streams, rewound each time.
fn paint_image(out: &mut Fragment, asset: Option<usize>, width: u32, height: u32, masked: bool, file: Option<(&ScenePicture, &PageImage)>) -> std::fmt::Result {
    if let (Some(asset), Some((picture, page))) = (asset, file) { return paint_file(out, asset, picture, page); }
    write!(out, "<< /ImageType {} /Width {width} /Height {height} /BitsPerComponent 8\n/Decode [0 1 0 1 0 1] /ImageMatrix [{width} 0 0 {height} 0 0]", if masked { 4 } else { 1 })?;
    if masked { out.write_str(" /MaskColor [255 0 255]")?; }
    out.write_str(" /MultipleDataSources true\n/DataSource [\n")?;
    for plane in PLANES {
        stream_name(out, asset, plane)?;
        out.write_str(" dup 0 setfileposition /RunLengthDecode filter\n")?;
    }
    out.write_str("] >> image\n")
}
/// 📑️ Paints an imported stream as it is inside the caller's saved state: stood upright, then read by its own filter.
fn paint_file(out: &mut Fragment, asset: usize, picture: &ScenePicture, page: &PageImage) -> std::fmt::Result {
    if let Some([a, b, c, d, e, f]) = picture.upright() { write!(out, "[{a} {b} {c} {d} {e} {f}] concat\n")?; }
    let decode = if !page.palette.is_empty() {
        write!(out, "[/Indexed /DeviceRGB {} <", page.palette.len() / 3 - 1)?;
        for byte in &page.palette { write!(out, "{byte:02x}")?; }
        out.write_str(">] setcolorspace\n")?;
        "0 255"
    } else if page.colors == 1 {
        out.write_str("/DeviceGray setcolorspace\n")?;
        "0 1"
    } else {
        out.write_str("/DeviceRGB setcolorspace\n")?;
        "0 1 0 1 0 1"
    };
    let (width, height) = (page.width, page.height);
    write!(out, "<< /ImageType 1 /Width {width} /Height {height} /BitsPerComponent 8\n/Decode [{decode}] /ImageMatrix [{width} 0 0 {height} 0 0]\n/DataSource ")?;
    stream_name(out, Some(asset), FILE_PLANE)?;
    out.write_str(" dup 0 setfileposition")?;
    match page.filter {
        PageFilter::Dct => out.write_str(" /DCTDecode filter >> image\n"),
        PageFilter::PngRows => write!(out, " << /Predictor 15 /Colors {} /Columns {width} /BitsPerComponent 8 >> /FlateDecode filter >> image\n", page.colors),
    }
}
/// 🏷️ One DSC title line with escaped bytes; returns where the next line starts.
fn title_line(out: &mut Fragment, title: &str, from: usize) -> Result<usize, std::fmt::Error> {
    out.write_str(if from == 0 { "%%Title: (" } else { "%%+ (" })?;
    let bytes = title.as_bytes();
    let (mut at, mut written) = (from, 0);
    while at < bytes.len() && written < 200 {
        let byte = bytes[at];
        match byte {
            b'(' | b')' | b'\\' => { out.write_bytes(&[b'\\', byte])?; written += 2; }
            32..=126 => { out.write_bytes(&[byte])?; written += 1; }
            _ => { write!(out, "\\{byte:03o}")?; written += 4; }
        }
        at += 1;
    }
    out.write_str(")\n")?;
    Ok(at)
}

impl EpsWriteJob {
    pub fn new(plan: DocumentScenePlan, limits: EpsWriteLimits, title: String) -> Self {
        let failure = if title.len() > MAX_TITLE_BYTES { Some(TITLE_LIMIT) } else { (!limits.view_box.iter().all(|n| n.is_finite() && n.abs() <= MAX_NUMBER) || !(limits.view_box[2] > 0.0 && limits.view_box[3] > 0.0) || !(64..=67108864).contains(&limits.max_output_bytes) || !(1..=1000000000).contains(&limits.max_work) || plan.nodes.len() > MAX_NODES || plan.assets.len() > MAX_ASSETS).then_some("Invalid EPS writer limits") };
        Self { owners: Owners { plan, title, output: PagedList::new(), spare: Vec::new(), raster_nodes: Vec::new(), raster_assets: Vec::new(), raster: None, raster_close: None, flattened: Vec::new() }, failure, limits, pending: Fragment::default(), phase: Phase::Assets, length: 0, work: 0, cancelled: false, rasterised: 0, node: 0, part: 0, asset: 0, pixel: 0, title_at: 0, classes: [0; MAX_ASSETS], defined: [false; MAX_ASSETS], scopes: [Scope::default(); MAX_DEPTH], depth: 0, scan: Scan::default(), clip: Clip { count: 0, at: 0, even_odd: false, nodes: [0; MAX_OUTLINES], boxes: [[0.0; 4]; MAX_OUTLINES] }, flat: None, samples: None, pass: 0, ink: Ink::Blank, stops: [0; MAX_STOPS], stop_count: 0, spans: [(0.0, 0.0, 0, 0); MAX_STOPS + 1], span_count: 0, reach: 0.0, conic_path_reach: ConicPathReach::default(), paint_path_cursor: PaintPathCursor::default(), pen: [0.0; 2], start: [0.0; 2], open: false, arc: None, arc_piece: 0, arc_pieces: 0, arc_to: [0.0; 2], path_node: 0, path_map: None, path_back: Phase::Paint, planning: false, plan_at: 0, merging: true }
    }
    /// 🧪️ Keeps one image per transparent scope, the reference merged output is compared with.
    #[cfg(test)]
    pub(crate) fn keep_rasters_apart(&mut self) { self.merging = false; }
    fn stage(&self) -> &'static str {
        match self.phase {
            Phase::Assets => "assets", Phase::Header | Phase::Title | Phase::Page => "header", Phase::Node | Phase::Parent | Phase::Scan => "node", Phase::ClipOpen | Phase::ClipPath | Phase::ClipEnd => "clip",
            Phase::Extent | Phase::Merge | Phase::Collect | Phase::Raster | Phase::RasterPlace | Phase::RasterClose => "raster", Phase::Data | Phase::ImageDefine | Phase::ImageDraw => "image", Phase::Footer => "footer", Phase::Complete => "complete", _ => "paint",
        }
    }
    fn done(&self) -> bool { self.phase == Phase::Complete && self.pending.at == self.pending.len }
    fn progress(&self) -> EpsWriteProgress { EpsWriteProgress { phase: self.stage(), nodes: self.node, bytes: self.length, work: self.work, rasterised: self.rasterised, done: self.done() } }
    /// 📋️ Quotes the next retained operation for scheduling.
    pub(crate) fn next_demand(&self) -> Result<RetirementDemand, ValueError> {
        if self.pending.at < self.pending.len {
            if let Some(page) = self.owners.output.last().filter(|page| page.len() < PAGE) {
                return Ok(RetirementDemand { copy_bytes: (self.pending.len - self.pending.at).min(PAGE - page.len()), depth: 1, ..Default::default() });
            }
            let mut demand = RetainedWorkLedger::slot_demand(&self.owners.output).map_err(ValueError::invariant)?;
            if demand.capacity_bytes == 0 && self.owners.spare.capacity() == 0 { demand.capacity_bytes = PAGE; }
            return Ok(demand);
        }
        if self.phase == Phase::Raster { if let Some(raster) = self.owners.raster.as_ref() { return Ok(raster.next_work_demand()); } }
        if self.phase == Phase::RasterClose { if let Some(close) = self.owners.raster_close.as_ref() { return close.next_demand(PAGE); } }
        if self.phase == Phase::Extent && self.owners.flattened.capacity() < self.owners.plan.nodes.len() { return Ok(RetirementDemand { capacity_bytes: self.owners.plan.nodes.len() * std::mem::size_of::<Flattened>(), depth: 1, ..Default::default() }); }
        if let (Phase::Collect, Some(flat)) = (self.phase, self.flat) {
            let assets = self.owners.plan.assets.len();
            let capacity_bytes = if self.owners.raster_nodes.capacity() < flat.end { flat.end * std::mem::size_of::<RasterSceneNode>() } else if self.owners.raster_assets.capacity() < assets { assets * std::mem::size_of::<RasterSceneAsset>() } else { 0 };
            return Ok(RetirementDemand { capacity_bytes, depth: 1, ..Default::default() });
        }
        Ok(RetirementDemand { depth: 1, ..Default::default() })
    }
    fn step(&mut self, storage: &mut Storage<'_, '_>) -> WriteResult<bool> {
        if self.pending.at < self.pending.len {
            if self.owners.output.last().is_none_or(|page| page.len() == PAGE) {
                if !storage.slot(&mut self.owners.output, "EPS paged list allocation refused")? { return Ok(true); }
                if !storage.page(&mut self.owners.spare, PAGE, "EPS page allocation refused")? { return Ok(false); }
                if let Err(page) = storage.push(&mut self.owners.output, std::mem::take(&mut self.owners.spare)) { self.owners.spare = page; return Err("EPS page reservation lost"); }
                return Ok(true);
            }
            let page = self.owners.output.last_mut().unwrap();
            let count = (self.pending.len - self.pending.at).min(PAGE - page.len());
            if self.length + count > self.limits.max_output_bytes { return Err(OUTPUT_LIMIT); }
            if !storage.copy(count) { return Ok(false); }
            page.extend_from_slice(&self.pending.bytes[self.pending.at..self.pending.at + count]);
            self.pending.at += count;
            self.length += count;
            return Ok(true);
        }
        self.pending.reset();
        match self.phase {
            Phase::Assets => self.asset_step()?,
            Phase::Header | Phase::Title | Phase::Page | Phase::Footer => self.document_step()?,
            Phase::Node | Phase::Parent | Phase::Scan | Phase::ClipOpen | Phase::ClipPath | Phase::ClipEnd => self.scope_step()?,
            Phase::Extent | Phase::Merge | Phase::Collect | Phase::Raster | Phase::RasterPlace | Phase::RasterClose => return self.raster_step(storage),
            Phase::Data => self.data_step()?,
            _ => self.paint_step()?,
        }
        Ok(true)
    }
    fn asset_step(&mut self) -> WriteResult<()> {
        let Some(asset) = self.owners.plan.assets.get(self.asset) else { self.phase = Phase::Header; return Ok(()); };
        let total = asset.image.samples.len();
        for at in self.pixel..total.min(self.pixel + SCAN_PIXELS) {
            let alpha = asset.image.samples.get(at).ok_or(MISSING_IMAGE)?[3];
            self.classes[self.asset] |= match alpha { 0 => MASKED, 255 => 0, _ => PARTIAL };
        }
        self.pixel += SCAN_PIXELS;
        if self.pixel >= total { self.pixel = 0; self.asset += 1; }
        Ok(())
    }
    fn document_step(&mut self) -> WriteResult<()> {
        let [x, y, width, height] = self.limits.view_box;
        let out = &mut self.pending;
        match self.phase {
            Phase::Header => { out.write_str("%!PS-Adobe-3.0 EPSF-3.0\n%%Creator: semio draw\n").map_err(|_| SCALAR)?; self.phase = Phase::Title; }
            Phase::Title => {
                if self.title_at < self.owners.title.len() { self.title_at = title_line(out, &self.owners.title, self.title_at).map_err(|_| SCALAR)?; } else {
                    write!(out, "%%BoundingBox: 0 0 {} {}\n%%HiResBoundingBox: 0 0 {} {}\n%%LanguageLevel: 3\n%%DocumentData: Clean7Bit\n%%Pages: 1\n%%EndComments\n%%BeginProlog\n%%EndProlog\n", Num(width.ceil()), Num(height.ceil()), Num(width), Num(height)).map_err(|_| SCALAR)?;
                    self.phase = Phase::Page;
                }
            }
            Phase::Page => { write!(out, "%%Page: 1 1\nsave\n32 dict begin\n0 0 {} {} rectclip\n[1 0 0 -1 {} {}] concat\n", Num(width), Num(height), Num(-x), Num(y + height)).map_err(|_| SCALAR)?; self.planning = true; self.phase = Phase::Node; }
            _ => { write!(out, "end\nrestore\n%%Trailer\n%%SemioRasterisedScopes: {}\n%%EOF\n", self.rasterised).map_err(|_| SCALAR)?; self.phase = Phase::Complete; }
        }
        Ok(())
    }
    fn close_scope(&mut self) -> WriteResult<()> {
        self.depth -= 1;
        if !self.planning && self.scopes[self.depth].clip { self.pending.write_str("grestore\n").map_err(|_| SCALAR)?; }
        Ok(())
    }
    /// ✨️ While planning, measures a transparent scope; while writing, paints its group's image or leaves it to a later one.
    fn flatten(&mut self, depth: usize) -> WriteResult<()> {
        let mut flat = Flat { depth, first: self.node, end: self.node, at: self.node, segment: 0, member: UNPAINTED, bounds: UNPAINTED, effects: 0, halo: 0.0, region: UNPAINTED, origin: [0.0; 2], width: 0, height: 0, scale: EPS_RASTER_RESOLUTION };
        if self.planning { self.flat = Some(flat); self.phase = Phase::Extent; return Ok(()); }
        let record = *self.owners.flattened.get(self.plan_at).ok_or(RASTER_REFUSED)?;
        self.plan_at += 1;
        if record.empty || record.absorbed { self.node = record.end; self.phase = Phase::Node; return Ok(()); }
        let (origin, k, width, height) = effect_raster_extent(record.union, self.limits.view_box, EPS_RASTER_RESOLUTION, MAX_RASTER_PIXELS, record.effects, record.halo).ok_or(RASTER_REFUSED)?;
        flat.end = record.end;
        flat.at = 0;
        flat.scale = k;
        flat.origin = origin;
        flat.width = width;
        flat.height = height;
        flat.region = [flat.origin[0] / k, flat.origin[1] / k, (flat.origin[0] + f64::from(flat.width)) / k, (flat.origin[1] + f64::from(flat.height)) / k];
        if self.length + flat.width as usize * flat.height as usize * 15 / 256 > self.limits.max_output_bytes { return Err(RASTER_LIMIT); }
        self.flat = Some(flat);
        self.part = 0;
        self.phase = Phase::Collect;
        Ok(())
    }
    /// 🧲️ Moves one earlier overlapping image into the newest scope's, when the joint rectangle costs no more than both, keeps their resolution and no hard clip would cut the earlier one.
    fn merge_step(&mut self) -> WriteResult<()> {
        let (last, earlier) = self.owners.flattened.split_last_mut().ok_or(RASTER_REFUSED)?;
        if self.merging && !last.empty {
            for other in earlier.iter_mut() {
                if other.empty || other.absorbed || apart(other.union, last.union) || other.earliest < last.clip { continue; }
                let union = [other.union[0].min(last.union[0]), other.union[1].min(last.union[1]), other.union[2].max(last.union[2]), other.union[3].max(last.union[3])];
                let scale = other.scale.max(last.scale);
                let effects = other.effects.max(last.effects);
                let halo = other.halo.max(last.halo);
                let Some((_, union_scale, _, _)) = effect_raster_extent(union, self.limits.view_box, EPS_RASTER_RESOLUTION, MAX_RASTER_PIXELS, effects, halo) else { continue; };
                if area_of(union) > other.area + last.area || union_scale < scale { continue; }
                last.effects = effects;
                last.halo = halo;
                last.union = union;
                last.area += other.area;
                last.scale = scale;
                last.earliest = last.earliest.min(other.earliest);
                other.absorbed = true;
                return Ok(());
            }
        }
        self.node = last.end;
        self.phase = Phase::Node;
        Ok(())
    }
    /// 🗃️ Matches a node's ancestry against the open scopes and decides for each new group: vector, hard clip or raster.
    fn scope_step(&mut self) -> WriteResult<()> {
        match self.phase {
            Phase::Node => {
                let Some(node) = self.owners.plan.nodes.get(self.node) else { if self.depth > 0 { return self.close_scope(); }
                    if self.planning { self.planning = false; self.node = 0; self.rasterised = self.owners.flattened.iter().filter(|record| !record.empty).count(); } else { self.phase = Phase::Footer; }
                    return Ok(()); };
                if matches!(node.content, DocumentSceneContent::Boolean { .. } | DocumentSceneContent::Trace { .. } | DocumentSceneContent::Text { .. }) { return Err(UNRESOLVED); }
                if node.groups.len() > MAX_DEPTH { return Err(DEPTH_LIMIT); }
                if shown(node) { self.phase = Phase::Parent; } else { self.node += 1; }
            }
            Phase::Parent => {
                let node = &self.owners.plan.nodes[self.node];
                let mut common = 0;
                while common < self.depth && common < node.groups.len() && self.owners.plan.nodes[self.scopes[common].node].groups[common].id == node.groups[common].id { common += 1; }
                if self.depth > common { return self.close_scope(); }
                if self.depth == node.groups.len() {
                    if translucent(&self.owners.plan, &self.classes, node)? { self.flatten(self.depth)?; } else if self.planning { self.node += 1; self.phase = Phase::Node; } else { self.phase = Phase::Leaf; }
                    return Ok(());
                }
                let group = &node.groups[self.depth];
                let mask = group.blend_mode.starts_with("mask");
                if mask && self.depth > 0 && self.scopes[self.depth - 1].clip { self.node += 1; self.phase = Phase::Node; }
                else if group.opacity < 1.0 || !mask && group.blend_mode != "normal" || active(group.effect) { self.flatten(self.depth)?; }
                else { self.scan = Scan { at: self.node, segment: 0, masked: false, hard: true, bounds: UNPAINTED }; self.clip.count = 0; self.phase = Phase::Scan; }
            }
            Phase::Scan => self.scan_step()?,
            Phase::ClipOpen => { self.pending.write_str(if self.clip.count == 0 { "gsave\nnewpath\n" } else { "gsave\n" }).map_err(|_| SCALAR)?; self.clip.at = 0; self.phase = Phase::ClipPath; }
            Phase::ClipPath => {
                if self.clip.at < self.clip.count {
                    let outline = self.clip.nodes[self.clip.at];
                    self.clip.at += 1;
                    let map = self.owners.plan.nodes[outline].transform;
                    self.start_path(outline, Some(map), Phase::ClipPath);
                } else { self.phase = Phase::ClipEnd; }
            }
            _ => { write!(&mut self.pending, "{}clip\nnewpath\n", if self.clip.even_odd { "eo" } else { "" }).map_err(|_| SCALAR)?; self.phase = Phase::Parent; }
        }
        Ok(())
    }
    /// 🔭️ Looks ahead through one group for its mask, one member or outline segment per turn, and decides whether it clips hard.
    fn scan_step(&mut self) -> WriteResult<()> {
        let depth = self.depth;
        let id = &self.owners.plan.nodes[self.node].groups[depth].id;
        let Some(other) = self.owners.plan.nodes.get(self.scan.at).filter(|other| other.groups.get(depth).is_some_and(|group| &group.id == id)) else {
            if self.scan.masked && !self.scan.hard { self.flatten(depth)?; } else { self.scopes[depth] = Scope { node: self.node, clip: self.scan.masked }; self.depth += 1; self.phase = if self.scan.masked && !self.planning { Phase::ClipOpen } else { Phase::Parent }; }
            return Ok(());
        };
        let matte = other.groups.get(depth + 1).is_some_and(|group| group.blend_mode.starts_with("mask") && group.id.strip_suffix("#mask") == Some(id.as_str()));
        if matte { self.scan.masked = true; }
        let member = matte && other.visible && other.opacity > 0.0 && !matches!(other.content, DocumentSceneContent::Group { .. });
        if member {
            if self.scan.hard && !hard_outline(other, depth) { self.scan.hard = false; }
            if self.scan.hard {
                let (DocumentSceneContent::Path { segments, fill_rule, .. } | DocumentSceneContent::Glyphs { segments, fill_rule, .. }) = &other.content else { self.scan.at += 1; return Ok(()); };
                if let Some(segment) = segments.get(self.scan.segment) { if self.scan.segment == 0 { self.paint_path_cursor = PaintPathCursor::default(); } self.paint_path_cursor.extend(&mut self.scan.bounds, other.transform, segment, 0.0); self.scan.segment += 1; return Ok(()); }
                let (bounds, even_odd, count) = (self.scan.bounds, fill_rule.as_str() == "evenodd", self.clip.count);
                if count == MAX_OUTLINES || count > 0 && self.clip.even_odd != even_odd || !self.clip.boxes[..count].iter().all(|other| apart(*other, bounds)) { self.scan.hard = false; } else { self.clip.nodes[count] = self.scan.at; self.clip.boxes[count] = bounds; self.clip.even_odd = even_odd; self.clip.count += 1; }
            }
            self.scan.segment = 0;
            self.scan.bounds = UNPAINTED;
        }
        self.scan.at += 1;
        Ok(())
    }
    fn start_path(&mut self, node: usize, map: Option<[f64; 6]>, back: Phase) {
        self.part = 0; self.pen = [0.0; 2]; self.start = [0.0; 2]; self.open = false; self.arc = None;
        self.path_node = node; self.path_map = map; self.path_back = back; self.phase = Phase::Path;
    }
    fn path_step(&mut self) -> WriteResult<()> {
        let segments = segments(&self.owners.plan.nodes[self.path_node]).ok_or(UNRESOLVED)?;
        let out = &mut self.pending;
        let map = self.path_map;
        let at = |point: [f64; 2]| map.map_or(point, |m| place(m, point));
        let line = |out: &mut Fragment, to: [f64; 2], name: &str| write!(out, "{} {} {name}\n", Num(to[0]), Num(to[1]));
        let curve = |out: &mut Fragment, a: [f64; 2], b: [f64; 2], to: [f64; 2]| write!(out, "{} {} {} {} {} {} curveto\n", Num(a[0]), Num(a[1]), Num(b[0]), Num(b[1]), Num(to[0]), Num(to[1]));
        if let Some(arc) = self.arc {
            let step = arc.sweep / self.arc_pieces as f64;
            let a = arc.start + self.arc_piece as f64 * step;
            let b = a + step;
            let k = 4.0 / 3.0 * (step / 4.0).tan();
            let derivative = |angle: f64| [-arc.radii[0] * angle.sin() * arc.rotation.cos() - arc.radii[1] * angle.cos() * arc.rotation.sin(), -arc.radii[0] * angle.sin() * arc.rotation.sin() + arc.radii[1] * angle.cos() * arc.rotation.cos()];
            let (d1, d2) = (derivative(a), derivative(b));
            self.arc_piece += 1;
            let end = if self.arc_piece == self.arc_pieces { self.arc_to } else { arc.point(self.arc_piece as f64 / self.arc_pieces as f64) };
            curve(out, at([self.pen[0] + k * d1[0], self.pen[1] + k * d1[1]]), at([end[0] - k * d2[0], end[1] - k * d2[1]]), at(end)).map_err(|_| SCALAR)?;
            self.pen = end;
            if self.arc_piece == self.arc_pieces { self.arc = None; }
            return Ok(());
        }
        let Some(segment) = segments.get(self.part) else { self.phase = self.path_back; return Ok(()); };
        self.part += 1;
        if !matches!(segment, PathSegment::Move { .. } | PathSegment::Close) && !self.open { line(out, at(self.pen), "moveto").map_err(|_| SCALAR)?; self.start = self.pen; self.open = true; }
        match segment {
            PathSegment::Move { to } => { self.pen = *to; self.start = *to; self.open = true; line(out, at(*to), "moveto") }
            PathSegment::Line { to } => { self.pen = *to; line(out, at(*to), "lineto") }
            PathSegment::Quad { ctrl, to } => {
                let a = [self.pen[0] + (ctrl[0] - self.pen[0]) * 2.0 / 3.0, self.pen[1] + (ctrl[1] - self.pen[1]) * 2.0 / 3.0];
                let b = [to[0] + (ctrl[0] - to[0]) * 2.0 / 3.0, to[1] + (ctrl[1] - to[1]) * 2.0 / 3.0];
                self.pen = *to;
                curve(out, at(a), at(b), at(*to))
            }
            PathSegment::Cubic { ctrl1, ctrl2, to } => { self.pen = *to; curve(out, at(*ctrl1), at(*ctrl2), at(*to)) }
            PathSegment::Arc { rx, ry, rotation, large_arc, sweep, to } => {
                self.arc = arc_geometry(self.pen, [rx.abs(), ry.abs()], *rotation, *large_arc, *sweep, *to);
                self.arc_to = *to;
                if let Some(arc) = self.arc { self.arc_piece = 0; self.arc_pieces = (arc.sweep.abs() / std::f64::consts::FRAC_PI_2).ceil().max(1.0) as usize; Ok(()) } else { self.pen = *to; line(out, at(*to), "lineto") }
            }
            PathSegment::Close => { if self.open { self.pen = self.start; self.open = false; out.write_str("closepath\n") } else { Ok(()) } }
        }.map_err(|_| SCALAR)
    }
    /// 🧩️ Queues the three reusable plane streams of one asset; `back` resumes after them.
    fn define(&mut self, asset: usize, back: Phase) -> WriteResult<()> {
        if self.defined[asset] { self.phase = back; return Ok(()); }
        let source = &self.owners.plan.assets[asset];
        let written = source.picture.as_ref().and_then(|picture| picture.file.as_ref()?.page.as_ref()).map_or(source.image.samples.len() * 15 / 256, |page| page.length() * 5 / 4);
        if self.length + written > self.limits.max_output_bytes { return Err(IMAGE_LIMIT); }
        self.defined[asset] = true;
        self.samples = Some(Samples { asset: Some(asset), masked: self.classes[asset] & MASKED != 0, plane: 0, at: 0, column: 0, carry: [0; 3], carried: 0, back });
        self.phase = Phase::Data;
        Ok(())
    }
    fn data_step(&mut self) -> WriteResult<()> {
        let mut samples = self.samples.ok_or(MISSING_IMAGE)?;
        if let Some((file, page)) = samples.asset.and_then(|asset| {
            let file = self.owners.plan.assets[asset].picture.as_deref()?.file.as_ref()?;
            Some((file, file.page.as_ref()?))
        }) {
            let mut bytes = [0; DATA_PIXELS];
            let count = page.read(&file.bytes, samples.at, &mut bytes);
            if samples.at == 0 { self.pending.write_str("currentfile /ASCII85Decode filter /ReusableStreamDecode filter\n").map_err(|_| SCALAR)?; }
            samples.at += count;
            ascii85(&mut self.pending, &mut samples.column, &bytes[..count]).map_err(|_| SCALAR)?;
            if samples.at < page.length() {
                self.samples = Some(samples);
            } else {
                let out = &mut self.pending;
                (|| -> std::fmt::Result {
                    if samples.column > 0 { out.write_str("\n")?; }
                    out.write_str("~>\n/")?;
                    stream_name(out, samples.asset, FILE_PLANE)?;
                    out.write_str(" exch def\n")
                })().map_err(|_| SCALAR)?;
                self.samples = None;
                self.phase = samples.back;
            }
            if self.length + self.pending.len > self.limits.max_output_bytes { return Err(IMAGE_LIMIT); }
            return Ok(());
        }
        let pixels: Option<&[u8]> = match samples.asset { Some(_) => None, None => Some(&self.owners.raster.as_ref().and_then(|raster| raster.result().ok()).ok_or(RASTER_REFUSED)?.pixels) };
        let total = match samples.asset { Some(asset) => self.owners.plan.assets[asset].image.samples.len(), None => pixels.map_or(0, |pixels| pixels.len() / 4) };
        let count = DATA_PIXELS.min(total - samples.at);
        let mut plane = [0; DATA_PIXELS];
        for index in 0..count {
            let at = samples.at + index;
            let [r, g, b, a]: [u8; 4] = match (samples.asset, pixels) {
                (Some(asset), _) => *self.owners.plan.assets[asset].image.samples.get(at).ok_or(MISSING_IMAGE)?,
                (None, Some(pixels)) => pixels[at * 4..at * 4 + 4].try_into().map_err(|_| RASTER_REFUSED)?,
                (None, None) => return Err(RASTER_REFUSED),
            };
            let mut color = [r, g, b];
            if samples.asset.is_none() && a > 0 { color = color.map(|channel| ((u32::from(channel) * u32::from(a) + 127) / 255 + 255 - u32::from(a)) as u8); }
            if samples.masked && a == 0 { color = KEY; } else if samples.masked && color == KEY { color[2] = 254; }
            plane[index] = color[samples.plane];
        }
        let mut packed = [0; PACKED_BYTES];
        packed[..samples.carried].copy_from_slice(&samples.carry[..samples.carried]);
        let mut length = run_length(&plane[..count], &mut packed, samples.carried);
        if samples.at == 0 { self.pending.write_str("currentfile /ASCII85Decode filter /ReusableStreamDecode filter\n").map_err(|_| SCALAR)?; }
        samples.at += count;
        let last = samples.at == total;
        if last { packed[length] = 128; length += 1; }
        let whole = if last { length } else { length / 4 * 4 };
        ascii85(&mut self.pending, &mut samples.column, &packed[..whole]).map_err(|_| SCALAR)?;
        samples.carried = length - whole;
        samples.carry[..samples.carried].copy_from_slice(&packed[whole..length]);
        let limit = if samples.asset.is_some() { IMAGE_LIMIT } else { RASTER_LIMIT };
        self.samples = Some(samples);
        if last {
            let out = &mut self.pending;
            (|| -> std::fmt::Result {
                if samples.column > 0 { out.write_str("\n")?; }
                out.write_str("~>\n/")?;
                stream_name(out, samples.asset, PLANES[samples.plane])?;
                out.write_str(" exch def\n")
            })().map_err(|_| SCALAR)?;
            if samples.plane == 2 { self.samples = None; self.phase = samples.back; } else { self.samples = Some(Samples { plane: samples.plane + 1, at: 0, column: 0, carried: 0, ..samples }); }
        }
        if self.length + self.pending.len > self.limits.max_output_bytes { return Err(limit); }
        Ok(())
    }
    /// 🍃️ Writes one opaque leaf: its image, or its fill and then its stroke.
    fn paint_step(&mut self) -> WriteResult<()> {
        match self.phase {
            Phase::Leaf => {
                let node = &self.owners.plan.nodes[self.node];
                let [a, b, c, d, e, f] = node.transform;
                write!(&mut self.pending, "gsave\n[{} {} {} {} {} {}] concat\n", Num(a), Num(b), Num(c), Num(d), Num(e), Num(f)).map_err(|_| SCALAR)?;
                self.pass = 0;
                self.phase = if matches!(node.content, DocumentSceneContent::Image { .. }) { Phase::ImageDefine } else { Phase::Pass };
            }
            Phase::ImageDefine => {
                let DocumentSceneContent::Image { asset, .. } = &self.owners.plan.nodes[self.node].content else { return Err(MISSING_IMAGE); };
                let index = asset_of(&self.owners.plan, |id| id == asset)?;
                self.asset = index;
                self.define(index, Phase::ImageDraw)?;
            }
            Phase::ImageDraw => {
                let DocumentSceneContent::Image { width, height, crop, .. } = &self.owners.plan.nodes[self.node].content else { return Err(MISSING_IMAGE); };
                let (width, height, crop, asset) = (*width, *height, *crop, self.asset);
                if width > 0.0 && height > 0.0 {
                    let source = &self.owners.plan.assets[asset];
                    let [wide, high] = source.extent();
                    let file = source.picture.as_deref().and_then(|picture| Some((picture, picture.file.as_ref()?.page.as_ref()?)));
                    let masked = self.classes[asset] & MASKED != 0;
                    let out = &mut self.pending;
                    (|| -> std::fmt::Result {
                        out.write_str("gsave\n")?;
                        match crop {
                            None => write!(out, "{} {} scale\n", Num(width), Num(height))?,
                            Some([x, y, across, down]) => { let (sx, sy) = (width / across, height / down); write!(out, "0 0 {} {} rectclip\n{} {} translate\n{} {} scale\n", Num(width), Num(height), Num(-x * sx), Num(-y * sy), Num(f64::from(wide) * sx), Num(f64::from(high) * sy))?; }
                        }
                        out.write_str("/DeviceRGB setcolorspace\n")?;
                        paint_image(out, Some(asset), wide, high, masked, file)?;
                        out.write_str("grestore\n")
                    })().map_err(|_| SCALAR)?;
                }
                self.phase = Phase::LeafEnd;
            }
            Phase::Pass => {
                if self.pass > 1 { self.phase = Phase::LeafEnd; return Ok(()); }
                self.ink = resolve(&self.owners.plan, &self.owners.plan.nodes[self.node], self.pass)?;
                match self.ink { Ink::Blank => self.pass += 1, Ink::Tile(asset) => self.define(asset, Phase::Style)?, _ => self.phase = Phase::Style }
            }
            Phase::Style => {
                self.pending.write_str("gsave\n").map_err(|_| SCALAR)?;
                self.part = 0;
                if self.pass == 0 { self.phase = Phase::PassPath; return Ok(()); }
                let stroke = stroked(&self.owners.plan.nodes[self.node]).ok_or(UNRESOLVED)?;
                let out = &mut self.pending;
                (|| -> std::fmt::Result {
                    write!(out, "{} setlinewidth\n{} setlinecap\n{} setlinejoin\n", Num(stroke.width), match stroke.cap.as_str() { "round" => 1, "square" => 2, _ => 0 }, match stroke.join.as_str() { "round" => 1, "bevel" => 2, _ => 0 })?;
                    if stroke.join.as_str() == "miter" { write!(out, "{} setmiterlimit\n", Num(stroke.miter_limit_or_default().max(1.0)))?; }
                    out.write_str("[\n")
                })().map_err(|_| SCALAR)?;
                self.phase = Phase::Dash;
            }
            Phase::Dash => {
                let stroke = stroked(&self.owners.plan.nodes[self.node]).ok_or(UNRESOLVED)?;
                let sum = stroke.dash.as_ref().map_or(0.0, |dash| dash.iter().sum::<f64>());
                if let Some(value) = stroke.dash.as_ref().filter(|_| sum > 0.0).and_then(|dash| dash.get(self.part)) {
                    write!(&mut self.pending, "{}\n", Num(*value)).map_err(|_| SCALAR)?;
                    self.part += 1;
                } else {
                    let offset = stroke.dash_offset.filter(|_| sum > 0.0).map_or(0.0, |offset| offset.rem_euclid(2.0 * sum));
                    write!(&mut self.pending, "] {} setdash\n", Num(offset)).map_err(|_| SCALAR)?;
                    self.phase = Phase::PassPath;
                }
            }
            Phase::PassPath => self.start_path(self.node, None, Phase::Paint),
            Phase::Path => self.path_step()?,
            Phase::Paint => self.ink_step()?,
            Phase::Shading => {
                let fill = source(&self.owners.plan.nodes[self.node], self.pass).ok_or(UNRESOLVED)?;
                let list = stops(fill).ok_or(UNRESOLVED)?;
                (self.stops, self.stop_count) = ordered(list)?;
                self.span_count = 0;
                let (first, last) = (self.stops[0], self.stops[self.stop_count - 1]);
                if list[first].offset > 0.0 { self.spans[0] = (0.0, list[first].offset, first, first); self.span_count = 1; }
                for at in 1..self.stop_count {
                    let (left, right) = (self.stops[at - 1], self.stops[at]);
                    if list[right].offset > list[left].offset { self.spans[self.span_count] = (list[left].offset, list[right].offset, left, right); self.span_count += 1; }
                }
                if list[last].offset < 1.0 { self.spans[self.span_count] = (list[last].offset, 1.0, last, last); self.span_count += 1; }
                let out = &mut self.pending;
                (|| -> std::fmt::Result {
                    write!(out, "<<\n/ShadingType {}\n/ColorSpace /DeviceRGB\n/Coords [", if matches!(fill, FillStyle::LinearGradient { .. }) { 2 } else { 3 })?;
                    match fill {
                        FillStyle::LinearGradient { x1, y1, x2, y2, .. } => write!(out, "{} {} {} {}", Num(*x1), Num(*y1), Num(*x2), Num(*y2))?,
                        FillStyle::RadialGradient { cx, cy, r, .. } => write!(out, "{} {} 0 {} {} {}", Num(*cx), Num(*cy), Num(*cx), Num(*cy), Num(*r))?,
                        _ => return Err(std::fmt::Error),
                    }
                    out.write_str("]\n/Extend [true true]\n/Function <<\n/FunctionType 3\n/Domain [0 1]\n/Functions [\n")
                })().map_err(|_| SCALAR)?;
                self.part = 0;
                self.phase = Phase::Function;
            }
            Phase::Function => {
                if self.part < self.span_count {
                    let list = source(&self.owners.plan.nodes[self.node], self.pass).and_then(stops).ok_or(UNRESOLVED)?;
                    let (_, _, left, right) = self.spans[self.part];
                    let (a, b) = (list[left].color, list[right].color);
                    write!(&mut self.pending, "<< /FunctionType 2 /Domain [0 1] /C0 [{} {} {}] /C1 [{} {} {}] /N 1 >>\n", Num(a[0]), Num(a[1]), Num(a[2]), Num(b[0]), Num(b[1]), Num(b[2])).map_err(|_| SCALAR)?;
                    self.part += 1;
                } else { self.pending.write_str("]\n/Bounds [\n").map_err(|_| SCALAR)?; self.part = 0; self.phase = Phase::Bounds; }
            }
            Phase::Bounds => {
                if self.part + 1 < self.span_count { write!(&mut self.pending, "{}\n", Num(self.spans[self.part].1)).map_err(|_| SCALAR)?; self.part += 1; }
                else { self.pending.write_str("]\n/Encode [\n").map_err(|_| SCALAR)?; self.part = 0; self.phase = Phase::Encode; }
            }
            Phase::Encode => {
                if self.part < self.span_count { self.pending.write_str("0 1\n").map_err(|_| SCALAR)?; self.part += 1; }
                else { self.pending.write_str("]\n>>\n>> shfill\n").map_err(|_| SCALAR)?; self.phase = Phase::PassEnd; }
            }
            Phase::Reach => {
                let node = &self.owners.plan.nodes[self.node];
                let Some(fill @ FillStyle::ConicGradient { cx, cy, .. }) = source(node, self.pass) else { return Err(UNRESOLVED); };
                if let Some(segment) = segments(node).and_then(|segments| segments.get(self.part)) { self.reach = self.reach.max(self.conic_path_reach.include(segment, *cx, *cy)); self.part += 1; return Ok(()); }
                let pad = paint(node).1.map_or(0.0, |stroke| stroke.width * stroke.miter_limit_or_default().max(1.0));
                self.reach = (self.reach + pad).ceil().max(1.0);
                if self.length + MESH_BYTES > self.limits.max_output_bytes { return Err(MESH_LIMIT); }
                (self.stops, self.stop_count) = ordered(stops(fill).ok_or(UNRESOLVED)?)?;
                self.part = 0;
                self.phase = Phase::Wedges;
            }
            Phase::Wedges => {
                if self.part == CONIC_WEDGES { self.phase = Phase::PassEnd; return Ok(()); }
                let Some(FillStyle::ConicGradient { cx, cy, angle, stops }) = source(&self.owners.plan.nodes[self.node], self.pass) else { return Err(UNRESOLVED); };
                let (corners, color) = conic_wedge([*cx, *cy], *angle, self.reach, self.part, stops, &self.stops[..self.stop_count]);
                let out = &mut self.pending;
                (|| -> std::fmt::Result {
                    out.write_str("<< /ShadingType 4 /ColorSpace /DeviceRGB /DataSource [\n")?;
                    for [x, y] in corners { write!(out, "0 {} {} {} {} {}\n", Num(x), Num(y), Num(color[0]), Num(color[1]), Num(color[2]))?; }
                    out.write_str("] >> shfill\n")
                })().map_err(|_| SCALAR)?;
                self.part += 1;
            }
            Phase::PassEnd => { self.pending.write_str("grestore\n").map_err(|_| SCALAR)?; self.pass += 1; self.phase = Phase::Pass; }
            Phase::LeafEnd => { self.pending.write_str("grestore\n").map_err(|_| SCALAR)?; self.node += 1; self.phase = Phase::Node; }
            _ => return Err("EPS writer stage invalid"),
        }
        Ok(())
    }
    /// 🎨️ Paints the current path with the resolved ink: a colour, an image pattern, or a shading inside the path's own area.
    fn ink_step(&mut self) -> WriteResult<()> {
        let node = &self.owners.plan.nodes[self.node];
        let even = if self.pass == 0 && paint(node).2 == "evenodd" { "eo" } else { "" };
        let paint_name = if self.pass == 1 { "stroke" } else { "fill" };
        let out = &mut self.pending;
        match self.ink {
            Ink::Blank => return Err(UNRESOLVED),
            Ink::Solid(color) => { write!(out, "{} {} {} setrgbcolor\n{even}{paint_name}\n", Num(color[0]), Num(color[1]), Num(color[2])).map_err(|_| SCALAR)?; self.phase = Phase::PassEnd; }
            Ink::Tile(asset) => {
                let Some(FillStyle::Pattern { width, height, transform: [a, b, c, d, e, f], .. }) = source(node, self.pass) else { return Err(UNRESOLVED); };
                let tile = &self.owners.plan.assets[asset];
                let ([wide, high], masked) = (tile.extent(), self.classes[asset] & MASKED != 0);
                let file = tile.picture.as_deref().and_then(|picture| Some((picture, picture.file.as_ref()?.page.as_ref()?)));
                (|| -> std::fmt::Result {
                    write!(out, "<< /PatternType 1 /PaintType 1 /TilingType 1 /BBox [0 0 {} {}]\n/XStep {} /YStep {}\n/PaintProc {{ pop gsave {} {} scale /DeviceRGB setcolorspace\n", Num(*width), Num(*height), Num(*width), Num(*height), Num(*width), Num(*height))?;
                    paint_image(out, Some(asset), wide, high, masked, file)?;
                    write!(out, "grestore }} >>\n[{} {} {} {} {} {}] makepattern setpattern\n{even}{paint_name}\n", Num(*a), Num(*b), Num(*c), Num(*d), Num(*e), Num(*f))
                })().map_err(|_| SCALAR)?;
                self.phase = Phase::PassEnd;
            }
            Ink::Gradient | Ink::Conic => {
                if self.pass == 1 { out.write_str("strokepath\n").map_err(|_| SCALAR)?; }
                write!(out, "{even}clip\nnewpath\n").map_err(|_| SCALAR)?;
                self.part = 0;
                self.reach = 0.0;
                self.conic_path_reach = ConicPathReach::default();
                self.phase = if matches!(self.ink, Ink::Conic) { Phase::Reach } else { Phase::Shading };
            }
        }
        Ok(())
    }
    /// ✨️ Carries one transparent scope to an opaque image: extent, raster input, the raster child, its samples and its closure.
    fn raster_step(&mut self, storage: &mut Storage<'_, '_>) -> WriteResult<bool> {
        if self.phase == Phase::Merge { self.merge_step()?; return Ok(true); }
        let mut flat = self.flat.ok_or(RASTER_REFUSED)?;
        match self.phase {
            Phase::Extent => {
                let leaf = self.owners.plan.nodes[flat.first].groups.len() == flat.depth;
                let member = self.owners.plan.nodes.get(flat.at).filter(|node| if leaf { flat.at == flat.first } else { node.groups.get(flat.depth).is_some_and(|group| group.id == self.owners.plan.nodes[flat.first].groups[flat.depth].id) });
                if let Some(member) = member {
                    if flat.segment == 0 { self.paint_path_cursor = PaintPathCursor::default(); }
                    if shown(member) && cover(member, flat.segment, &mut flat.member, &mut self.paint_path_cursor) { flat.segment += 1; } else {
                        if shown(member) { flat.effects = flat.effects.max(member.groups.iter().filter(|group| group.effect.is_some()).count()); flat.halo = flat.halo.max(member.groups.iter().filter_map(|group| group.effect).map(spread).sum()); let [l, t, r, b] = inflated(member, flat.member); flat.bounds = [flat.bounds[0].min(l), flat.bounds[1].min(t), flat.bounds[2].max(r), flat.bounds[3].max(b)]; }
                        flat.member = UNPAINTED; flat.segment = 0; flat.at += 1;
                    }
                } else {
                    let count = self.owners.plan.nodes.len();
                    match storage {
                        Storage::Standalone => { self.owners.flattened.try_reserve_exact(count.saturating_sub(self.owners.flattened.len())).map_err(|_| RASTER_REFUSED)?; }
                        Storage::Original(work, effect) => { if !work.reserve_vec(&mut self.owners.flattened, count, effect.actual()).map_err(|_| RASTER_REFUSED)? { return Ok(true); } }
                    }
                    let [x, y, width, height] = self.limits.view_box;
                    let rect = [x.max(flat.bounds[0]), y.max(flat.bounds[1]), (x + width).min(flat.bounds[2]), (y + height).min(flat.bounds[3])];
                    let empty = !(rect[2] > rect[0] && rect[3] > rect[1]);
                    let clip = self.scopes[..self.depth].iter().rev().find(|scope| scope.clip).map_or(0, |scope| scope.node);
                    let scale = if empty { 0.0 } else { effect_raster_extent(rect, self.limits.view_box, EPS_RASTER_RESOLUTION, MAX_RASTER_PIXELS, flat.effects, flat.halo).ok_or(RASTER_REFUSED)?.1 };
                    self.owners.flattened.push(Flattened { end: flat.at, clip, union: rect, area: if empty { 0.0 } else { area_of(rect) }, scale, effects: flat.effects, halo: flat.halo, earliest: flat.first, absorbed: false, empty });
                    self.flat = None;
                    self.phase = Phase::Merge;
                    return Ok(true);
                }
            }
            Phase::Collect => {
                let assets = self.owners.plan.assets.len();
                match storage {
                    Storage::Standalone => { self.owners.raster_nodes.try_reserve_exact(flat.end.saturating_sub(self.owners.raster_nodes.len())).map_err(|_| RASTER_REFUSED)?; self.owners.raster_assets.try_reserve_exact(assets.saturating_sub(self.owners.raster_assets.len())).map_err(|_| RASTER_REFUSED)?; }
                    Storage::Original(work, effect) => { if !work.reserve_vec(&mut self.owners.raster_nodes, flat.end, effect.actual()).map_err(|_| RASTER_REFUSED)? || !work.reserve_vec(&mut self.owners.raster_assets, assets, effect.actual()).map_err(|_| RASTER_REFUSED)? { return Ok(true); } }
                }
                if let Some(asset) = self.owners.plan.assets.get(self.part) { self.owners.raster_assets.push(asset.clone()); self.part += 1; }
                else if flat.at < flat.end {
                    let node = &self.owners.plan.nodes[flat.at];
                    if flat.segment == 0 { self.paint_path_cursor = PaintPathCursor::default(); }
                    if !matches!(node.content, DocumentSceneContent::Group { .. }) && cover(node, flat.segment, &mut flat.member, &mut self.paint_path_cursor) { flat.segment += 1; } else {
                        let kept = !matches!(node.content, DocumentSceneContent::Group { .. }) && (node.groups.iter().any(|group| group.blend_mode.starts_with("mask")) || flat.scale < EPS_RASTER_RESOLUTION || !apart(inflated(node, flat.member), flat.region));
                        if kept {
                            let k = flat.scale;
                            let content = match &node.content {
                                DocumentSceneContent::Path { segments, fill_rule, fill, stroke } | DocumentSceneContent::Glyphs { segments, fill_rule, fill, stroke, .. } => RasterSceneContent::Path { segments: segments.clone(), fill_rule: *fill_rule, fill: fill.clone(), stroke: stroke.clone() },
                                DocumentSceneContent::Image { asset, width, height, crop } => RasterSceneContent::Image { asset: asset.clone(), width: *width, height: *height, crop: *crop },
                                _ => return Err(UNRESOLVED),
                            };
                            let mut groups = node.groups.clone();
                            for group in groups.iter_mut() { group.effect = group.effect.map(|effect| scaled(effect, k)); }
                            let m = node.transform;
                            self.owners.raster_nodes.push(RasterSceneNode { id: node.id.clone(), groups, transform: [m[0] * k, m[1] * k, m[2] * k, m[3] * k, m[4] * k, m[5] * k], opacity: node.opacity, blend_mode: node.blend_mode.clone(), visible: node.visible, content });
                        }
                        flat.member = UNPAINTED; flat.segment = 0; flat.at += 1;
                    }
                } else {
                    self.owners.raster = Some(RasterSceneJob::new(RasterSceneInput { width: flat.width, height: flat.height, origin: flat.origin, tolerance: 0.05, max_pixels: 67_108_864, max_source_bytes: 268_439_552, assets: std::mem::take(&mut self.owners.raster_assets), nodes: std::mem::take(&mut self.owners.raster_nodes) }));
                    self.phase = Phase::Raster;
                }
            }
            Phase::Raster => {
                let raster = self.owners.raster.as_mut().ok_or(RASTER_REFUSED)?;
                let done = match storage {
                    Storage::Original(work, effect) => raster.advance(1, work, effect).map_err(|_| RASTER_REFUSED)?.done,
                    Storage::Standalone => {
                        use semio_framework_pixels::{BlockingTurns, EffectTurns};
                        let authority = semio_framework_value::RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 24, maximum_capacity_bytes: 1 << 30, maximum_release_bytes: 1 << 30, maximum_depth: 4096 };
                        BlockingTurns::new(1).turn(authority, |effect| { let before = effect.performed_work(); let mut work = RetainedWorkLedger::new(authority); let result = raster.advance(1, &mut work, effect).map(|progress| progress.done); if effect.performed_work() == before { effect.performed(1).map_err(|_| RASTER_REFUSED)?; } result.map_err(|_| RASTER_REFUSED) }).map_err(|_| RASTER_REFUSED)??
                    }
                };
                if done {
                    self.samples = Some(Samples { asset: None, masked: true, plane: 0, at: 0, column: 0, carry: [0; 3], carried: 0, back: Phase::RasterPlace });
                    self.phase = Phase::Data;
                }
            }
            Phase::RasterPlace => {
                let (k, width, height) = (flat.scale, flat.width, flat.height);
                let out = &mut self.pending;
                (|| -> std::fmt::Result {
                    write!(out, "gsave\n{} {} translate\n{} {} scale\n/DeviceRGB setcolorspace\n", Num(flat.origin[0] / k), Num(flat.origin[1] / k), Num(f64::from(width) / k), Num(f64::from(height) / k))?;
                    paint_image(out, None, width, height, true, None)?;
                    out.write_str("grestore\nSemioRasterR closefile SemioRasterG closefile SemioRasterB closefile\n")
                })().map_err(|_| SCALAR)?;
                self.phase = Phase::RasterClose;
            }
            _ => {
                if let Some(mut raster) = self.owners.raster.take() { raster.cancel(); let (close, _) = raster.into_retirement(); self.owners.raster_close = Some(close); }
                else if let Some(close) = self.owners.raster_close.as_mut() {
                    match storage {
                        Storage::Original(work, effect) => { if let semio_framework_value::RetainedWorkPoll::Complete(turn) = close.close_step(PAGE, effect) { let step = turn.result.map_err(|_| RASTER_REFUSED)?; work.consume_child(step.progress())?; } }
                        Storage::Standalone => {
                            use semio_framework_pixels::{BlockingTurns, EffectTurns};
                            let authority = semio_framework_value::RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 24, maximum_capacity_bytes: 1 << 30, maximum_release_bytes: 1 << 30, maximum_depth: 4096 };
                            BlockingTurns::new(1).turn(authority, |effect| { let before = effect.performed_work(); let refused = matches!(close.close_step(PAGE, effect), semio_framework_value::RetainedWorkPoll::Complete(turn) if turn.result.is_err()); if effect.performed_work() == before { effect.performed(1).map_err(|_| RASTER_REFUSED)?; } if refused { Err(RASTER_REFUSED) } else { Ok(()) } }).map_err(|_| RASTER_REFUSED)??;
                        }
                    }
                    if close.terminal_is_empty() { self.owners.raster_close = None; }
                } else { self.node = flat.end; self.flat = None; self.part = 0; self.phase = Phase::Node; return Ok(true); }
                return Ok(true);
            }
        }
        self.flat = Some(flat);
        Ok(true)
    }
    fn check(&self) -> WriteResult<()> {
        if self.cancelled { return Err("EPS writer cancelled"); }
        self.failure.map_or(Ok(()), Err)
    }
    fn advance_step(&mut self, storage: &mut Storage<'_, '_>) -> WriteResult<()> {
        let result = if self.work >= self.limits.max_work { Err(WORK_LIMIT) } else { self.step(storage) };
        match result {
            Ok(completed) => { self.work += u64::from(completed); Ok(()) }
            Err(error) => { self.failure = Some(error); Err(error) }
        }
    }
    pub fn advance(&mut self, grant: usize) -> Result<EpsWriteProgress, String> {
        if grant == 0 { return Err("Invalid EPS work grant".into()); }
        self.check()?;
        for _ in 0..grant {
            if self.done() { break; }
            self.advance_step(&mut Storage::Standalone)?;
        }
        Ok(self.progress())
    }
    /// 🎟️ Writes EPS bytes under the original caller’s work and allocation grant.
    pub fn advance_original(&mut self, cx: &mut StepContext<'_>) -> Result<EpsWriteProgress, OriginalWorkFailure<DocumentSceneError>> {
        OriginalWorkFailure::qualify(cx)?;
        if cx.is_cancelled() { OriginalWorkFailure::fold(cx, Some(DocumentSceneError::Cancelled), Default::default(), 0)?; }
        while !cx.should_yield() {
            let idle = self.progress();
            let status = self.check();
            if status.is_ok() && idle.done { return Ok(idle); }
            let demand = if status.is_err() || self.work >= self.limits.max_work { Ok(true) } else { self.next_demand().and_then(|demand| cx.admit_work_step(demand)) };
            if matches!(demand, Ok(false)) { cx.note_silent_gate(idle.phase, None); return Ok(idle); }
            let before = cx.fuel_remaining();
            advance_original_scene(cx, idle, |work, effect| {
                if let Err(error) = &demand { return SceneUnit { result: Err(DocumentSceneError::Refused(error.clone())), cpu: 0, semantic: 0, stop: true }; }
                if let Err(error) = status { return SceneUnit { result: Err(DocumentSceneError::literal(error)), cpu: 0, semantic: 0, stop: true }; }
                let result = self.advance_step(&mut Storage::Original(work, effect)).map_err(DocumentSceneError::literal);
                work.note_source(true);
                SceneUnit { result: result.map(|()| self.progress()), cpu: 1, semantic: 0, stop: true }
            }).result?;
            if before == cx.fuel_remaining() { break; }
        }
        Ok(self.progress())
    }
    pub fn result(&self) -> Result<&Pages, String> { if self.cancelled || self.failure.is_some() || !self.done() { return Err("EPS output incomplete or cancelled".into()); } Ok(&self.owners.output) }
    pub fn cancel(&mut self) { self.cancelled = true; }
    pub fn into_retirement(mut self) -> (EpsWriteRetirement, Option<Pages>) {
        let output = (!self.cancelled && self.failure.is_none() && self.done()).then(|| std::mem::replace(&mut self.owners.output, Pages::new()));
        self.cancelled = true;
        (EpsWriteRetirement::new(self), output)
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
