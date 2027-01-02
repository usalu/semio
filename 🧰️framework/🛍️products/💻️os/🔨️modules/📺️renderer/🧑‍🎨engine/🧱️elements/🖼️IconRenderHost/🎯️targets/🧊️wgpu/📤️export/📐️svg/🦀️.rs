//! 📐️ Bounded first-party vector export of one posed model: clean line chains and merged fill regions per source layer.

extern crate infinite_canvas as infinite_world;

#[path = "../../../../../🎞️Scenes/🎯️targets/🧊️wgpu/🖼️icon-render/📐️request/🦀️.rs"]
pub mod request;
#[cfg(not(target_arch = "wasm32"))]
#[path = "🔺️funded-caps/🦀️.rs"]
mod funded_caps;
#[cfg(not(target_arch = "wasm32"))]
pub use funded_caps::{IconSvgCapRead, IconSvgCapTriangle, IconSvgFundedCap, IconSvgFundedSectionSurface, IconSvgSectionSurfaceOrigin, IconSvgSectionSurfaceRead, IconSvgSectionSurfaceTriangle};
#[cfg(not(target_arch = "wasm32"))]
#[path = "✂️funded-contours/🦀️.rs"]
mod funded_contours;
#[cfg(not(target_arch = "wasm32"))]
pub use funded_contours::{IconSvgContourEdge, IconSvgContourOccurrence, IconSvgContourPath, IconSvgContourPaths, IconSvgFundedContourWeld};

#[cfg(not(target_arch = "wasm32"))]
#[path = "✂️funded-section/🦀️.rs"]
mod funded_section;
#[cfg(not(target_arch = "wasm32"))]
pub use funded_section::{IconSvgFundedSection, IconSvgSectionPiece, IconSvgSectionPieces, IconSvgSectionProvenance};

#[cfg(not(target_arch = "wasm32"))]
#[path = "📏️depth/🦀️.rs"]
mod depth;
#[cfg(not(target_arch = "wasm32"))]
pub use depth::{IconSvgDepthHit, IconSvgDepthPolicy, IconSvgDepthStep, IconSvgFundedDepth};

#[cfg(not(target_arch = "wasm32"))]
#[path = "📐️section-projection/🦀️.rs"]
mod section_projection;
#[cfg(not(target_arch = "wasm32"))]
pub use section_projection::{IconSvgFundedSectionProjection, IconSvgProjectedSectionFace, IconSvgProjectedSectionFaces};

#[cfg(not(target_arch = "wasm32"))]
#[path = "📐️projected-faces/🦀️.rs"]
mod projected_faces;
#[cfg(not(target_arch = "wasm32"))]
pub use projected_faces::{IconSvgFundedProjection, IconSvgProjectedFace, IconSvgProjectedFaces};

#[cfg(not(target_arch = "wasm32"))]
#[path = "📖️triangle-cursor/🦀️.rs"]
mod triangle_cursor;
#[cfg(not(target_arch = "wasm32"))]
pub use triangle_cursor::{IconSvgProjectionCursor, IconSvgProjectionRead, IconSvgProjectionTriangle};

#[path = "🎚️alpha/🦀️.rs"]
mod alpha;
pub use alpha::unpremultiply_rgba;
#[path = "🛂️validation/🦀️.rs"]
mod validation;
pub use validation::{validate_request, IconExportFormat, ValidatedIconExportRequest};
#[cfg(not(target_os = "wasi"))]
#[path = "../🖼️preview/🦀️.rs"]
pub mod preview;

use infinite_world::world::World3dMeshAsset;
use ui_scene::math::SceneViewportMask3d;

use crate::request::{icon_render_camera_pose, icon_render_fitted_pose, icon_render_model, IconRenderCameraPose, IconRenderDrawingFields, IconRenderRequestFields};

#[path = "📦️assembly/🦀️.rs"]
mod assembly;
pub use assembly::{IconSvgAssembly, IconSvgAssemblyBake, IconSvgAssemblyInput, IconSvgAssemblyPart, IconSvgAssemblyRejected};
#[cfg(not(target_arch = "wasm32"))]
pub use assembly::IconSvgFundedAssemblyMerge;
#[cfg(not(target_arch = "wasm32"))]
#[path = "🔪️solid-cut/🗺️plan.rs"]
mod cut_plan;
#[cfg(not(target_arch = "wasm32"))]
pub use cut_plan::{CutPair, CutPlanStep, SolidCutPlan};
#[cfg(all(test, not(target_arch = "wasm32")))]
#[path = "🔪️solid-cut/🦀️.rs"]
mod solid_cut;
#[path = "✏️candidates/🦀️.rs"]
mod candidates;
#[path = "🍽️cuts/🦀️.rs"]
mod cuts;
#[path = "🧊️brep-lines/🦀️.rs"]
mod brep_lines;
#[path = "🗂️layers/🦀️.rs"]
mod layers;
#[path = "🧱️model/🦀️.rs"]
mod model;
#[path = "📝️output/🦀️.rs"]
mod output;
#[path = "🎨️paint/🦀️.rs"]
mod paint;
#[path = "🎥️view/🦀️.rs"]
mod view;

use candidates::{Pass, PassStage, SectionSettings, Settings};
use cuts::Uniting;
use layers::LayerTable;
pub use model::IconSvgModel;
use model::{CrossingSearch, Extraction, FrameBuilder, Pose, SectionBuilder};
use output::{chain_path, loop_path, segment_path, Document, LineStyle, Piece};
use semio_renderer_projected_linework::section::Plane;
use paint::{encode, parse_color, parse_linear, Shading};
use view::DrawingView;

const SVG_OUTPUT_CAPACITY: usize = 64 * 1024 * 1024;

/// ⏱️ Work units of one `advance` call: a time slice of a few milliseconds in an optimized build.
const QUANTUM: usize = 8192;
const PROGRESS_TOTAL: usize = 1000;
/// 📏️ Distance between hatch lines and the width of one, on the sheet.
const HATCH_SPACING_MILLIMETRES: f64 = 1.5;
const HATCH_WIDTH: f32 = 0.75;

/// 🧺️ Which parts of the drawing an export writes; the raster export composes them with its own surfaces.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct IconSvgParts {
    pub background: bool,
    pub fills: bool,
    pub lines: bool,
}

impl Default for IconSvgParts {
    fn default() -> Self {
        Self { background: true, fills: true, lines: true }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Phase {
    Extract,
    Merge,
    Retire,
    Weld,
    Cut,
    Intersect,
    Unite,
    Draw,
    Plan,
    Write,
    Complete,
    Close,
}

pub struct IconSvgRejected {
    fault: String,
    asset: Option<World3dMeshAsset>,
    model: Option<IconSvgModel>,
    assembly: Option<IconSvgAssembly>,
}

impl std::fmt::Debug for IconSvgRejected {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("IconSvgRejected").field("fault", &self.fault).field("owns_asset", &self.asset.is_some()).finish()
    }
}

impl IconSvgRejected {
    pub fn fault(&self) -> &str {
        &self.fault
    }

    /// 🗿️ Returns the refused model to its owner.
    pub fn take_model(&mut self) -> Option<IconSvgModel> {
        self.model.take()
    }

    /// 🧩️ Returns a refused assembly to its owner.
    pub fn take_assembly(&mut self) -> Option<IconSvgAssembly> { self.assembly.take() }

    pub fn close_step(&mut self) -> bool {
        if let Some(assembly) = self.assembly.as_mut() {
            if !assembly.close_step() { return false }
            self.assembly = None;
        }
        if let Some(asset) = self.asset.as_mut() {
            if !asset.close_step() {
                return false;
            }
            self.asset = None;
        }
        if let Some(model) = self.model.as_mut() {
            if !model.close_step() {
                return false;
            }
            self.model = None;
        }
        true
    }

    pub fn terminal_is_empty(&self) -> bool {
        self.asset.is_none() && self.model.is_none() && self.assembly.is_none()
    }
}

pub struct IconSvgExport {
    phase: Phase,
    request: Option<Box<IconRenderRequestFields>>,
    dimensions: (u32, u32),
    parts: IconSvgParts,
    asset: Option<World3dMeshAsset>,
    extraction: Option<Box<Extraction>>,
    merging: Option<Box<assembly::merge::AssemblyMerge>>,
    model: Option<IconSvgModel>,
    welding: Option<Box<FrameBuilder>>,
    cutting: Option<Box<SectionBuilder>>,
    framed: Option<IconRenderCameraPose>,
    crossing: Option<Box<CrossingSearch>>,
    uniting: Option<Box<Uniting>>,
    pass: Option<Box<Pass>>,
    pieces: Vec<Piece>,
    piece: usize,
    completed: usize,
    output: Option<Vec<u8>>,
    fault: Option<String>,
}

fn parse_request(request_json: &str) -> Result<(IconRenderRequestFields, (u32, u32)), String> {
    let validated = validate_request(request_json)?;
    validated.request.single_asset_url().map_err(str::to_owned)?;
    if validated.format != IconExportFormat::Svg {
        return Err("icon SVG export received a non-SVG request".into());
    }
    Ok((validated.request, validated.dimensions))
}

impl IconSvgExport {
    #[expect(clippy::result_large_err, reason = "SVG refusal returns the exact decoded asset owner for bounded retirement.")]
    pub fn new(request_json: &str, asset: World3dMeshAsset) -> Result<Self, IconSvgRejected> {
        let refused = |fault, asset| IconSvgRejected { fault, asset: Some(asset), model: None, assembly: None };
        let (request, dimensions) = match parse_request(request_json) {
            Ok(parsed) => parsed,
            Err(fault) => return Err(refused(fault, asset)),
        };
        let extraction = match Extraction::new(&asset) {
            Ok(extraction) => extraction,
            Err(fault) => return Err(refused(fault, asset)),
        };
        let mut export = Self::owner(request, dimensions, Phase::Extract);
        export.extraction = Some(Box::new(extraction));
        export.asset = Some(asset);
        Ok(export)
    }

    /// ♻️ Draws a retained model again, repeating only what the request's pose and camera change.
    #[expect(clippy::result_large_err, reason = "SVG refusal returns the exact model owner.")]
    pub fn with_model(request_json: &str, model: IconSvgModel) -> Result<Self, IconSvgRejected> {
        #[cfg(not(target_arch = "wasm32"))]
        if model.funded_triangles.is_some() { return Err(IconSvgRejected { fault: "icon SVG funded triangle replay is not yet supported".into(), asset: None, model: Some(model), assembly: None }) }
        if model.origin.is_some() { return Err(IconSvgRejected { fault: "icon SVG assembly model requires assembly replay".into(), asset: None, model: Some(model), assembly: None }) }
        match parse_request(request_json) {
            Ok((request, dimensions)) => {
                let mut export = Self::owner(request, dimensions, Phase::Weld);
                export.model = Some(model);
                Ok(export)
            }
            Err(fault) => Err(IconSvgRejected { fault, asset: None, model: Some(model), assembly: None }),
        }
    }

    /// 🧩️ Draws all baked sources together through one section and visibility pass.
    #[expect(clippy::result_large_err, reason = "Refusal returns all retained source models for bounded retirement.")]
    pub fn with_assembly(request_json: &str, assembly: IconSvgAssembly) -> Result<Self, IconSvgRejected> {
        let validated = match validate_request(request_json) {
            Ok(validated) => validated,
            Err(fault) => return Err(IconSvgRejected { fault, asset: None, model: None, assembly: Some(assembly) }),
        };
        let requested = validated.request.sources.as_deref();
        if validated.format != IconExportFormat::Svg || requested.is_none_or(|sources| sources.len() != assembly.sources.len() || sources.iter().zip(&assembly.sources).any(|(source, part)| source != &part.source)) {
            return Err(IconSvgRejected { fault: "icon SVG assembly does not match its request".into(), asset: None, model: None, assembly: Some(assembly) });
        }
        if requested.is_some_and(|sources| sources.iter().any(|source| source.role == crate::request::IconRenderSourceRole::Cutter)) {
            return Err(IconSvgRejected { fault: "native icon cutters are not yet supported".into(), asset: None, model: None, assembly: Some(assembly) });
        }
        let bounds = match assembly::merge::AssemblyMerge::validate(&assembly) {
            Ok(bounds) => bounds,
            Err(fault) => return Err(IconSvgRejected { fault: fault.to_owned(), asset: None, model: None, assembly: Some(assembly) }),
        };
        let merge = match assembly::merge::AssemblyMerge::new(assembly, bounds) {
            Ok(merge) => merge,
            Err((fault, assembly)) => return Err(IconSvgRejected { fault, asset: None, model: None, assembly: Some(assembly) }),
        };
        let mut export = Self::owner(validated.request, validated.dimensions, Phase::Merge);
        export.merging = Some(Box::new(merge));
        Ok(export)
    }

    fn owner(request: IconRenderRequestFields, dimensions: (u32, u32), phase: Phase) -> Self {
        Self {
            phase,
            request: Some(Box::new(request)),
            dimensions,
            parts: IconSvgParts::default(),
            asset: None,
            extraction: None,
            merging: None,
            model: None,
            welding: None,
            cutting: None,
            framed: None,
            crossing: None,
            uniting: None,
            pass: None,
            pieces: Vec::new(),
            piece: 0,
            completed: 0,
            output: None,
            fault: None,
        }
    }

    /// 🎛️ Restricts the written parts; call before the first `advance`.
    pub fn select(mut self, parts: IconSvgParts) -> Self {
        self.parts = parts;
        self
    }

    /// 🗿️ Hands the view-independent model to the next export once it is complete; an unfinished drawing is cancelled.
    pub fn take_model(&mut self) -> Option<IconSvgModel> {
        let model = self.model.take()?;
        if self.phase != Phase::Complete {
            self.cancel();
        }
        Some(model)
    }

    pub fn advance(&mut self) -> Result<bool, String> {
        if self.phase == Phase::Complete {
            return Ok(true);
        }
        if self.phase == Phase::Close {
            return Err(self.fault.clone().unwrap_or_else(|| "icon SVG export was cancelled".into()));
        }
        let mut spent = 0;
        while spent < QUANTUM && self.phase != Phase::Complete {
            match self.work() {
                Ok(cost) => spent += cost.max(1),
                Err(fault) => {
                    self.fault = Some(fault.clone());
                    self.phase = Phase::Close;
                    return Err(fault);
                }
            }
        }
        self.completed = self.completed.max(self.position());
        Ok(self.phase == Phase::Complete)
    }

    /// 📊️ Phase number, completed and total permille.
    pub fn progress(&self) -> (u8, usize, usize) {
        (self.phase as u8, self.completed, PROGRESS_TOTAL)
    }

    fn position(&self) -> usize {
        let (base, span) = match self.phase {
            Phase::Extract => return 0,
            Phase::Merge => return self.merging.as_ref().map_or(0, |merge| (merge.progress().clamp(0.0, 1.0) * 99.0) as usize),
            Phase::Retire => (50, 0),
            Phase::Weld => (100, 0),
            Phase::Cut => (150, 0),
            Phase::Intersect => (200, 0),
            Phase::Unite => (290, 0),
            Phase::Draw => {
                let Some((pass, model)) = self.pass.as_ref().zip(self.model.as_ref()) else { return 300 };
                let Some(frame) = model.drawn(pass.settings.section.is_some()) else { return 300 };
                let stage = pass.stage as usize;
                return 300 + stage * 65 + (pass.fraction(model, frame).clamp(0.0, 1.0) * 64.0) as usize;
            }
            Phase::Plan => (950, 0),
            Phase::Write => (950, 49),
            Phase::Complete => return PROGRESS_TOTAL,
            Phase::Close => return 0,
        };
        base + span * self.piece / self.pieces.len().max(1)
    }

    #[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
    pub fn dimensions(&self) -> (u32, u32) { self.dimensions }

    pub fn take_svg(&mut self) -> Option<Vec<u8>> {
        (self.phase == Phase::Complete).then(|| self.output.take()).flatten()
    }

    pub fn cancel(&mut self) {
        self.fault = None;
        self.phase = Phase::Close;
    }

    pub fn close_step(&mut self) -> bool {
        self.phase = Phase::Close;
        if let Some(pass) = self.pass.as_mut() {
            if !pass.close_step() {
                return false;
            }
            self.pass = None;
            return false;
        }
        if let Some(search) = self.crossing.as_mut() {
            if !search.close_step() {
                return false;
            }
            self.crossing = None;
            return false;
        }
        if let Some(merge) = self.merging.as_mut() {
            if !merge.close_step() { return false }
            self.merging = None;
            return false;
        }
        self.welding = None;
        self.cutting = None;
        self.uniting = None;
        if let Some(extraction) = self.extraction.as_mut() {
            if !extraction.model.close_step() {
                return false;
            }
            self.extraction = None;
            return false;
        }
        if let Some(asset) = self.asset.as_mut() {
            if !asset.close_step() {
                return false;
            }
            self.asset = None;
            return false;
        }
        if let Some(model) = self.model.as_mut() {
            if !model.close_step() {
                return false;
            }
            self.model = None;
            return false;
        }
        if !self.pieces.is_empty() {
            self.pieces.truncate(self.pieces.len().saturating_sub(64));
            return false;
        }
        if self.output.as_mut().is_some_and(|output| !output.is_empty()) {
            let output = self.output.as_mut().expect("checked SVG output");
            output.truncate(output.len().saturating_sub(64 * 1024));
            return false;
        }
        self.output = None;
        self.request = None;
        true
    }

    pub fn terminal_is_empty(&self) -> bool {
        self.asset.is_none() && self.extraction.is_none() && self.merging.is_none() && self.model.is_none() && self.welding.is_none() && self.cutting.is_none() && self.crossing.is_none() && self.uniting.is_none() && self.pass.is_none() && self.pieces.is_empty() && self.output.is_none() && self.request.is_none()
    }

    fn work(&mut self) -> Result<usize, String> {
        match self.phase {
            Phase::Extract => {
                let (Some(extraction), Some(asset)) = (self.extraction.as_mut(), self.asset.as_ref()) else { return Err("icon SVG extraction was missing".into()) };
                if extraction.step(asset)? {
                    self.model = self.extraction.take().map(|extraction| extraction.model);
                    self.phase = Phase::Retire;
                }
                Ok(8)
            }
            Phase::Merge => {
                let merge = self.merging.as_mut().ok_or("icon SVG assembly merge was missing")?;
                if merge.step()? {
                    self.model = merge.take_model();
                    self.merging = None;
                    self.phase = Phase::Weld;
                }
                Ok(8)
            }
            Phase::Retire => {
                if let Some(asset) = self.asset.as_mut() {
                    if asset.close_step() {
                        self.asset = None;
                    }
                    return Ok(64);
                }
                self.phase = Phase::Weld;
                Ok(1)
            }
            Phase::Weld => self.weld(),
            Phase::Cut => self.cut(),
            Phase::Intersect => self.intersect(),
            Phase::Unite => self.unite(),
            Phase::Draw => {
                let (Some(pass), Some(model)) = (self.pass.as_mut(), self.model.as_ref()) else { return Err("icon SVG drawing pass was missing".into()) };
                let frame = model.drawn(pass.settings.section.is_some()).ok_or("icon SVG frame was missing")?;
                let cost = pass.step(model, frame, QUANTUM)?;
                if pass.stage == PassStage::Done {
                    self.phase = Phase::Plan;
                }
                Ok(cost)
            }
            Phase::Plan => {
                self.plan()?;
                Ok(QUANTUM)
            }
            Phase::Write => self.write(),
            Phase::Complete | Phase::Close => Ok(QUANTUM),
        }
    }

    fn weld(&mut self) -> Result<usize, String> {
        let (Some(request), Some(model)) = (self.request.as_ref(), self.model.as_mut()) else { return Err("icon SVG model was missing".into()) };
        let pose = Pose::new(crate::request::icon_render_model(request).cols.map(|column| column.map(f64::from)));
        if self.welding.is_none() {
            if model.frame.as_ref().is_some_and(|frame| pose.matches(frame)) {
                self.phase = Phase::Cut;
                return Ok(1);
            }
            model.frame = None;
            model.section = None;
            self.welding = Some(Box::new(FrameBuilder::new(pose, model.triangles.len())));
        }
        let count = model.triangles.len();
        let node = |triangle: usize| model.node(triangle);
        let linking = self.welding.as_ref().is_some_and(|welding| welding.linking(count, node));
        let welded = self.welding.as_mut().and_then(|welding| welding.step(count, node, |triangle| pose.triangle(model.triangles[triangle].points), QUANTUM / 8));
        if let Some(frame) = welded {
            model.frame = Some(Box::new(frame));
            self.welding = None;
            self.phase = Phase::Cut;
        }
        Ok(match self.welding {
            Some(_) if linking => QUANTUM / 4,
            Some(_) => 4,
            None => QUANTUM,
        })
    }

    /// ✂️ Cuts the frame with the request's plane unless the model already holds that section.
    fn cut(&mut self) -> Result<usize, String> {
        let (Some(request), Some(model)) = (self.request.as_ref(), self.model.as_mut()) else { return Err("icon SVG model was missing".into()) };
        let Some(section) = request.section.as_ref() else {
            self.phase = Phase::Intersect;
            return Ok(1);
        };
        let linear = crate::request::icon_render_model(request).cols.map(|column| column.map(f64::from));
        let origin = model.origin.unwrap_or_else(|| std::array::from_fn(|axis| linear[3][axis]));
        let plane = Plane { origin: std::array::from_fn(|axis| section.origin[axis] - origin[axis]), normal: section.normal };
        if model.section.as_ref().is_some_and(|(key, _)| *key == SectionBuilder::key(plane)) {
            self.phase = Phase::Intersect;
            return Ok(1);
        }
        let cutting = self.cutting.get_or_insert_with(|| Box::new(SectionBuilder::new(plane, Pose::new(linear))));
        if let Some(frame) = cutting.step(model, QUANTUM / 8)? {
            model.section = Some((cutting.key, Box::new(frame)));
            self.cutting = None;
            self.phase = Phase::Intersect;
        }
        Ok(QUANTUM / 8)
    }

    fn intersect(&mut self) -> Result<usize, String> {
        if self.pass.is_none() {
            let settings = self.settings()?;
            self.pass = Some(Box::new(Pass::new(settings)));
            if let (Some(request), Some(model)) = (self.request.as_deref(), self.model.as_ref()) {
                self.framed = Some(self.camera(request, model));
            }
        }
        let (Some(pass), Some(model)) = (self.pass.as_ref(), self.model.as_mut()) else { return Err("icon SVG model was missing".into()) };
        let sectioned = pass.settings.section.is_some();
        let frame = model.drawn(sectioned).ok_or("icon SVG frame was missing")?;
        if !pass.settings.needs_intersections() || frame.intersections.is_some() {
            self.phase = Phase::Unite;
            return Ok(1);
        }
        let search = self.crossing.get_or_insert_default();
        let inserting = search.inserting(frame);
        if let Some(found) = search.step(model, frame)? {
            if let Some(frame) = model.drawn_mut(sectioned) {
                frame.intersections = Some(found);
            }
            self.crossing = None;
            self.phase = Phase::Unite;
        }
        Ok(if inserting { 4 } else { QUANTUM / 2 })
    }

    /// 🧩️ Unites touching cut faces that look the same; a retained section keeps the areas for the next camera.
    fn unite(&mut self) -> Result<usize, String> {
        let (Some(pass), Some(model)) = (self.pass.as_mut(), self.model.as_mut()) else { return Err("icon SVG model was missing".into()) };
        let mut cut = model.drawn_mut(pass.settings.section.is_some()).and_then(|frame| frame.cut.take());
        if let Some(cut) = cut.as_mut() {
            let uniting = self.uniting.get_or_insert_with(|| Box::new(Uniting::new(model, cut, &pass.settings)));
            if let Some(faces) = uniting.step(cut) {
                pass.cuts = faces;
                self.uniting = None;
                self.phase = Phase::Draw;
            }
        } else {
            self.phase = Phase::Draw;
        }
        if let Some(frame) = model.drawn_mut(pass.settings.section.is_some()) {
            frame.cut = cut;
        }
        Ok(QUANTUM / 8)
    }

    fn settings(&self) -> Result<Settings, String> {
        let (Some(request), Some(model)) = (self.request.as_deref(), self.model.as_ref()) else { return Err("icon SVG request was missing".into()) };
        let default_drawing = IconRenderDrawingFields::default();
        let drawing = request.drawing.as_ref().unwrap_or(&default_drawing);
        let camera = self.camera(request, model);
        let line_scale = request.line_scale();
        let stroke = drawing.visible_color.as_deref().or_else(|| request.material.as_ref().and_then(|material| material.stroke.as_deref())).unwrap_or("#000000").trim();
        let visible = (drawing.visible_lines && !stroke.eq_ignore_ascii_case("none") && !stroke.eq_ignore_ascii_case("transparent"))
            .then(|| LineStyle { color: parse_color(stroke), width: drawing.visible_width * line_scale, dashed: false });
        let hidden = drawing.hidden_lines.then(|| LineStyle { color: parse_color(drawing.hidden_color.as_deref().unwrap_or("#808080")), width: drawing.hidden_width * line_scale, dashed: true });
        let outline = drawing.outline_lines.then(|| LineStyle { color: parse_color(drawing.outline_color.as_deref().unwrap_or("#000000")), width: drawing.outline_width * line_scale, dashed: false });
        let section_line = request.section.as_ref().filter(|_| self.parts.lines).map(|_| LineStyle { color: parse_color(drawing.outline_color.as_deref().unwrap_or("#000000")), width: drawing.section_width.unwrap_or(2.0 * drawing.outline_width) * line_scale, dashed: false });
        let view = DrawingView::new(request, &camera, self.dimensions, model.origin);
        let fill = drawing.fill && drawing.fill_opacity > 0.0;
        let section = request.section.as_ref().map(|section| SectionSettings {
            seen: view.sees(section.origin, section.normal),
            hatch: section.hatch,
            ink: section.fill.as_deref().map(|color| encode(parse_linear(color))),
            opacity: section.fill_opacity.unwrap_or(1.0) as f32 * section.fill.as_deref().map_or(1.0, |color| parse_color(color)[3]),
            blank: request.background.as_deref().map(str::trim).filter(|background| drawing.background && !background.is_empty() && !background.eq_ignore_ascii_case("transparent")).map_or([255; 3], |background| encode(parse_linear(background))),
            surfaced: fill,
            spacing: HATCH_SPACING_MILLIMETRES / 25.4 * request.dpi(),
            thin: HATCH_SPACING_MILLIMETRES / 25.4 * request.dpi() + f64::from(drawing.section_width.unwrap_or(2.0 * drawing.outline_width) * line_scale),
        });
        let layers = LayerTable::new(&model.layers, &drawing.layer_mappings, line_scale);
        let widths = [section_line, outline, visible, hidden].into_iter().flatten().map(|style| style.width).chain(layers.targets.iter().filter_map(|target| target.width));
        let fragment_extent = f64::from(widths.filter(|width| *width > 0.0).fold(line_scale, f32::min));
        Ok(Settings {
            view,
            section,
            shading: Shading::new(request, drawing),
            layers,
            fill: self.parts.fills && fill,
            crease_angle: f64::from(drawing.crease_angle),
            intersection_lines: drawing.intersection_lines,
            styles: if self.parts.lines { [section_line, outline, visible, hidden] } else { [None; 4] },
            line_easing: f64::from(drawing.line_easing * line_scale),
            fragment_extent,
        })
    }

    /// 🎥️ The camera of this shot, fitted to the exact vertex bounds; a model without faces falls back to its mesh bounds.
    fn camera(&self, request: &IconRenderRequestFields, model: &IconSvgModel) -> IconRenderCameraPose {
        let model_translation = icon_render_model(request).cols[3];
        let translation = model.origin.unwrap_or_else(|| std::array::from_fn(|axis| f64::from(model_translation[axis])));
        match model.frame.as_ref().and_then(|frame| frame.bounds) {
            Some((low, high)) => {
                let placed = |corner: [f64; 3]| std::array::from_fn(|axis| corner[axis] + translation[axis]);
                icon_render_fitted_pose(request, Some((placed(low), placed(high))))
            }
            None if model.origin.is_some() => {
                let bounds = (model.bounds.0.map(f64::from), model.bounds.1.map(f64::from));
                let placed = |corner: [f64; 3]| std::array::from_fn(|axis| corner[axis] + translation[axis]);
                icon_render_fitted_pose(request, Some((placed(bounds.0), placed(bounds.1))))
            }
            None => icon_render_camera_pose(request, Some(model.bounds)),
        }
    }

    /// 📸️ The camera the drawing was made with, once the model is framed.
    pub fn fitted_camera(&self) -> Option<&IconRenderCameraPose> {
        self.framed.as_ref()
    }

    fn document<'a>(&'a self) -> Result<Document<'a>, String> {
        let (Some(request), Some(pass)) = (self.request.as_deref(), self.pass.as_deref()) else { return Err("icon SVG drawing was missing".into()) };
        let default_drawing = IconRenderDrawingFields::default();
        let drawing = request.drawing.as_ref().unwrap_or(&default_drawing);
        Ok(Document {
            dimensions: self.dimensions,
            millimetres: request.sheet_millimetres(),
            mask: if request.shape.as_deref() == Some("ellipse") { SceneViewportMask3d::Ellipse } else { SceneViewportMask3d::Rectangle },
            background: request.background.as_deref().map(str::trim).filter(|background| self.parts.background && drawing.background && !background.eq_ignore_ascii_case("transparent") && !background.is_empty()).map(parse_color),
            fill_opacity: drawing.fill_opacity,
            styles: pass.settings.styles,
            layers: &pass.settings.layers,
            paints: &pass.paints,
            regions: &pass.regions,
            backings: &pass.backings,
            chains: &pass.chains,
            caps: &pass.caps,
            hatches: &pass.hatches,
            hatch_width: HATCH_WIDTH * request.line_scale(),
        })
    }

    fn plan(&mut self) -> Result<(), String> {
        let pieces = self.document()?.plan();
        self.pieces = pieces;
        self.piece = 0;
        self.output = Some(Vec::new());
        self.phase = Phase::Write;
        Ok(())
    }

    fn write(&mut self) -> Result<usize, String> {
        let Some(pass) = self.pass.as_ref() else { return Err("icon SVG drawing was missing".into()) };
        if let Some(piece) = self.pieces.get(self.piece) {
            let text = match piece {
                Piece::Text(text) => std::borrow::Cow::Borrowed(text.as_str()),
                Piece::Loop(region, ring) => std::borrow::Cow::Owned(loop_path(&pass.regions[*region].loops[*ring])),
                Piece::BackingLoop(backing, ring) => std::borrow::Cow::Owned(loop_path(&pass.backings[*backing].loops[*ring])),
                Piece::Chain(chain) => std::borrow::Cow::Owned(chain_path(&pass.chains[*chain], pass.settings.line_easing)),
                Piece::CapLoop(cap, ring) => std::borrow::Cow::Owned(loop_path(&pass.caps[*cap].loops[*ring])),
                Piece::Hatch(hatch, segment) => std::borrow::Cow::Owned(segment_path(&pass.hatches[*hatch].loops[*segment])),
            };
            append_output(&mut self.output, &text)?;
            self.piece += 1;
            return Ok(text.len() / 16 + 1);
        }
        if let Some(pass) = self.pass.as_mut() {
            if pass.close_step() {
                self.pass = None;
                self.pieces = Vec::new();
                self.request = None;
                self.phase = Phase::Complete;
            }
        }
        Ok(QUANTUM / 16)
    }
}

fn append_output(output: &mut Option<Vec<u8>>, value: &str) -> Result<(), String> {
    let output = output.get_or_insert_with(Vec::new);
    let next = output.len().checked_add(value.len()).ok_or("icon SVG byte count overflowed")?;
    if next > SVG_OUTPUT_CAPACITY {
        return Err("icon SVG exceeded the output byte budget".into());
    }
    output.extend_from_slice(value.as_bytes());
    Ok(())
}

#[cfg(test)]
#[path = "../../../../🧪️tests/📤️svg-export/🦀️.rs"]
mod tests;

#[cfg(test)]
#[path = "../../../../🧪️tests/🕶️line-visibility/🦀️.rs"]
mod visibility_tests;

#[cfg(test)]
#[path = "../../../../🧪️tests/🔪️section-drawing/🦀️.rs"]
mod section_tests;
