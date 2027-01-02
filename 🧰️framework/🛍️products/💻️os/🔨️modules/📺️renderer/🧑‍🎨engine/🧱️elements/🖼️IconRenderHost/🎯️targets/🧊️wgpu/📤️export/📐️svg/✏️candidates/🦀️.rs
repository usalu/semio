//! ✏️ One camera's pass over a frame: facet paint and occluders, line candidates with their visibility, and the planar kernels.

use std::collections::{BTreeMap, VecDeque};

use semio_renderer_projected_linework::{
    cleanup::{Class, Cleanup, Options, Polyline, Step},
    frustum::{clip_line_precise, clip_polygon_precise},
    regions::{Backing, BackingPaint, Region, RegionStep, Regions},
    section::{pieces, Hatching},
    visibility::{LineStep, Occluders, OutlineScan, OutlineStep, ProjectedLine},
};

use super::brep_lines::CurveSampling;
use super::cuts::CutFace;
use super::layers::LayerTable;
use super::model::{Frame, FrameCut, IconSvgModel, Part};
use super::output::{CutPath, LineStyle, Paint};
use super::paint::Shading;
use super::view::{transform_clip_coordinates, DrawingView};
use crate::request::IconRenderHatch;

const HEALING_LENGTH: f64 = 0.5;
const SEGMENT_CAPACITY: usize = super::SVG_OUTPUT_CAPACITY / 64;
const NONE: u32 = u32::MAX;
const RELEASE: usize = 4096;
/// 🤝️ Share of the drawing's depth range within which the fill kernel holds two depths equal.
const DEPTH_TIE: f64 = 1.0 / 1_048_576.0;

/// 🪙️ Work units of one facet, one edge and one bounded visibility or output slice.
const FACE_UNITS: usize = 8;
const EDGE_UNITS: usize = 4;
const LINE_UNITS: usize = 16;

/// 🔪️ How a pass draws the section of its frame.
pub(super) struct SectionSettings {
    pub seen: bool,
    pub hatch: IconRenderHatch,
    pub ink: Option<[u8; 3]>,
    pub opacity: f32,
    pub blank: [u8; 3],
    pub surfaced: bool,
    pub spacing: f64,
    /// 🩻️ Cut pieces of a smaller mean width cannot show hatch and are solid.
    pub thin: f64,
}

/// ⚙️ What one request asks of a pass.
pub(super) struct Settings {
    pub view: DrawingView,
    pub section: Option<SectionSettings>,
    pub shading: Shading,
    pub layers: LayerTable,
    pub fill: bool,
    pub crease_angle: f64,
    pub intersection_lines: bool,
    pub styles: [Option<LineStyle>; 4],
    /// 🫧️ Size below which lines connected to nothing else are left out: the thinnest line, at most one CSS pixel of the sheet.
    pub fragment_extent: f64,
    pub line_easing: f64,
}

impl Settings {
    pub(super) fn lines(&self) -> bool {
        self.styles[1..].iter().any(Option::is_some)
    }

    pub(super) fn needs_intersections(&self) -> bool {
        self.fill || self.intersection_lines && self.lines()
    }
}

#[derive(Clone, Copy)]
struct Face {
    target: u32,
    paint: u32,
    drawn: bool,
    opaque: bool,
}

const UNSEEN: Face = Face { target: NONE, paint: NONE, drawn: false, opaque: false };

/// 🖊️ One segment being classified. A drawn segment bounds fill regions once any of it is visible; one that is not is
/// classified pulled nearer by twice the depth tie, so that only surfaces clearly in front of it hide it.
struct Traced {
    projected: ProjectedLine,
    points: [[f64; 3]; 2],
    target: u32,
    bounds: bool,
    drawn: bool,
    junction: bool,
    seen: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum PassStage {
    Faces,
    Caps,
    Rank,
    Edges,
    Crossings,
    Authored,
    Curves,
    Surfaces,
    Regions,
    Clean,
    Done,
}

pub(super) struct Pass {
    pub settings: Settings,
    pub stage: PassStage,
    cursor: usize,
    part: usize,
    faces: Vec<Face>,
    facing: Vec<f64>,
    provisional: BTreeMap<Paint, u32>,
    remap: Vec<u32>,
    pub paints: Vec<Paint>,
    occluders: Occluders,
    depths: [f64; 2],
    line: Option<Traced>,
    scan: Option<(OutlineScan, u32)>,
    curve: Option<(CurveSampling, u32)>,
    inserted: usize,
    planar: Regions,
    cleanup: Cleanup,
    pub regions: Vec<Region>,
    pub backings: Vec<Backing>,
    pub chains: Vec<Polyline>,
    /// 🍽️ The cut faces to draw, united before the pass starts.
    pub cuts: Vec<CutFace>,
    pub caps: Vec<CutPath>,
    pub hatches: Vec<CutPath>,
    hatching: VecDeque<(usize, Hatching)>,
}

impl Pass {
    pub(super) fn new(settings: Settings) -> Self {
        let dimensions = settings.view.dimensions;
        let cleanup = Cleanup::new(Options { healing_length: HEALING_LENGTH, minimum_extent: settings.fragment_extent, hidden: settings.styles[3].is_some() });
        Self {
            settings,
            stage: PassStage::Faces,
            cursor: 0,
            part: 0,
            faces: Vec::new(),
            facing: Vec::new(),
            provisional: BTreeMap::new(),
            remap: Vec::new(),
            paints: Vec::new(),
            occluders: Occluders::new(dimensions),
            depths: [f64::INFINITY, f64::NEG_INFINITY],
            line: None,
            scan: None,
            curve: None,
            inserted: 0,
            planar: Regions::new(dimensions),
            cleanup,
            regions: Vec::new(),
            backings: Vec::new(),
            chains: Vec::new(),
            cuts: Vec::new(),
            caps: Vec::new(),
            hatches: Vec::new(),
            hatching: VecDeque::new(),
        }
    }

    /// 📊️ Completed share of the current stage.
    pub(super) fn fraction(&self, model: &IconSvgModel, frame: &Frame) -> f64 {
        let total = match self.stage {
            PassStage::Faces | PassStage::Surfaces => frame.points.len(),
            PassStage::Edges => return (self.part as f64 + self.cursor as f64 / frame.parts.get(self.part).map_or(1, |part| part.topology.edges().max(1)) as f64) / frame.parts.len().max(1) as f64,
            PassStage::Crossings => frame.intersections.as_ref().map_or(0, Vec::len),
            PassStage::Authored => model.authored.len(),
            PassStage::Curves => model.curves.len(),
            PassStage::Caps => self.cuts.len(),
            PassStage::Regions => return self.planar.progress(),
            PassStage::Clean => return self.cleanup.progress(),
            PassStage::Rank | PassStage::Done => 0,
        };
        self.cursor as f64 / total.max(1) as f64
    }

    fn enter(&mut self, stage: PassStage) {
        self.stage = stage;
        self.cursor = 0;
    }

    /// 🪜️ One bounded unit of work, answering its cost.
    pub(super) fn step(&mut self, model: &IconSvgModel, frame: &Frame, quantum: usize) -> Result<usize, String> {
        if self.scan.is_some() || self.line.is_some() {
            self.classify()?;
            return Ok(LINE_UNITS);
        }
        if self.curve.is_some() {
            self.sample(frame.cut.as_deref())?;
            return Ok(LINE_UNITS);
        }
        let index = self.cursor;
        self.cursor += 1;
        match self.stage {
            PassStage::Faces => {
                if index == frame.points.len() {
                    self.enter(PassStage::Caps);
                } else {
                    self.face(model, frame, index);
                }
                Ok(FACE_UNITS)
            }
            PassStage::Caps => {
                if let Some((path, hatching)) = self.hatching.front_mut() {
                    let path = *path;
                    if hatching.step() {
                        let (_, hatching) = self.hatching.pop_front().expect("running hatch");
                        self.hatches[path].loops.extend(hatching.finish().into_iter().map(|segment| segment.to_vec()));
                    }
                    self.cursor = index;
                    return Ok(LINE_UNITS);
                }
                let Some(cut) = frame.cut.as_deref().filter(|_| index < self.cuts.len()) else {
                    self.enter(PassStage::Rank);
                    return Ok(1);
                };
                Ok(self.cap(cut, index))
            }
            PassStage::Rank => {
                if index == 0 {
                    self.remap = vec![0; self.provisional.len()];
                }
                match self.provisional.pop_first() {
                    Some((paint, provisional)) => {
                        self.remap[provisional as usize] = self.paints.len() as u32;
                        self.paints.push(paint);
                    }
                    None => {
                        for face in self.faces.iter_mut().filter(|face| face.paint != NONE) {
                            face.paint = self.remap[face.paint as usize];
                        }
                        let backed = |&(target, color, opacity): &Paint| (opacity >= 1000).then(|| BackingPaint { target, color: color.into_iter().fold(0, |value, channel| value * 256 + u32::from(channel)) });
                        self.planar.back(self.paints.iter().map(backed).collect(), self.settings.styles[2].is_none());
                        self.enter(PassStage::Edges);
                    }
                }
                Ok(1)
            }
            PassStage::Edges => {
                match frame.parts.get(self.part) {
                    None => self.enter(PassStage::Crossings),
                    Some(part) if index == part.topology.edges() => {
                        self.part += 1;
                        self.cursor = 0;
                    }
                    Some(part) => self.edge(model, frame, part, index),
                }
                Ok(EDGE_UNITS)
            }
            PassStage::Crossings => {
                match frame.intersections.as_ref().and_then(|crossings| crossings.get(index)) {
                    Some(crossing) => {
                        let [first, second] = crossing.triangles.map(|triangle| self.faces[triangle as usize]);
                        if first.target != NONE && second.target != NONE {
                            let points = crossing.points.map(|point| self.settings.view.clip(point));
                            let cut = self.settings.fill && (first.drawn || second.drawn);
                            let line = self.settings.intersection_lines && self.settings.lines();
                            if cut || line {
                                self.start(points, first.target, cut, line, true);
                            }
                        }
                    }
                    None => self.enter(PassStage::Authored),
                }
                Ok(EDGE_UNITS)
            }
            PassStage::Authored => {
                match model.authored.get(index) {
                    Some(&(points, layer)) => {
                        if let Some(route) = self.settings.layers.route(layer).filter(|_| self.settings.lines()) {
                            let pose = super::model::Pose::new(self.settings.view.model);
                            let points = points.map(|point| pose.apply(point).map(f64::from));
                            let kept = match frame.cut.as_ref() {
                                Some(cut) => cut.plane.clip_segment(cut.tolerance, points[0], points[1]),
                                None => Some(points),
                            };
                            if let Some(points) = kept {
                                self.start(points.map(|point| self.settings.view.clip(point)), route.target, false, true, false);
                            }
                        }
                    }
                    None => self.enter(PassStage::Curves),
                }
                Ok(EDGE_UNITS)
            }
            PassStage::Curves => {
                match model.curves.get(index) {
                    Some((edge, layer)) => {
                        if let Some(route) = self.settings.layers.route(*layer).filter(|_| self.settings.lines()) {
                            self.curve = Some((CurveSampling::new(edge), route.target));
                        }
                    }
                    None => self.enter(PassStage::Surfaces),
                }
                Ok(EDGE_UNITS)
            }
            PassStage::Surfaces => {
                if index == frame.points.len() {
                    self.enter(PassStage::Regions);
                } else if self.faces[index].paint != NONE {
                    self.surface(frame, index);
                }
                Ok(if self.settings.fill { EDGE_UNITS } else { 1 })
            }
            PassStage::Regions => {
                let cost = self.faces.len().clamp(1, quantum);
                if !self.settings.fill {
                    self.enter(PassStage::Clean);
                } else if let RegionStep::Finished(regions) = self.planar.step() {
                    self.backings = self.planar.take_backings();
                    self.regions = regions;
                    self.enter(PassStage::Clean);
                }
                Ok(cost)
            }
            PassStage::Clean => {
                match self.cleanup.step() {
                    Step::Pending => {}
                    Step::Polyline(chain) => self.chains.push(chain),
                    Step::Complete => self.enter(PassStage::Done),
                }
                Ok(self.inserted.clamp(1, quantum / 8))
            }
            PassStage::Done => Ok(quantum),
        }
    }

    fn face(&mut self, model: &IconSvgModel, frame: &Frame, index: usize) {
        let triangle = &model.triangles[frame.source(index)];
        let primitive = &model.primitives[triangle.primitive as usize];
        let surface = self.settings.shading.material.unwrap_or(primitive.surface);
        let Some(route) = self.settings.layers.route(primitive.layer).filter(|_| surface.opacity(triangle.tint) > 0.0) else {
            self.faces.push(UNSEEN);
            self.facing.push(f64::NAN);
            return;
        };
        let opacity = surface.opacity(triangle.tint) * route.opacity * primitive.opacity;
        let points = frame.points[index];
        let normal = frame.normal(index);
        let facing = self.settings.view.facing(points[0], normal);
        self.facing.push(facing);
        let mut face = Face { target: route.target, paint: NONE, drawn: false, opaque: opacity >= 1.0 };
        if facing > 0.0 || surface.double_sided && facing < 0.0 {
            let clip = points.map(|point| self.settings.view.clip_single(point));
            let polygon = clip_polygon_precise(&clip);
            if polygon.len() >= 3 {
                face.drawn = true;
                let projected: Vec<_> = polygon.iter().map(|&point| self.settings.view.screen(point)).collect();
                for point in &projected {
                    self.depths = [self.depths[0].min(point[2]), self.depths[1].max(point[2])];
                }
                if face.opaque && (self.settings.fill || self.settings.lines()) {
                    for corner in 1..projected.len() - 1 {
                        self.occluders.insert_precise([projected[0], projected[corner], projected[corner + 1]]);
                    }
                }
                if self.settings.fill {
                    let towards = if facing < 0.0 { normal.map(|value| -value) } else { normal };
                    let color = self.settings.shading.color(&surface, route.fill, triangle.tint, towards);
                    let paint = (route.target, color, (f64::from(opacity) * 1000.0).round() as u16);
                    let next = self.provisional.len() as u32;
                    face.paint = *self.provisional.entry(paint).or_insert(next);
                    if polygon.as_slice() != clip {
                        for corner in 0..projected.len() {
                            self.planar.add_boundary([projected[corner], projected[(corner + 1) % projected.len()]], false);
                        }
                    }
                }
            }
        }
        self.faces.push(face);
    }

    /// 🧢️ One cut face: its section lines, and for a viewer on the removed side its occluders, the boundaries of its
    /// areas, their paint and their hatch. Answers the cost.
    fn cap(&mut self, cut: &FrameCut, index: usize) -> usize {
        let CutFace { target, ink, opacity, ink_visible, ref members } = self.cuts[index];
        let Some(section) = self.settings.section.as_ref() else { return 1 };
        let bodies = || members.iter().map(|&body| &cut.bodies[body as usize]);
        let single = (!cut.united.contains_key(members)).then(|| &cut.bodies[members[0] as usize]);
        let whole = single.filter(|body| !body.loops.is_empty()).map(|body| &body.loops);
        let united = cut.united.get(members).map_or(&[][..], Vec::as_slice);
        let view = &self.settings.view;
        let mut cost = 1;
        if self.settings.styles[0].is_some() {
            let contours = united.iter().flatten().flat_map(|ring| (0..ring.len()).map(|at| [ring[at], ring[(at + 1) % ring.len()]]));
            let lines = single.into_iter().flat_map(|body| &body.lines).chain(bodies().filter(|_| single.is_none()).flat_map(|body| &body.open)).copied();
            for line in lines.chain(contours) {
                cost += 1;
                let Some(clipped) = clip_line_precise(line.map(|point| view.clip(point))) else { continue };
                let points = clipped.map(|point| {
                    let [x, y, _] = view.screen(point);
                    [x, y]
                });
                if self.cleanup.insert(points, Class::Section, target) {
                    self.inserted += 1;
                }
            }
        }
        if !section.seen || !ink_visible || whole.is_none() && united.is_empty() {
            return cost;
        }
        let projected = |points: &[[f64; 3]]| {
            let clip: Vec<_> = points.iter().map(|&point| view.clip(point)).collect();
            clip_polygon_precise(&clip).iter().map(|&point| view.screen(point)).collect::<Vec<_>>()
        };
        if opacity >= 1.0 && (self.settings.fill || self.settings.lines()) {
            let margin = 2.0 * ((self.depths[1] - self.depths[0]) * DEPTH_TIE).max(1e-12);
            for triangle in bodies().flat_map(|body| &body.triangles) {
                cost += 1;
                let polygon: Vec<_> = projected(triangle).into_iter().map(|[x, y, depth]| [x, y, depth - margin]).collect();
                for corner in 1..polygon.len().saturating_sub(1) {
                    self.occluders.insert_precise([polygon[0], polygon[corner], polygon[corner + 1]]);
                }
            }
        }
        let solid = section.hatch == IconRenderHatch::Solid;
        let angles: &[f64] = match section.hatch {
            IconRenderHatch::Lines => &[45.0],
            IconRenderHatch::Cross => &[45.0, 135.0],
            IconRenderHatch::None | IconRenderHatch::Solid => &[],
        };
        let hatch = (!angles.is_empty()).then(|| {
            self.hatches.iter().position(|hatch| hatch.target == target && hatch.color == ink).unwrap_or_else(|| {
                self.hatches.push(CutPath { target, color: ink, opacity: 1.0, loops: Vec::new() });
                self.hatches.len() - 1
            })
        });
        let (width, height) = (f64::from(view.dimensions.0) * 0.5, f64::from(view.dimensions.1) * 0.5);
        for area in whole.into_iter().chain(united) {
            let loops: Vec<Vec<[f64; 2]>> = area.iter().map(|ring| projected(ring).into_iter().map(|[x, y, _]| [x, y]).collect::<Vec<_>>()).filter(|ring| ring.len() > 2).collect();
            if self.settings.fill {
                for ring in &loops {
                    cost += ring.len();
                    for corner in 0..ring.len() {
                        let ([x, y], [u, v]) = (ring[corner], ring[(corner + 1) % ring.len()]);
                        self.planar.add_boundary([[x, y, 0.0], [u, v, 0.0]], true);
                    }
                }
            }
            let (mut loops, mut thin) = (loops, Vec::new());
            if let Some(path) = hatch {
                let mut thick = Vec::new();
                for (rings, mean) in pieces(&loops) {
                    cost += rings.len();
                    let piece = rings.into_iter().map(|ring| std::mem::take(&mut loops[ring]));
                    if mean < section.thin { thin.extend(piece) } else { thick.extend(piece) }
                }
                loops = thick;
                if !loops.is_empty() {
                    self.hatching.extend(angles.iter().map(|&angle| (path, Hatching::new(loops.clone(), section.spacing, angle, [-width, -height, width, height]))));
                }
            }
            if opacity > 0.0 && !thin.is_empty() {
                self.caps.push(CutPath { target, color: ink, opacity, loops: thin });
            }
            if opacity > 0.0 && !loops.is_empty() && (solid || section.surfaced) {
                self.caps.push(CutPath { target, color: if solid { ink } else { section.blank }, opacity, loops });
            }
        }
        cost
    }

    fn surface(&mut self, frame: &Frame, index: usize) {
        let face = self.faces[index];
        let polygon = clip_polygon_precise(&frame.points[index].map(|point| self.settings.view.clip_single(point)));
        let projected: Vec<_> = polygon.iter().map(|&point| self.settings.view.screen(point)).collect();
        for corner in 1..projected.len().saturating_sub(1) {
            let triangle = [projected[0], projected[corner], projected[corner + 1]];
            if face.opaque {
                self.planar.add_surface(triangle, face.paint);
            } else {
                self.planar.add_translucent(triangle, face.paint);
            }
        }
    }

    fn edge(&mut self, model: &IconSvgModel, frame: &Frame, part: &Part, edge: usize) {
        let topology = &part.topology;
        let total = topology.edge_faces(edge).len();
        let (mut live, mut drawn, mut paint, mut uniform) = (0, 0, NONE, true);
        let mut owner = (true, NONE);
        for index in topology.edge_faces(edge) {
            let face = self.faces[part.first + index as usize];
            if face.target == NONE {
                continue;
            }
            live += 1;
            owner = owner.min((!face.drawn, face.target));
            if face.drawn {
                uniform &= drawn == 0 || paint == face.paint;
                paint = face.paint;
                drawn += 1;
            }
        }
        if live == 0 {
            return;
        }
        let silhouette = topology.is_silhouette(edge, &self.facing[part.first..]);
        let cut = self.settings.fill && drawn > 0 && !(total == 2 && drawn == 2 && uniform && !silhouette);
        let along = frame.cut.as_ref().is_some_and(|cut| {
            topology.edge_faces(edge).all(|index| cut.crossed[part.first + index as usize]) && topology.points(edge).iter().all(|point| cut.plane.distance(point.map(f64::from)).abs() <= 4.0 * cut.tolerance)
        });
        let line = !along
            && self.settings.lines()
            && if model.curves.is_empty() {
                live == 1 || silhouette || topology.is_crease(edge, self.settings.crease_angle)
            } else {
                silhouette && live > 1 && !topology.is_crease(edge, self.settings.crease_angle)
            };
        if !cut && !line {
            return;
        }
        let points = topology.points(edge).map(|point| self.settings.view.clip_single(point));
        self.start(points, owner.1, cut, line, false);
    }

    fn start(&mut self, points: [[f64; 4]; 2], target: u32, bounds: bool, drawn: bool, junction: bool) {
        let Some(clipped) = clip_line_precise(points) else { return };
        let points = clipped.map(|point| self.settings.view.screen(point));
        if points[0][..2] != points[1][..2] && points.iter().flatten().all(|value| value.is_finite()) {
            let traced = if drawn { points } else { self.nearer(points) };
            self.line = Some(Traced { projected: self.occluders.line_precise(traced), points, target, bounds, drawn, junction, seen: false });
        }
    }

    fn nearer(&self, points: [[f64; 3]; 2]) -> [[f64; 3]; 2] {
        let margin = 2.0 * ((self.depths[1] - self.depths[0]) * DEPTH_TIE).max(1e-12);
        points.map(|[x, y, depth]| [x, y, depth - margin])
    }

    fn sample(&mut self, cut: Option<&FrameCut>) -> Result<(), String> {
        let Some((curve, target)) = self.curve.as_mut() else { return Ok(()) };
        let target = *target;
        let (segment, finished) = curve.step(&self.settings.view, cut)?;
        if finished {
            self.curve = None;
        }
        let view = &self.settings.view;
        let points = segment.and_then(|points| match cut {
            Some(cut) => {
                let [a, b] = points.map(|[x, y, z, w]| view.posed([x / w, y / w, z / w]));
                cut.plane.clip_segment(cut.tolerance, a, b).map(|points| points.map(|point| view.clip(point)))
            }
            None => Some(points.map(|point| transform_clip_coordinates(view.view_proj, point))),
        });
        if let Some(points) = points {
            self.start(points, target, false, true, false);
        }
        Ok(())
    }

    fn classify(&mut self) -> Result<(), String> {
        if let Some((scan, target)) = self.scan.as_mut() {
            let target = *target;
            match scan.next(&self.occluders) {
                OutlineStep::Pending => {}
                OutlineStep::Complete => self.scan = None,
                OutlineStep::Segment { points, outline } => self.keep(points, if outline { Class::Outline } else { Class::Visible }, target)?,
            }
            return Ok(());
        }
        let outline = self.settings.styles[1].is_some();
        let Some(line) = self.line.as_mut() else { return Ok(()) };
        let (target, drawn) = (line.target, line.drawn);
        match line.projected.next(&self.occluders) {
            LineStep::Pending => {}
            LineStep::Complete => {
                let (points, junction) = (line.points, line.junction);
                let recheck = drawn && line.bounds && !line.seen;
                if drawn && line.bounds && line.seen {
                    self.planar.add_boundary(points, junction);
                }
                self.line = None;
                if recheck {
                    let projected = self.occluders.line_precise(self.nearer(points));
                    self.line = Some(Traced { projected, points, target, bounds: true, drawn: false, junction, seen: false });
                }
            }
            LineStep::Segment { points, hidden } => {
                line.seen |= !hidden;
                if !drawn {
                    if !hidden {
                        let (whole, junction) = (line.points, line.junction);
                        self.planar.add_boundary(whole, junction);
                        self.line = None;
                    }
                } else if outline && !hidden {
                    self.scan = Some((self.occluders.outline(points), target));
                } else {
                    self.keep(points, if hidden { Class::Hidden } else { Class::Visible }, target)?;
                }
            }
        }
        Ok(())
    }

    fn keep(&mut self, points: [[f32; 3]; 2], class: Class, target: u32) -> Result<(), String> {
        if self.cleanup.insert(points.map(|[x, y, _]| [f64::from(x), f64::from(y)]), class, target) {
            self.inserted += 1;
            if self.inserted > SEGMENT_CAPACITY {
                return Err("icon SVG line assembly exceeded its candidate budget".into());
            }
        }
        Ok(())
    }

    /// 🧹️ Releases one bounded part of the pass; true once empty.
    pub(super) fn close_step(&mut self) -> bool {
        if let Some((scan, _)) = self.scan.as_mut() {
            if scan.close_step() {
                self.scan = None;
            }
            return false;
        }
        if let Some(line) = self.line.as_mut() {
            if line.projected.close_step() {
                self.line = None;
            }
            return false;
        }
        if let Some((curve, _)) = self.curve.as_mut() {
            if curve.close_step() {
                self.curve = None;
            }
            return false;
        }
        if !self.occluders.close_step() || !self.planar.close_step() || !self.cleanup.close_step() {
            return false;
        }
        macro_rules! release {
            ($($field:ident),*) => {$(
                if !self.$field.is_empty() {
                    self.$field.truncate(self.$field.len().saturating_sub(RELEASE));
                    return false;
                }
            )*};
        }
        release!(faces, facing, remap, paints, regions, backings, chains, cuts, caps, hatches);
        if self.hatching.pop_front().is_some() {
            return false;
        }
        self.provisional.pop_first().is_none()
    }
}
