//! 🎨️ Fillet and chamfer of picked solid edges: the picks resolved to exact kernel edges, what they allow before anything
//! is built, and the commit. Every corner of a blend moves in proportion to its size, so one analysis per pick serves every
//! later pointer move without the kernel.
//! @see [`super::perform`]

use super::construct::{own_frame, own_place};
use super::operands::Element;
use super::results::{local_results, shape_bounds, CreatedObject};
use super::scene::{add, dot, norm, operand_kind, rotate, scale, CommitScene, OperandKind, Point};
use super::{vec3_json, CommitRefusal, RefusalReason};
use semio_framework_3d_brep_engine::{BlendReason, BlendShape, Brep, BrepKernel, BrepOperation, EdgeBlendPoint, EdgeBlendRefusal, GeometryHandle};
use semio_framework_value::DslValue;
use semio_s_artifact_cad_cad_interaction_spec::EdgeBlendShape;
use semio_s_artifact_cad_cad_model::geometry::CadObject;
use semio_ui_locale::{Locale, Terminology};

/// 📏️ How level two in-face directions may be and still count as equally level.
const LEVEL: f64 = 1e-9;

/// 🎨️ What the picked edges of one solid allow.
#[derive(Clone, Debug, PartialEq)]
pub struct EdgeBlend {
    pub object: String,
    pub count: usize,
    pub length: f64,
    pub outward: usize,
    pub largest: f64,
    grip: EdgeBlendPoint,
    lines: Vec<Vec<EdgeBlendPoint>>,
}

/// 🚫️ A refused pick: the solid it is about, once one is known, and why.
#[derive(Clone, Debug, PartialEq)]
pub struct RefusedBlend {
    pub object: Option<String>,
    pub refusal: CommitRefusal,
}

impl EdgeBlend {
    /// 〰️ The new edges a blend of `size` creates, none for a size these edges do not allow.
    pub fn outline(&self, size: f64) -> Option<Vec<Vec<Point>>> {
        (size > 0.0 && size <= self.largest).then(|| self.lines.iter().map(|line| line.iter().map(|point| add(point.at, scale(point.rate, size))).collect()).collect())
    }
}

/// 🔑️ The key an analysis is remembered under: the shape and the picks in any order.
pub fn blend_key(ids: &[String], shape: EdgeBlendShape) -> String {
    let mut sorted: Vec<&str> = ids.iter().map(String::as_str).collect();
    sorted.sort_unstable();
    format!("{shape:?}\n{}", sorted.join("\n"))
}

fn kernel_shape(shape: EdgeBlendShape) -> BlendShape {
    match shape {
        EdgeBlendShape::Fillet => BlendShape::Fillet,
        EdgeBlendShape::Chamfer => BlendShape::Chamfer,
    }
}

fn refusal(reason: BlendReason) -> RefusalReason {
    match reason {
        BlendReason::NoEdges => RefusalReason::NoEdges,
        BlendReason::EdgeGone => RefusalReason::EdgeGone,
        BlendReason::EdgeCurved => RefusalReason::EdgeCurved,
        BlendReason::FaceCurved => RefusalReason::FaceCurved,
        BlendReason::FacesFlat => RefusalReason::FacesFlat,
        BlendReason::CornerMixed => RefusalReason::CornerMixed,
        BlendReason::CornerUnequal => RefusalReason::CornerUnequal,
        BlendReason::CornerSkewed => RefusalReason::CornerSkewed,
        BlendReason::CornerCrowded => RefusalReason::CornerCrowded,
        BlendReason::HoleRim => RefusalReason::EdgeHoleRim,
    }
}

/// 🧊️ Whether `id` is a picked edge or face of a solid.
fn on_solid(scene: &CommitScene, id: &str) -> bool {
    scene.component(id).is_some_and(|component| component.element != Element::Vertex && operand_kind(component.object) == OperandKind::Solid)
}

/// 🎯️ Whether every operand is an edge or face of a solid, so that a corner tool blends the solid and not two curves.
pub fn blends_solid(scene: &CommitScene, ids: &[String]) -> bool {
    !ids.is_empty() && ids.iter().all(|id| on_solid(scene, id))
}

/// 🧊️ The picks in the kernel: the owner, its solid and the exact edges, the ones around a picked face included, each once;
/// `last` are the positions of the edges the last pick stands for.
struct Picked<'a> {
    owner: &'a CadObject,
    solid: GeometryHandle,
    edges: Vec<GeometryHandle>,
    last: Vec<usize>,
}

fn picked<'a>(scene: &'a CommitScene, kernel: &mut Brep, ids: &[String]) -> Result<Picked<'a>, RefusedBlend> {
    let bare = |refusal: CommitRefusal| RefusedBlend { object: None, refusal };
    if ids.is_empty() {
        return Err(bare(RefusalReason::NoEdges.into()));
    }
    let mut owner: Option<&CadObject> = None;
    let mut lines: Vec<(Vec<Point>, bool)> = Vec::new();
    for id in ids {
        let component = scene.component(id).filter(|component| component.element != Element::Vertex && operand_kind(component.object) == OperandKind::Solid).ok_or_else(|| bare(RefusalReason::PickSolidEdges.into()))?;
        if owner.is_some_and(|owner| owner.id != component.object.id) {
            return Err(bare(RefusalReason::EdgesOneSolid.into()));
        }
        owner = Some(component.object);
        let around = component.element == Element::Face;
        lines.push((if around { component.outline().ok_or_else(|| bare(RefusalReason::PickSolidEdges.into()))? } else { component.polyline() }, around));
    }
    let owner = owner.ok_or_else(|| bare(RefusalReason::NoEdges.into()))?;
    let about = |refusal: CommitRefusal| RefusedBlend { object: Some(owner.id.clone()), refusal };
    let solid = scene.solid_operands(kernel, std::slice::from_ref(&owner.id)).map_err(about)?.into_iter().next().ok_or_else(|| about(RefusalReason::NoKernelSolid.of(&owner.id)))?;
    let mut edges: Vec<GeometryHandle> = Vec::new();
    let mut last: Vec<usize> = Vec::new();
    for (line, around) in &lines {
        let found = if *around { kernel.edges_around_sync(&solid, line) } else { kernel.drawn_edge_sync(&solid, line).map(Vec::from_iter) }.map_err(|error| about(error.into()))?;
        if found.is_empty() {
            return Err(about(RefusalReason::EdgeGone.into()));
        }
        last.clear();
        for edge in found {
            last.push(edges.iter().position(|held| *held == edge).unwrap_or(edges.len()));
            if !edges.contains(&edge) {
                edges.push(edge);
            }
        }
    }
    let edges = kernel.tangent_chain_sync(&solid, &edges).map_err(|error| about(error.into()))?;
    Ok(Picked { owner, solid, edges, last })
}

/// 🫳️ How grip candidates are ranked, the same for every runtime: by x, then y, then z in micrometres, whatever a model
/// numbers them.
fn rank(point: Point) -> [i64; 3] {
    point.map(|axis| (axis * 1e6).round() as i64)
}

/// 🧭️ What a blend of the picks `ids` allows, or why they cannot be blended.
pub fn analyse(scene: &CommitScene, ids: &[String], shape: EdgeBlendShape) -> Result<EdgeBlend, RefusedBlend> {
    let mut kernel = Brep::new();
    let picked = picked(scene, &mut kernel, ids)?;
    let analysis = kernel.edge_blend_sync(&picked.solid, &picked.edges, kernel_shape(shape)).map_err(|EdgeBlendRefusal { reason, .. }| RefusedBlend { object: Some(picked.owner.id.clone()), refusal: refusal(reason).into() })?;
    let held = picked.last.iter().filter_map(|at| analysis.grips.get(*at)).max_by_key(|grips| rank(grips[0].at));
    let [first, second] = *held.ok_or_else(|| RefusedBlend { object: Some(picked.owner.id.clone()), refusal: RefusalReason::NoEdges.into() })?;
    let level = |point: &EdgeBlendPoint| scale(point.rate, 1.0 / norm(point.rate).max(f64::MIN_POSITIVE));
    let (one, other) = (level(&first), level(&second));
    let apart = other[2].abs() - one[2].abs();
    let grip = if apart < -LEVEL || (apart.abs() <= LEVEL && rank(other) > rank(one)) { second } else { first };
    Ok(EdgeBlend { object: picked.owner.id.clone(), count: picked.edges.len(), length: analysis.length, outward: analysis.outward, largest: analysis.largest, grip, lines: analysis.lines })
}

/// 🏷️ The record `scene.edgeBlend` assigns.
pub fn record(ids: &[String], analysis: &Result<EdgeBlend, RefusedBlend>) -> DslValue {
    let edges = ("edges".to_string(), DslValue::Array(ids.iter().map(|id| DslValue::String(id.clone())).collect()));
    match analysis {
        Ok(blend) => {
            let per_size = norm(blend.grip.rate);
            let grip = DslValue::object([("origin".to_string(), vec3_json(blend.grip.at)), ("direction".to_string(), vec3_json(scale(blend.grip.rate, 1.0 / per_size.max(f64::MIN_POSITIVE)))), ("perSize".to_string(), DslValue::float(per_size))]);
            DslValue::object([
                ("object".to_string(), DslValue::String(blend.object.clone())),
                edges,
                ("count".to_string(), DslValue::uint(blend.count as u64)),
                ("length".to_string(), DslValue::float(blend.length)),
                ("outward".to_string(), DslValue::uint(blend.outward as u64)),
                ("inward".to_string(), DslValue::uint((blend.count - blend.outward) as u64)),
                ("largest".to_string(), DslValue::float(blend.largest)),
                ("grip".to_string(), grip),
            ])
        }
        Err(refused) => {
            let text = |locale| DslValue::String(refused.refusal.text(Terminology::Native, locale));
            DslValue::object([
                ("object".to_string(), refused.object.clone().map_or(DslValue::Null, DslValue::String)),
                edges,
                ("refused".to_string(), DslValue::String(refused.refusal.reason.code().into())),
                ("reason".to_string(), DslValue::object([("en".to_string(), text(Locale::En)), ("de".to_string(), text(Locale::De))])),
            ])
        }
    }
}

/// 🎨️ A solid whose picked edges are being rounded or cut: the object it stands for and its volume before.
pub struct Blended {
    pub owner: CadObject,
    pub volume: f64,
}

/// 🎨️ Checks the picks and the size, and answers the kernel operation that blends them.
pub fn begin(kernel: &mut Brep, scene: &CommitScene, ids: &[String], size: Option<f64>, shape: EdgeBlendShape) -> Result<(Blended, BrepOperation), CommitRefusal> {
    let size = size.filter(|size| size.is_finite() && *size > 0.0).ok_or(RefusalReason::CornerSize)?;
    let Picked { owner, solid, edges, .. } = picked(scene, kernel, ids).map_err(|refused| refused.refusal)?;
    let allowed = kernel.edge_blend_sync(&solid, &edges, kernel_shape(shape)).map_err(|refused| CommitRefusal::from(refusal(refused.reason)))?;
    if size > allowed.largest {
        return Err(RefusalReason::RadiusTooLarge.of(format!("{:.3}", (allowed.largest * 1000.0 + 1e-6).floor() / 1000.0)));
    }
    let volume = kernel.volume(&solid)?;
    let operation = match shape {
        EdgeBlendShape::Fillet => BrepOperation::FilletEdges { shape: solid, edges, radius: size, tangent_chain: false, radii: Vec::new() },
        EdgeBlendShape::Chamfer => BrepOperation::ChamferEdges { shape: solid, edges, distance: size, tangent_chain: false },
    };
    Ok((Blended { owner: owner.clone(), volume }, operation))
}

/// 🎨️ The blended solid standing where its object stood, under the object's own id.
pub fn settle(kernel: &mut Brep, blended: &Blended, solid: &GeometryHandle, next_id: &impl Fn(&str) -> String) -> Result<Vec<CreatedObject>, CommitRefusal> {
    let owner = &blended.owner;
    let mut body = own_frame(kernel, owner, solid)?;
    let (low, high) = shape_bounds(kernel, &body)?;
    let boxed = !matches!(semio_s_artifact_cad_cad_inferences::typology_mesh_kind(&owner.typology), "cylinder" | "sphere");
    let shift = if boxed && dot(low, low) > 1e-12 { low } else { [0.0; 3] };
    if shift != [0.0; 3] {
        body = kernel.translate(&body, scale(shift, -1.0))?;
    }
    let mut created = local_results(kernel, &[body], &owner.typology, &owner.label, next_id)?;
    let orientation = owner.orientation.unwrap_or([0.0, 0.0, 0.0, 1.0]);
    let extent = std::array::from_fn(|axis| high[axis] - low[axis]);
    created.iter_mut().for_each(|created| own_place(owner, add(owner.origin, rotate(orientation, shift)), Some(extent), created));
    Ok(created)
}
