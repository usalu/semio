//! 🌉️ FEM document region, material and load conversion into the neutral engine.

use crate::fem2d_engine::mesh_controls::{mesh_controls, SizeSourceInput};
use crate::fem2d_engine::solver_settings::plane_kind;
use crate::fem2d_engine::Fem2dError;
use semio_s_fem_elements2d::Tri6Lst;
use semio_s_fem_mesh::{ElementOrder, MeshControls, MeshOutcome, SingularityControls, SingularityMode, SizeSource};
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::{FemElementOrder, FemSingularityMode};
use semio_s_fem_elements2d::Bar2;
use semio_s_fem_elements2d::BeamEb2;
use semio_s_fem_elements2d::Tri3Cst;
use semio_s_fem_model::FemError;
use semio_s_fem_model::GroundSpring;
use semio_s_fem_model::PrescribedDisplacement;
use semio_s_fem_model::Support;
use semio_s_fem_model::ThermalStrain;
use semio_s_fem_model::Dof;
use semio_s_fem_static::Elements;
use semio_s_fem_model::MemberUdl;
use semio_s_fem_model::NodalLoad;
use semio_s_fem_model::Node;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshot;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemElement;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemLoad;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemRegion;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemSupport;
use std::collections::BTreeMap;
use std::collections::HashMap;

/// ⚖️ Gravitational acceleration (m/s²) used both by the document-bridge's own lumped self-weight
/// translation (`self_weight_nodal_loads`, feeding the frozen `fem2d_solve`) and as the `gravity`
/// argument to `semio_s_fem_analyses::solve_multi_case` (`fem2d_solve_all`).
pub(crate) const GRAVITY_G: f64 = 9.81;

/// 🌐️ One meshed `FemRegion` — resolved node ids (mesh point-index → doc/synthesized node id, ONE
/// per unique mesh point, matching `points`/`tris` index order), reused by `build_nodes_and_elements`'s
/// caller for area-load tributary-area and self-weight computation.
pub(crate) struct MeshedRegion {
    pub(crate) region_id: String,
    pub(crate) material_id: String,
    pub(crate) thickness: f64,
    pub(crate) node_ids: Vec<String>,
    pub(crate) points: Vec<[f64; 2]>,
    pub(crate) tris: Vec<[u32; 3]>,
    pub(crate) midside: Vec<[u32; 3]>,
}

impl MeshedRegion {
    /// 🔺️ The node indices and consistent area shares of one triangle: thirds on the corners, or on the midside nodes of a quadratic one.
    fn lumped(&self, tri: usize) -> [u32; 3] {
        self.midside.get(tri).copied().unwrap_or(self.tris[tri])
    }
}

/// 🧩️ `build_nodes_and_elements`'s resolved `(nodes, elements, meshed regions)` triple.
pub(crate) type ResolvedGeometry = (Vec<Node>, Vec<Elements>, Vec<MeshedRegion>);

/// 📐️ Unsigned area of triangle `(p0, p1, p2)` via the shoelace formula.
fn triangle_area(p0: [f64; 2], p1: [f64; 2], p2: [f64; 2]) -> f64 {
    (0.5 * ((p1[0] - p0[0]) * (p2[1] - p0[1]) - (p2[0] - p0[0]) * (p1[1] - p0[1]))).abs()
}

/// 📏️ Distance below which two points are one mesh vertex, in metres.
const MERGE_TOLERANCE: f64 = 1e-9;

/// 📏️ The parameter `s` of `point` along the segment from `a` to `b`, or `None` when the point is off the segment.
fn on_segment(point: [f64; 2], a: [f64; 2], b: [f64; 2]) -> Option<f64> {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let length = dx.hypot(dy);
    if length <= MERGE_TOLERANCE {
        return None;
    }
    let tolerance = MERGE_TOLERANCE * length.max(1.0);
    let along = ((point[0] - a[0]) * dx + (point[1] - a[1]) * dy) / length;
    let across = ((point[0] - a[0]) * dy - (point[1] - a[1]) * dx) / length;
    (across.abs() <= tolerance && along >= -tolerance && along <= length + tolerance).then(|| along / length)
}

fn coincide(a: [f64; 2], b: [f64; 2]) -> bool {
    (a[0] - b[0]).abs() < MERGE_TOLERANCE && (a[1] - b[1]).abs() < MERGE_TOLERANCE
}

fn node_position(doc: &Fem2dSnapshot, node_id: &str) -> Result<[f64; 2], Fem2dError> {
    doc.nodes.iter().find(|node| node.id.as_str() == node_id).map(|node| [node.x, node.y]).ok_or_else(|| Fem2dError::UnknownNodeId(node_id.to_string()))
}

/// 📌️ The segment a line support runs along (a region edge or between two nodes); `None` for a point support.
fn support_line(doc: &Fem2dSnapshot, support: &FemSupport) -> Result<Option<([f64; 2], [f64; 2])>, Fem2dError> {
    let edge = &support.edge;
    if !edge.region_id.is_empty() {
        let region = doc.regions.iter().find(|region| region.id == edge.region_id).ok_or_else(|| Fem2dError::UnknownRegionId(edge.region_id.clone()))?;
        return region.edges().nth(edge.index).map(Some).ok_or_else(|| Fem2dError::UnknownEdge { region_id: region.id.clone(), edge: edge.index });
    }
    if edge.end_node_id.is_empty() {
        return Ok(None);
    }
    Ok(Some((node_position(doc, &support.node_id)?, node_position(doc, &edge.end_node_id)?)))
}

/// 📌️ Makes `point` a vertex of the ring whose edge contains it.
fn anchor_ring(ring: &mut Vec<[f64; 2]>, point: [f64; 2]) {
    if ring.iter().any(|vertex| coincide(*vertex, point)) {
        return;
    }
    if let Some(at) = (0..ring.len()).find(|&at| on_segment(point, ring[at], ring[(at + 1) % ring.len()]).is_some()) {
        ring.insert(at + 1, point);
    }
}

/// 🎛️ The mesher controls of one region: the document's settings, the region's own size before the global one, and the support line ends and point loads as forced vertices.
pub(crate) fn region_mesh_controls(doc: &Fem2dSnapshot, region: &FemRegion) -> Result<MeshControls, Fem2dError> {
    let input = mesh_controls(&doc.to_reference());
    let point_loads: Vec<[f64; 2]> = doc
        .load_cases
        .iter()
        .flat_map(|case| &case.loads)
        .filter_map(|load| match load {
            FemLoad::Point { region_id, x, y, .. } if region_id == &region.id => Some([*x, *y]),
            _ => None,
        })
        .collect();
    let mut anchor_points = point_loads.clone();
    for support in &doc.supports {
        if let Some((start, end)) = support_line(doc, support)? {
            anchor_points.extend([start, end]);
        }
    }
    let defaults = MeshControls::default();
    let singularities = input.singularities;
    Ok(MeshControls {
        order: ElementOrder::Linear,
        size: if region.mesh_size > 0.0 { region.mesh_size } else { input.size.unwrap_or(defaults.size) },
        min_size: input.min_size,
        max_size: input.max_size,
        growth_rate: input.growth_rate,
        min_angle_deg: input.min_angle_deg,
        max_elements: input.max_elements,
        smoothing_iterations: input.smoothing_iterations,
        singularities: SingularityControls {
            mode: match singularities.mode {
                FemSingularityMode::Off => SingularityMode::Off,
                FemSingularityMode::Detect => SingularityMode::Detect,
                FemSingularityMode::Refine => SingularityMode::Refine,
            },
            corner_angle_deg: singularities.corner_angle_deg,
            size_ratio: singularities.size_ratio,
            radius: singularities.radius,
            point_loads: singularities.point_loads,
            point_supports: singularities.point_supports,
        },
        sources: input.sources.into_iter().map(|source| match source {
            SizeSourceInput::Point { at, size, radius } => SizeSource::Point { at, size, radius },
            SizeSourceInput::Segment { a, b, size, radius } => SizeSource::Segment { a, b, size, radius },
        }).collect(),
        load_points: input.load_points.into_iter().chain(point_loads).collect(),
        support_points: input.support_points,
        anchor_points,
    })
}

/// 🕸️ Meshes one region under [`region_mesh_controls`]; support line ends split the outline edges they lie on.
pub(crate) fn mesh_region(doc: &Fem2dSnapshot, region: &FemRegion) -> Result<MeshOutcome, Fem2dError> {
    let controls = region_mesh_controls(doc, region)?;
    let mut domain = semio_s_fem_mesh::PlanarDomain { outer: region.outline.clone(), holes: region.holes.clone() };
    for &anchor in &controls.anchor_points {
        anchor_ring(&mut domain.outer, anchor);
        domain.holes.iter_mut().for_each(|hole| anchor_ring(hole, anchor));
    }
    semio_s_fem_mesh::mesh_domain(&domain, &controls).map_err(|e| Fem2dError::MeshFailed { region_id: region.id.clone(), reason: e.to_string() })
}

/// 🔗️ Shared node/element resolution for `build_model` and `fem2d_solve_all`: base document
/// nodes/elements (`Bar2`/`BeamEb2`, `density: material.rho`) plus every `FemRegion` meshed into
/// `Tri3Cst` elements (plane-stress, `PlaneKind::Stress`, see [`mesh_region`]) — a region boundary point that coincides
/// (within `1e-9`, both x and y) with an existing document node reuses that node's id, so supports and
/// loads placed on that node reach the mesh; otherwise a node is synthesized once per unique mesh
/// point as `{region_id}_m{point_index}`.
pub(crate) fn build_nodes_and_elements(doc: &Fem2dSnapshot) -> Result<ResolvedGeometry, Fem2dError> {
    if doc.mesh.as_ref().is_some_and(|mesh| mesh.adaptive.enabled) {
        return Err(Fem2dError::AdaptiveUnsupported);
    }
    let node_exists = |id: &str| doc.nodes.iter().any(|n| n.id.as_str() == id);
    let mut nodes: Vec<Node> = doc.nodes.iter().map(|n| Node { id: n.id.as_str().to_owned(), pos: [n.x, n.y, 0.0] }).collect();

    let mut elements: Vec<Elements> = Vec::with_capacity(doc.elements.len());
    for element in &doc.elements {
        let (id, start, end, material_id, section_id) = match element {
            FemElement::Bar { id, start, end, material_id, section_id } => (id, start, end, material_id, section_id),
            FemElement::Beam { id, start, end, material_id, section_id } => (id, start, end, material_id, section_id),
        };
        if !node_exists(start) {
            return Err(Fem2dError::UnknownNodeId(start.clone()));
        }
        if !node_exists(end) {
            return Err(Fem2dError::UnknownNodeId(end.clone()));
        }
        let material = doc.materials.iter().find(|m| m.id.as_str() == material_id.as_str()).ok_or_else(|| Fem2dError::UnknownMaterialId(material_id.clone()))?;
        let section = doc.sections.iter().find(|s| &s.id == section_id).ok_or_else(|| Fem2dError::UnknownSectionId(section_id.clone()))?;
        match element {
            FemElement::Bar { .. } => {
                elements.push(Bar2 { id: id.clone(), start: start.clone(), end: end.clone(), e: material.e, area: section.area, density: material.rho }.into());
            }
            FemElement::Beam { .. } => {
                elements.push(BeamEb2 { id: id.clone(), start: start.clone(), end: end.clone(), e: material.e, area: section.area, iy: section.iy, density: material.rho }.into());
            }
        }
    }

    let mut meshed_regions = Vec::with_capacity(doc.regions.len());
    for region in &doc.regions {
        let outcome = mesh_region(doc, region)?;
        let quadratic = doc.mesh.as_ref().is_some_and(|mesh| mesh.order == FemElementOrder::Quadratic);
        let (points, tris, midside): (Vec<[f64; 2]>, Vec<[u32; 3]>, Vec<[u32; 3]>) = if quadratic {
            let promoted = semio_s_fem_mesh::to_quadratic(&outcome.mesh);
            (promoted.points, promoted.tris6.iter().map(|t| [t[0], t[1], t[2]]).collect(), promoted.tris6.iter().map(|t| [t[3], t[4], t[5]]).collect())
        } else {
            (outcome.mesh.points, outcome.mesh.tris, Vec::new())
        };
        let kind = plane_kind(doc);
        let material = doc.materials.iter().find(|m| m.id.as_str() == region.material_id.as_str()).ok_or_else(|| Fem2dError::UnknownMaterialId(region.material_id.clone()))?;

        let mut node_ids = Vec::with_capacity(points.len());
        for (point_index, p) in points.iter().enumerate() {
            let id = match doc.nodes.iter().find(|n| (n.x - p[0]).abs() < 1e-9 && (n.y - p[1]).abs() < 1e-9) {
                Some(n) => n.id.as_str().to_owned(),
                None => {
                    let synthetic_id = format!("{}_m{}", region.id, point_index);
                    nodes.push(Node { id: synthetic_id.clone(), pos: [p[0], p[1], 0.0] });
                    synthetic_id
                }
            };
            node_ids.push(id);
        }

        for (tri_index, tri) in tris.iter().enumerate() {
            let (id, node) = (format!("{}_t{}", region.id, tri_index), |at: u32| node_ids[at as usize].clone());
            elements.push(match midside.get(tri_index) {
                None => Tri3Cst { id, nodes: tri.map(node), e: material.e, nu: material.nu, thickness: region.thickness, kind, density: material.rho }.into(),
                Some(mid) => Tri6Lst { id, nodes: [tri[0], tri[1], tri[2], mid[0], mid[1], mid[2]].map(node), e: material.e, nu: material.nu, thickness: region.thickness, kind, density: material.rho }.into(),
            });
        }

        meshed_regions.push(MeshedRegion { region_id: region.id.clone(), material_id: region.material_id.clone(), thickness: region.thickness, node_ids, points, tris, midside });
    }

    Ok((nodes, elements, meshed_regions))
}

/// 📤️ Lumped self-weight nodal loads (downward, global `-Y`) — `ρ·A·L` split evenly at a bar/beam's
/// two end nodes, `ρ·thickness·triangleArea` split evenly at each region triangle's 3 nodes, summed
/// per node. A simple document-bridge translation feeding ONLY the frozen `fem2d_solve`/`build_model`
/// path (which has no native self-weight concept) — `fem2d_solve_all` never calls this helper, since it
/// gets self-weight natively through `crate::analyses`' own `element.mass()`-based pipeline for
/// EVERY massed element (`Bar2`/`BeamEb2` and now `Tri3Cst` regions too), so the two paths never overlap.
pub(crate) fn self_weight_nodal_loads(doc: &Fem2dSnapshot, regions: &[MeshedRegion]) -> Vec<NodalLoad> {
    let mut totals: HashMap<String, f64> = HashMap::new();

    for element in &doc.elements {
        let (start, end, material_id, section_id) = match element {
            FemElement::Bar { start, end, material_id, section_id, .. } => (start, end, material_id, section_id),
            FemElement::Beam { start, end, material_id, section_id, .. } => (start, end, material_id, section_id),
        };
        let (Some(material), Some(section), Some(n0), Some(n1)) =
            (doc.materials.iter().find(|m| m.id.as_str() == material_id.as_str()), doc.sections.iter().find(|s| &s.id == section_id), doc.nodes.iter().find(|n| n.id.as_str() == start.as_str()), doc.nodes.iter().find(|n| n.id.as_str() == end.as_str()))
        else {
            continue;
        };
        let length = ((n1.x - n0.x).powi(2) + (n1.y - n0.y).powi(2)).sqrt();
        let weight = material.rho * section.area * length * GRAVITY_G;
        *totals.entry(start.clone()).or_insert(0.0) += weight / 2.0;
        *totals.entry(end.clone()).or_insert(0.0) += weight / 2.0;
    }

    for region in regions {
        let Some(material) = doc.materials.iter().find(|m| m.id.as_str() == region.material_id.as_str()) else { continue };
        for (index, tri) in region.tris.iter().enumerate() {
            let area = triangle_area(region.points[tri[0] as usize], region.points[tri[1] as usize], region.points[tri[2] as usize]);
            let weight = material.rho * region.thickness * area * GRAVITY_G;
            for idx in region.lumped(index) {
                *totals.entry(region.node_ids[idx as usize].clone()).or_insert(0.0) += weight / 3.0;
            }
        }
    }

    totals.into_iter().map(|(node_id, weight)| NodalLoad { node_id, dof: Dof::Ty, value: -weight }).collect()
}

/// 🌬️ Converts a `FemLoad::Area` (uniform pressure, Pa) into per-node global `-Y` nodal loads —
/// `pressure * tributaryArea` at each region node, where tributary area is `(1/3)` of the summed area
/// of every triangle touching that node.
pub(crate) fn area_load_nodal_loads(region: &MeshedRegion, pressure: f64) -> Vec<NodalLoad> {
    let mut tributary: HashMap<String, f64> = HashMap::new();
    for (index, tri) in region.tris.iter().enumerate() {
        let area = triangle_area(region.points[tri[0] as usize], region.points[tri[1] as usize], region.points[tri[2] as usize]);
        for idx in region.lumped(index) {
            *tributary.entry(region.node_ids[idx as usize].clone()).or_insert(0.0) += area / 3.0;
        }
    }
    tributary.into_iter().map(|(node_id, trib)| NodalLoad { node_id, dof: Dof::Ty, value: -pressure * trib }).collect()
}

/// 🧩️ Nodes, elements (ground springs included), meshed regions and restraints of one document.
pub(crate) type SupportedGeometry = (Vec<Node>, Vec<Elements>, Vec<MeshedRegion>, Vec<Support>);

/// 🧵️ The mesh edges of `region` lying on the segment, each as its two corner ids with its length and midside node.
fn edges_on_segment(region: &MeshedRegion, start: [f64; 2], end: [f64; 2]) -> BTreeMap<(String, String), (f64, Option<String>)> {
    let mut edges = BTreeMap::new();
    for (index, tri) in region.tris.iter().enumerate() {
        for side in 0..3 {
            let (a, b) = (tri[side] as usize, tri[(side + 1) % 3] as usize);
            let (from, to) = (region.points[a], region.points[b]);
            if on_segment(from, start, end).is_none() || on_segment(to, start, end).is_none() {
                continue;
            }
            let (first, second) = (region.node_ids[a].clone(), region.node_ids[b].clone());
            let key = if first < second { (first, second) } else { (second, first) };
            let middle = region.midside.get(index).map(|mid| region.node_ids[mid[side] as usize].clone());
            edges.insert(key, ((to[0] - from[0]).hypot(to[1] - from[1]), middle));
        }
    }
    edges
}

/// 📌️ Lowers every support: restraints on the node or on every mesh node of its line, and ground springs whose stiffness
/// per length is lumped to the nodes by the length each one carries. A line must follow mesh edges over its whole length.
pub(crate) fn resolve_geometry(doc: &Fem2dSnapshot) -> Result<SupportedGeometry, Fem2dError> {
    let (nodes, mut elements, regions) = build_nodes_and_elements(doc)?;
    let mut supports = Vec::with_capacity(doc.supports.len());
    for support in &doc.supports {
        let fixed: Vec<Dof> = support.fixed.iter().map(|dof| (*dof).into()).collect();
        let springs = support.spring.stiffnesses();
        let Some((start, end)) = support_line(doc, support)? else {
            for (suffix, dof, stiffness) in springs {
                if stiffness > 0.0 {
                    elements.push(Elements::GroundSpring(GroundSpring::new(format!("{}_k{suffix}", support.id), support.node_id.clone(), dof.into(), stiffness)));
                }
            }
            supports.push(Support { node_id: support.node_id.clone(), fixed });
            continue;
        };
        let length = (end[0] - start[0]).hypot(end[1] - start[1]);
        let covering: Vec<BTreeMap<(String, String), (f64, Option<String>)>> = regions
            .iter()
            .filter(|region| support.edge.region_id.is_empty() || region.region_id == support.edge.region_id)
            .map(|region| edges_on_segment(region, start, end))
            .filter(|edges| !edges.is_empty())
            .collect();
        let complete = covering.iter().filter(|edges| edges.values().map(|(piece, _)| piece).sum::<f64>() >= length * (1.0 - 1e-6)).count();
        if complete == 0 {
            return Err(Fem2dError::UnmeshedSupportLine { support_id: support.id.clone() });
        }
        let mut tributary: BTreeMap<&str, f64> = BTreeMap::new();
        for ((first, second), (piece, middle)) in covering.iter().flatten() {
            let share = piece / complete as f64;
            let corner = if middle.is_some() { share / 6.0 } else { share / 2.0 };
            *tributary.entry(first).or_insert(0.0) += corner;
            *tributary.entry(second).or_insert(0.0) += corner;
            if let Some(middle) = middle {
                *tributary.entry(middle).or_insert(0.0) += share * 2.0 / 3.0;
            }
        }
        for (node_id, share) in tributary {
            for (suffix, dof, stiffness) in springs {
                if stiffness > 0.0 {
                    elements.push(Elements::GroundSpring(GroundSpring::new(format!("{}_k{suffix}_{node_id}", support.id), node_id.to_string(), dof.into(), stiffness * share)));
                }
            }
            if !fixed.is_empty() {
                supports.push(Support { node_id: node_id.to_string(), fixed: fixed.clone() });
            }
        }
    }
    Ok((nodes, elements, regions, supports))
}

/// 🏋️ Resolved loads shared by static, multi-case and prestress analyses.
pub(crate) struct TranslatedLoads {
    pub(crate) nodal_loads: Vec<NodalLoad>,
    pub(crate) member_loads: Vec<(String, MemberUdl)>,
    pub(crate) thermal: Vec<ThermalStrain>,
    pub(crate) prescribed: Vec<PrescribedDisplacement>,
}

/// 🌬️ Consistent nodal loads of a traction varying linearly along one region edge.
fn edge_nodal_loads(region: &MeshedRegion, (start, end): ([f64; 2], [f64; 2]), first: [f64; 2], last: [f64; 2]) -> Vec<NodalLoad> {
    let traction = |point: [f64; 2]| on_segment(point, start, end).map(|s| [first[0] + s * (last[0] - first[0]), first[1] + s * (last[1] - first[1])]);
    let mut loads = Vec::new();
    for (index, tri) in region.tris.iter().enumerate() {
        let local: Vec<usize> = tri.iter().chain(region.midside.get(index).into_iter().flatten()).map(|&at| at as usize).collect();
        let positions: Vec<[f64; 3]> = local.iter().map(|&at| [region.points[at][0], region.points[at][1], 0.0]).collect();
        for side in 0..3 {
            let (a, b) = (side, (side + 1) % 3);
            let (Some(from), Some(to)) = (traction(region.points[local[a]]), traction(region.points[local[b]])) else { continue };
            let consistent = if local.len() == 3 { Tri3Cst::edge_load(&positions, side, from, to) } else { Tri6Lst::edge_load(&positions, side, from, to) };
            let Some(consistent) = consistent else { continue };
            for (slot, &at) in local.iter().enumerate() {
                for (axis, dof) in [Dof::Tx, Dof::Ty].into_iter().enumerate() {
                    let value = consistent.get(2 * slot + axis);
                    if value != 0.0 {
                        loads.push(NodalLoad { node_id: region.node_ids[at].clone(), dof, value });
                    }
                }
            }
        }
    }
    loads
}

/// 🛂️ Lowers authored loads onto the complete resolved mesh, rejecting dangling and outside targets.
pub(crate) fn translate_loads(doc: &Fem2dSnapshot, loads: &[FemLoad], regions: &[MeshedRegion]) -> Result<TranslatedLoads, Fem2dError> {
    let meshed = |region_id: &str| regions.iter().find(|region| region.region_id == region_id).ok_or_else(|| Fem2dError::UnknownRegionId(region_id.to_string()));
    let alpha = |material_id: &str| doc.materials.iter().find(|material| material.id.as_str() == material_id).map(|material| material.alpha).ok_or_else(|| Fem2dError::UnknownMaterialId(material_id.to_string()));
    let mut translated = TranslatedLoads { nodal_loads: Vec::new(), member_loads: Vec::new(), thermal: Vec::new(), prescribed: Vec::new() };
    for load in loads {
        match load {
            FemLoad::Nodal { node_id, dof, value, .. } => translated.nodal_loads.push(NodalLoad { node_id: node_id.clone(), dof: (*dof).into(), value: *value }),
            FemLoad::MemberUdl { element_id, wx, wy, .. } => translated.member_loads.push((element_id.clone(), MemberUdl { wx: *wx, wy: *wy, wz: 0.0 })),
            FemLoad::Area { region_id, pressure, .. } => translated.nodal_loads.extend(area_load_nodal_loads(meshed(region_id)?, *pressure)),
            FemLoad::Edge { region_id, edge, fx0, fy0, fx1, fy1, .. } => {
                let mesh = meshed(region_id)?;
                let segment = doc.regions.iter().find(|region| &region.id == region_id).and_then(|region| region.edges().nth(*edge)).ok_or_else(|| Fem2dError::UnknownEdge { region_id: region_id.clone(), edge: *edge })?;
                translated.nodal_loads.extend(edge_nodal_loads(mesh, segment, [*fx0, *fy0], [*fx1, *fy1]));
            }
            FemLoad::Point { id, region_id, x, y, fx, fy } => {
                let mesh = meshed(region_id)?;
                let at = mesh.points.iter().position(|point| coincide(*point, [*x, *y])).ok_or_else(|| Fem2dError::PointOutsideRegion { load_id: id.clone() })?;
                translated.nodal_loads.extend([(Dof::Tx, *fx), (Dof::Ty, *fy)].map(|(dof, value)| NodalLoad { node_id: mesh.node_ids[at].clone(), dof, value }));
            }
            FemLoad::Thermal { region_id, delta_t, .. } => {
                let mesh = meshed(region_id)?;
                let strain = alpha(&mesh.material_id)? * delta_t;
                translated.thermal.extend((0..mesh.tris.len()).map(|tri| ThermalStrain { element_id: format!("{region_id}_t{tri}"), strain }));
            }
            FemLoad::MemberThermal { element_id, delta_t, .. } => {
                let material_id = doc
                    .elements
                    .iter()
                    .find_map(|element| match element {
                        FemElement::Bar { id, material_id, .. } | FemElement::Beam { id, material_id, .. } => (id == element_id).then_some(material_id),
                    })
                    .ok_or_else(|| Fem2dError::Fem(FemError::UnknownElement(element_id.clone())))?;
                translated.thermal.push(ThermalStrain { element_id: element_id.clone(), strain: alpha(material_id)? * delta_t });
            }
            FemLoad::Prescribed { node_id, dof, value, .. } => translated.prescribed.push(PrescribedDisplacement { node_id: node_id.clone(), dof: (*dof).into(), value: *value }),
        }
    }
    Ok(translated)
}
