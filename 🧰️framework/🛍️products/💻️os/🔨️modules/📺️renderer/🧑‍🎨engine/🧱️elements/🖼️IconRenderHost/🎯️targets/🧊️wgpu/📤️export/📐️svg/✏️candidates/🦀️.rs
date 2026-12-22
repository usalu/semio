//! ✏️ One camera's pass over a frame: facet paint and occluders, line candidates with their visibility, and the planar kernels.

use std::collections::BTreeMap;

use semio_renderer_projected_linework::{
    cleanup::{Class, Cleanup, Options, Polyline, Step},
    frustum::{clip_line_precise, clip_polygon_precise},
    regions::{Region, RegionStep, Regions},
    visibility::{LineStep, Occluders, OutlineScan, OutlineStep, ProjectedLine},
};

use super::brep_lines::CurveSampling;
use super::layers::LayerTable;
use super::model::{Frame, IconSvgModel};
use super::output::{LineStyle, Paint};
use super::paint::Shading;
use super::view::DrawingView;

const HEALING_LENGTH: f64 = 0.5;
const MINIMUM_LENGTH: f64 = 0.25;
const SEGMENT_CAPACITY: usize = super::SVG_OUTPUT_CAPACITY / 64;
const NONE: u32 = u32::MAX;
const RELEASE: usize = 4096;

/// 🪙️ Work units of one facet, one edge and one bounded visibility or output slice.
const FACE_UNITS: usize = 8;
const EDGE_UNITS: usize = 4;
const LINE_UNITS: usize = 16;

/// ⚙️ What one request asks of a pass.
pub(super) struct Settings {
    pub view: DrawingView,
    pub shading: Shading,
    pub layers: LayerTable,
    pub fill: bool,
    pub crease_angle: f64,
    pub intersection_lines: bool,
    pub styles: [Option<LineStyle>; 3],
    pub line_easing: f64,
}

impl Settings {
    pub(super) fn lines(&self) -> bool {
        self.styles.iter().any(Option::is_some)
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

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum PassStage {
    Faces,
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
    faces: Vec<Face>,
    facing: Vec<f64>,
    provisional: BTreeMap<Paint, u32>,
    remap: Vec<u32>,
    pub paints: Vec<Paint>,
    occluders: Occluders,
    line: Option<(ProjectedLine, u32)>,
    scan: Option<(OutlineScan, u32)>,
    curve: Option<(CurveSampling, u32)>,
    inserted: usize,
    planar: Regions,
    cleanup: Cleanup,
    pub regions: Vec<Region>,
    pub chains: Vec<Polyline>,
}

impl Pass {
    pub(super) fn new(settings: Settings) -> Self {
        let dimensions = settings.view.dimensions;
        Self {
            settings,
            stage: PassStage::Faces,
            cursor: 0,
            faces: Vec::new(),
            facing: Vec::new(),
            provisional: BTreeMap::new(),
            remap: Vec::new(),
            paints: Vec::new(),
            occluders: Occluders::new(dimensions),
            line: None,
            scan: None,
            curve: None,
            inserted: 0,
            planar: Regions::new(dimensions),
            cleanup: Cleanup::new(Options { healing_length: HEALING_LENGTH, minimum_length: MINIMUM_LENGTH }),
            regions: Vec::new(),
            chains: Vec::new(),
        }
    }

    /// 📊️ Completed share of the current stage.
    pub(super) fn fraction(&self, model: &IconSvgModel, frame: &Frame) -> f64 {
        let total = match self.stage {
            PassStage::Faces | PassStage::Surfaces => frame.points.len(),
            PassStage::Edges => frame.topology.edges(),
            PassStage::Crossings => frame.intersections.as_ref().map_or(0, Vec::len),
            PassStage::Authored => model.authored.len(),
            PassStage::Curves => model.curves.len(),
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
            self.sample()?;
            return Ok(LINE_UNITS);
        }
        let index = self.cursor;
        self.cursor += 1;
        match self.stage {
            PassStage::Faces => {
                if index == frame.points.len() {
                    self.enter(PassStage::Rank);
                } else {
                    self.face(model, frame, index);
                }
                Ok(FACE_UNITS)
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
                        self.enter(PassStage::Edges);
                    }
                }
                Ok(1)
            }
            PassStage::Edges => {
                if index == frame.topology.edges() {
                    self.enter(PassStage::Crossings);
                } else {
                    self.edge(model, frame, index);
                }
                Ok(EDGE_UNITS)
            }
            PassStage::Crossings => {
                match frame.intersections.as_ref().and_then(|crossings| crossings.get(index)) {
                    Some(crossing) => {
                        let [first, second] = crossing.triangles.map(|triangle| self.faces[triangle as usize]);
                        if first.target != NONE && second.target != NONE {
                            let points = crossing.points.map(|point| self.settings.view.clip(point));
                            if self.settings.fill && (first.drawn || second.drawn) {
                                self.boundary(points);
                            }
                            if self.settings.intersection_lines && self.settings.lines() {
                                self.start(points, first.target);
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
                            let points = points.map(|point| self.settings.view.clip_single(pose.apply(point)));
                            self.start(points, route.target);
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
        let triangle = &model.triangles[index];
        let primitive = &model.primitives[triangle.primitive as usize];
        let surface = self.settings.shading.material.unwrap_or(primitive.surface);
        let opacity = surface.opacity(triangle.tint);
        let Some(route) = self.settings.layers.route(primitive.layer).filter(|_| opacity > 0.0) else {
            self.faces.push(UNSEEN);
            self.facing.push(f64::NAN);
            return;
        };
        let points = frame.points[index];
        let normal = frame.topology.normal(index);
        let facing = self.settings.view.facing(points[0], normal);
        self.facing.push(facing);
        let mut face = Face { target: route.target, paint: NONE, drawn: false, opaque: opacity >= 1.0 };
        if facing > 0.0 || surface.double_sided && facing < 0.0 {
            let clip = points.map(|point| self.settings.view.clip_single(point));
            let polygon = clip_polygon_precise(&clip);
            if polygon.len() >= 3 {
                face.drawn = true;
                let projected: Vec<_> = polygon.iter().map(|&point| self.settings.view.screen(point)).collect();
                if face.opaque && self.settings.lines() {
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
                            self.planar.add_boundary([projected[corner], projected[(corner + 1) % projected.len()]]);
                        }
                    }
                }
            }
        }
        self.faces.push(face);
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

    fn edge(&mut self, model: &IconSvgModel, frame: &Frame, edge: usize) {
        let topology = &frame.topology;
        let total = topology.edge_faces(edge).len();
        let (mut live, mut drawn, mut paint, mut uniform) = (0, 0, NONE, true);
        let mut owner = (true, NONE);
        for index in topology.edge_faces(edge) {
            let face = self.faces[index as usize];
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
        let silhouette = topology.is_silhouette(edge, &self.facing);
        let cut = self.settings.fill && drawn > 0 && !(total == 2 && drawn == 2 && uniform && !silhouette);
        let line = self.settings.lines()
            && if model.curves.is_empty() {
                live == 1 || silhouette || topology.is_crease(edge, self.settings.crease_angle)
            } else {
                silhouette && live > 1 && !topology.is_crease(edge, self.settings.crease_angle)
            };
        if !cut && !line {
            return;
        }
        let points = topology.points(edge).map(|point| self.settings.view.clip_single(point));
        if cut {
            self.boundary(points);
        }
        if line {
            self.start(points, owner.1);
        }
    }

    fn boundary(&mut self, points: [[f64; 4]; 2]) {
        if let Some(clipped) = clip_line_precise(points) {
            self.planar.add_boundary(clipped.map(|point| self.settings.view.screen(point)));
        }
    }

    fn start(&mut self, points: [[f64; 4]; 2], target: u32) {
        let Some(clipped) = clip_line_precise(points) else { return };
        let points = clipped.map(|point| self.settings.view.screen(point));
        if points[0][..2] != points[1][..2] && points.iter().flatten().all(|value| value.is_finite()) {
            self.line = Some((self.occluders.line_precise(points), target));
        }
    }

    fn sample(&mut self) -> Result<(), String> {
        let Some((curve, target)) = self.curve.as_mut() else { return Ok(()) };
        let target = *target;
        let (segment, finished) = curve.step(&self.settings.view)?;
        if finished {
            self.curve = None;
        }
        if let Some(points) = segment {
            self.start(points, target);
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
        let outline = self.settings.styles[0].is_some();
        let Some((line, target)) = self.line.as_mut() else { return Ok(()) };
        let target = *target;
        match line.next(&self.occluders) {
            LineStep::Pending => {}
            LineStep::Complete => self.line = None,
            LineStep::Segment { points, hidden: false } if outline => self.scan = Some((self.occluders.outline(points), target)),
            LineStep::Segment { points, hidden } => self.keep(points, if hidden { Class::Hidden } else { Class::Visible }, target)?,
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
        if let Some((line, _)) = self.line.as_mut() {
            if line.close_step() {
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
        release!(faces, facing, remap, paints, regions, chains);
        self.provisional.pop_first().is_none()
    }
}
