//! 🧮️ Places retained source models in one shared local frame, one item at a time.

use std::collections::{HashMap, VecDeque};
use semio_renderer_projected_linework::brep::{Curve, Edge};
use crate::request::{icon_render_assembly_bounds, icon_render_transform_model, icon_render_validate_sources};
use super::{IconSvgAssembly, IconSvgAssemblyPart};
use super::super::model::{IconSvgModel, Pose, Primitive, Triangle};

#[cfg(not(target_arch = "wasm32"))]
#[path = "🪙️funded.rs"]
mod funded;
#[cfg(not(target_arch = "wasm32"))]
pub use funded::IconSvgFundedAssemblyMerge;

struct Part {
    matrix: [[f64; 4]; 4],
    reflected: bool,
    tolerance: f64,
    source: u16,
    primitive_base: u32,
    primitive_count: usize,
    layers: std::vec::IntoIter<String>,
    layer_map: Vec<u16>,
    nodes: HashMap<u16, u16>,
    primitives: std::vec::IntoIter<Primitive>,
    triangles: std::vec::IntoIter<Triangle>,
    #[cfg(not(target_arch = "wasm32"))]
    funded_triangles: Option<super::super::model::triangles::FundedTriangles>,
    #[cfg(not(target_arch = "wasm32"))]
    funded_count: usize,
    #[cfg(not(target_arch = "wasm32"))]
    funded_cursor: usize,
    authored: std::vec::IntoIter<([[f32; 3]; 2], u16)>,
    curves: std::vec::IntoIter<(Edge, u16)>,
}

pub(super) struct AssemblyMerge {
    pending: VecDeque<IconSvgAssemblyPart>,
    current: Option<Part>,
    model: IconSvgModel,
    layers: HashMap<String, u16>,
    layer_keys: Vec<String>,
    next_node: u32,
    completed: usize,
    total: usize,
    #[cfg(not(target_arch = "wasm32"))]
    funded: bool,
}

impl AssemblyMerge {
    pub(super) fn validate(assembly: &IconSvgAssembly) -> Result<Option<([f64; 3], [f64; 3])>, &'static str> {
        icon_render_validate_sources(assembly.sources.iter().map(|part| &part.source))?;
        #[cfg(not(target_arch = "wasm32"))]
        if assembly.sources.iter().any(|part| part.model.funded_triangles.is_some()) { return Err("icon SVG funded triangle merge is not yet supported") }
        #[cfg(not(target_arch = "wasm32"))]
        if assembly.sources.iter().any(|part| !part.model.source_triangle_ranges.is_empty()) { return Err("icon SVG assembly needs freshly extracted source models") }
        if assembly.sources.iter().any(|part| part.model.frame.is_some() || part.model.section.is_some() || !part.model.sources.is_empty() || part.model.origin.is_some()) {
            return Err("icon SVG assembly needs freshly extracted source models");
        }
        icon_render_assembly_bounds(assembly.sources.iter().map(|part| (part.source.transform, part.model.bounds)))
    }

    pub(super) fn new(assembly: IconSvgAssembly, bounds: Option<([f64; 3], [f64; 3])>) -> Result<Self, (String, IconSvgAssembly)> {
        let origin = bounds.map(|(low, high)| std::array::from_fn(|axis| low[axis] + (high[axis] - low[axis]) * 0.5)).unwrap_or([0.0; 3]);
        if !origin.iter().all(|value| value.is_finite()) { return Err(("icon SVG assembly origin was not finite".into(), assembly)) }
        let local = bounds.map(|(low, high)| (std::array::from_fn(|axis| (low[axis] - origin[axis]) as f32), std::array::from_fn(|axis| (high[axis] - origin[axis]) as f32))).unwrap_or(([0.0; 3], [0.0; 3]));
        if local.0.iter().chain(&local.1).any(|value| !value.is_finite()) { return Err(("icon SVG assembly bounds were too large".into(), assembly)) }
        let total = assembly.sources.iter().fold(1_usize, |sum, part| sum.saturating_add(2).saturating_add(part.model.layers.len().saturating_mul(2)).saturating_add(part.model.primitives.len()).saturating_add(part.model.triangle_count()).saturating_add(part.model.authored.len()).saturating_add(part.model.curves.len()));
        let model = IconSvgModel { origin: Some(origin), bounds: local, ..Default::default() };
        Ok(Self { pending: assembly.sources.into(), current: None, model, layers: HashMap::new(), layer_keys: Vec::new(), next_node: 0, completed: 0, total,
            #[cfg(not(target_arch = "wasm32"))] funded: false })
    }

    fn point(matrix: [[f64; 4]; 4], origin: [f64; 3], point: [f64; 3], direction: bool) -> [f64; 3] {
        std::array::from_fn(|row| (0..3).map(|column| matrix[column][row] * point[column]).sum::<f64>() + if direction { 0.0 } else { matrix[3][row] - origin[row] })
    }

    fn mesh_point(part: &Part, origin: [f64; 3], point: [f32; 3]) -> Result<[f32; 3], String> {
        let exact = Self::point(part.matrix, origin, point.map(f64::from), false);
        let rounded = exact.map(|value| value as f32);
        if (0..3).any(|axis| !rounded[axis].is_finite() || (f64::from(rounded[axis]) - exact[axis]).abs() > part.tolerance) {
            return Err("icon SVG assembly exceeds shared-frame precision".into());
        }
        Ok(rounded)
    }

    fn curve_point(part: &Part, origin: [f64; 3], point: [f64; 3], direction: bool) -> Result<[f64; 3], String> {
        let [x, y, z] = Self::point(part.matrix, origin, [point[0], -point[2], point[1]], direction);
        let result = [x, z, -y];
        if result.iter().any(|value| !value.is_finite()) { return Err("icon SVG assembly curve was not finite".into()) }
        Ok(result)
    }

    fn place_curve(part: &Part, origin: [f64; 3], edge: &mut Edge) -> Result<(), String> {
        match &mut edge.curve.curve {
            Curve::Line { origin: point, direction } => { *point = Self::curve_point(part, origin, *point, false)?; *direction = Self::curve_point(part, origin, *direction, true)?; }
            Curve::Ellipse { center, major_axis, minor_axis } => { *center = Self::curve_point(part, origin, *center, false)?; *major_axis = Self::curve_point(part, origin, *major_axis, true)?; *minor_axis = Self::curve_point(part, origin, *minor_axis, true)?; }
            Curve::Nurbs { control_points, .. } => for point in control_points { *point = Self::curve_point(part, origin, *point, false)?; },
        }
        Ok(())
    }

    pub(super) fn progress(&self) -> f64 { self.completed as f64 / self.total.max(1) as f64 }

    pub(super) fn step(&mut self) -> Result<bool, String> {
        #[cfg(not(target_arch = "wasm32"))]
        if self.funded { return Err("icon SVG merge requires triangle authority".into()) }
        self.step_inner()
    }

    fn step_inner(&mut self) -> Result<bool, String> {
        self.completed = self.completed.saturating_add(1);
        if self.current.is_none() {
            let Some(part) = self.pending.front() else {
                if let Some(name) = self.layer_keys.pop() { self.layers.remove(&name); return Ok(false) }
                return Ok(true);
            };
            let source = u16::try_from(self.model.sources.len()).map_err(|_| "icon SVG source capacity exceeded")?;
            let matrix = icon_render_transform_model(part.source.transform).cols.map(|column| column.map(f64::from));
            if matrix.iter().flatten().any(|value| !value.is_finite()) { return Err("icon SVG source matrix was not finite".into()) }
            let reflected = Pose::new(matrix).reflected;
            let bounds = icon_render_assembly_bounds([(part.source.transform, part.model.bounds)]).map_err(str::to_owned)?.expect("one source bounds");
            let extent = (0..3).map(|axis| bounds.1[axis] - bounds.0[axis]).fold(0.0_f64, f64::max);
            let primitive_base = u32::try_from(self.model.primitives.len()).map_err(|_| "icon SVG primitive capacity exceeded")?;
            let primitive_count = part.model.primitives.len();
            let mut part = self.pending.pop_front().expect("current source");
            #[cfg(not(target_arch = "wasm32"))]
            let funded_triangles = part.model.funded_triangles.take();
            #[cfg(not(target_arch = "wasm32"))]
            let funded_count = funded_triangles.as_ref().map_or(0, |triangles| triangles.len());
            self.model.sources.push(part.source);
            #[cfg(not(target_arch = "wasm32"))]
            if self.funded { let start = self.model.triangle_count(); self.model.source_triangle_ranges.push(start..start); }
            self.current = Some(Part { matrix, reflected, tolerance: (extent * 1e-6).max(1e-6), source, primitive_base, primitive_count, layers: part.model.layers.into_iter(), layer_map: Vec::new(), nodes: HashMap::new(), primitives: part.model.primitives.into_iter(), triangles: part.model.triangles.into_iter(),
                #[cfg(not(target_arch = "wasm32"))] funded_triangles,
                #[cfg(not(target_arch = "wasm32"))] funded_count,
                #[cfg(not(target_arch = "wasm32"))] funded_cursor: 0,
                authored: part.model.authored.into_iter(), curves: part.model.curves.into_iter() });
            #[cfg(not(target_arch = "wasm32"))]
            if self.funded { return Ok(false) }
        }
        let part = self.current.as_mut().expect("current source");
        if let Some(name) = part.layers.next() {
            let layer = if let Some(&known) = self.layers.get(&name) { known } else {
                let layer = u16::try_from(self.model.layers.len()).map_err(|_| "icon SVG layer capacity exceeded")?;
                self.model.layers.push(name.clone()); self.layer_keys.push(name.clone()); self.layers.insert(name, layer); layer
            };
            part.layer_map.push(layer);
            return Ok(false);
        }
        if let Some(mut primitive) = part.primitives.next() {
            primitive.layer = *part.layer_map.get(primitive.layer as usize).ok_or("icon SVG source layer was missing")?;
            primitive.node = if let Some(&known) = part.nodes.get(&primitive.node) { known } else {
                let node = u16::try_from(self.next_node).map_err(|_| "icon SVG node capacity exceeded")?;
                self.next_node += 1; part.nodes.insert(primitive.node, node); node
            };
            primitive.source = Some(part.source);
            primitive.opacity *= self.model.sources[part.source as usize].opacity.unwrap_or(1.0) as f32;
            self.model.primitives.push(primitive);
            return Ok(false);
        }
        let origin = self.model.origin.expect("assembly origin");
        #[cfg(not(target_arch = "wasm32"))]
        if part.funded_triangles.is_some() { return Err("icon SVG funded triangle transfer requires authority".into()) }
        if let Some(mut triangle) = part.triangles.next() {
            if triangle.primitive as usize >= part.primitive_count { return Err("icon SVG source primitive was missing".into()) }
            triangle.primitive = part.primitive_base.checked_add(triangle.primitive).ok_or("icon SVG primitive capacity exceeded")?;
            triangle.points = [Self::mesh_point(part, origin, triangle.points[0])?, Self::mesh_point(part, origin, triangle.points[1])?, Self::mesh_point(part, origin, triangle.points[2])?];
            if part.reflected { triangle.points.swap(1, 2); }
            self.model.triangles.push(triangle);
            return Ok(false);
        }
        if let Some((points, layer)) = part.authored.next() {
            let layer = *part.layer_map.get(layer as usize).ok_or("icon SVG source edge layer was missing")?;
            self.model.authored.push(([Self::mesh_point(part, origin, points[0])?, Self::mesh_point(part, origin, points[1])?], layer));
            return Ok(false);
        }
        if let Some((mut edge, layer)) = part.curves.next() {
            let layer = *part.layer_map.get(layer as usize).ok_or("icon SVG source curve layer was missing")?;
            Self::place_curve(part, origin, &mut edge)?;
            let id = &self.model.sources[part.source as usize].id;
            edge.id = format!("{}:{}{}", id.len(), id, edge.id);
            self.model.curves.push((edge, layer));
            return Ok(false);
        }
        self.current = None;
        Ok(false)
    }

    pub(super) fn take_model(&mut self) -> Option<IconSvgModel> {
        (self.current.is_none() && self.pending.is_empty()).then(|| std::mem::take(&mut self.model))
    }

    pub(super) fn close_step(&mut self) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        if self.funded { return false }
        self.close_inner()
    }

    fn close_inner(&mut self) -> bool {
        if let Some(part) = self.current.as_mut() {
            for _ in 0..256 {
                if part.layers.next().is_some() || part.primitives.next().is_some() || part.triangles.next().is_some() || part.authored.next().is_some() || part.curves.next().is_some() { continue }
                self.current = None; break;
            }
            return false;
        }
        if let Some(part) = self.pending.front_mut() {
            if part.model.close_step() { self.pending.pop_front(); }
            return false;
        }
        if !self.model.close_step() { return false }
        if let Some(name) = self.layer_keys.pop() { self.layers.remove(&name); return false }
        true
    }
}
