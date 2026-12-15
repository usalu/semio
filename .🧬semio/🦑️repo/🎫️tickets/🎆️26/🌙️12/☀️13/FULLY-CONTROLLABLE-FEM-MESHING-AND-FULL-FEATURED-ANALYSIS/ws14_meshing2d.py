import sys,os
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
from ws14_edit import edit
p="✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/⚙️engine/◻️2d/🕸️meshing/🦀️.rs"
edit(p,[
("""use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemSingularityMode;
""","""use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemSingularityMode;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemSupportTarget;
use semio_s_fem_model::Support;
"""),
("""    let support_points = unique(doc.supports.iter().filter_map(|support| position(&support.node_id)));
    let anchor_points = unique(doc.nodes.iter().map(|node| [node.x, node.y]).chain(load_points.iter().copied()));""","""    let support_points = unique(doc.supports.iter().filter_map(|support| match support.target() {
        FemSupportTarget::Node(id) => position(id),
        _ => None,
    }));
    let edge_support_points = doc.supports.iter().flat_map(|support| -> Vec<[f64; 2]> {
        match support.target() {
            FemSupportTarget::Node(_) => Vec::new(),
            FemSupportTarget::RegionEdge { region_id, index } if region_id == region.id => edges.get(index).map(|(a, b)| vec![*a, *b]).unwrap_or_default(),
            FemSupportTarget::RegionEdge { .. } => Vec::new(),
            FemSupportTarget::Segment { start, end } => [start, end].into_iter().filter_map(position).collect(),
        }
    });
    let anchor_points = unique(doc.nodes.iter().map(|node| [node.x, node.y]).chain(load_points.iter().copied()).chain(edge_support_points));"""),
("""    for support in &doc.supports {
        if !node_exists(&support.node_id) {
            return Err(Fem2dError::UnknownNodeId(support.node_id.clone()));
        }
""","""    for support in doc.supports.iter().filter(|support| matches!(support.target(), FemSupportTarget::Node(_))) {
        if !node_exists(&support.node_id) {
            return Err(Fem2dError::UnknownNodeId(support.node_id.clone()));
        }
"""),
("""/// 📤️ Lumped self-weight nodal loads""","""/// 📏️ The nodes of one support line with the length each one carries: the mesh edges of a region that lie on `a → b`, every edge once (`seen` holds the corner pairs already counted, so an interface between two regions or a segment through a region counts once), a linear edge giving half its length to each end and a quadratic edge its Simpson shares `1/6`, `4/6`, `1/6` to the corners and the midside node.
fn lump_edges(region: &MeshedRegion, a: [f64; 2], b: [f64; 2], seen: &mut std::collections::HashSet<(String, String)>, lumps: &mut std::collections::BTreeMap<String, f64>) {
    for index in 0..region.tris.len() {
        let corners = region.tris[index];
        for (edge, [first, second]) in semio_s_fem_elements2d::TRI3_EDGES.into_iter().enumerate() {
            let (p, q) = (region.points[corners[first] as usize], region.points[corners[second] as usize]);
            if segment_parameter(a, b, p).is_none() || segment_parameter(a, b, q).is_none() {
                continue;
            }
            let (first_id, second_id) = (&region.node_ids[corners[first] as usize], &region.node_ids[corners[second] as usize]);
            if first_id == second_id {
                continue;
            }
            let key = if first_id < second_id { (first_id.clone(), second_id.clone()) } else { (second_id.clone(), first_id.clone()) };
            if !seen.insert(key) {
                continue;
            }
            let length = (q[0] - p[0]).hypot(q[1] - p[1]);
            if let Some(nodes) = region.tris6.get(index) {
                let middle = &region.node_ids[nodes[3 + edge] as usize];
                *lumps.entry(first_id.clone()).or_default() += length / 6.0;
                *lumps.entry(second_id.clone()).or_default() += length / 6.0;
                *lumps.entry(middle.clone()).or_default() += 4.0 * length / 6.0;
            } else {
                *lumps.entry(first_id.clone()).or_default() += length / 2.0;
                *lumps.entry(second_id.clone()).or_default() += length / 2.0;
            }
        }
    }
}

/// 📏️ The nodes of the document that lie on the segment `a → b`, ordered along it, each with half the distance to its neighbours: the fallback of a support segment that no mesh edge follows (a chain of members without a region).
fn chain_lumps(doc: &Fem2dSnapshot, a: [f64; 2], b: [f64; 2]) -> std::collections::BTreeMap<String, f64> {
    let mut chain: Vec<(f64, &str)> = doc.nodes.iter().filter_map(|node| segment_parameter(a, b, [node.x, node.y]).map(|t| (t, node.id.as_str()))).collect();
    chain.sort_by(|left, right| left.0.total_cmp(&right.0));
    let length = (b[0] - a[0]).hypot(b[1] - a[1]);
    let mut lumps = std::collections::BTreeMap::new();
    for pair in chain.windows(2) {
        let share = (pair[1].0 - pair[0].0) * length / 2.0;
        *lumps.entry(pair[0].1.to_string()).or_default() += share;
        *lumps.entry(pair[1].1.to_string()).or_default() += share;
    }
    for (_, id) in &chain {
        lumps.entry((*id).to_string()).or_default();
    }
    lumps
}

/// 🔒️ The supports of the model: the point supports as authored plus, for every support on a region edge or a segment, one restraint per mesh node lying on the line (corner and midside nodes alike, merged per node) and the distributed spring as one ground spring per node and DOF carrying `k` times the length the node represents (the consistent lumping of the mesh edges). The edge springs are pushed onto `elements`.
pub(crate) fn resolve_supports(doc: &Fem2dSnapshot, regions: &[MeshedRegion], elements: &mut Vec<Elements>) -> Result<Vec<Support>, Fem2dError> {
    let mut supports = Vec::with_capacity(doc.supports.len());
    let mut restrained: std::collections::BTreeMap<String, Vec<Dof>> = std::collections::BTreeMap::new();
    let position = |id: &str| doc.nodes.iter().find(|node| node.id.as_str() == id).map(|node| [node.x, node.y]).ok_or_else(|| Fem2dError::UnknownNodeId(id.to_string()));
    for support in &doc.supports {
        let lumps = match support.target() {
            FemSupportTarget::Node(_) => {
                supports.push(Support { node_id: support.node_id.clone(), fixed: support.fixed.iter().map(|dof| (*dof).into()).collect() });
                continue;
            }
            FemSupportTarget::RegionEdge { region_id, index } => {
                let document_region = doc.regions.iter().find(|candidate| candidate.id == region_id).ok_or_else(|| Fem2dError::UnknownRegionId(region_id.to_string()))?;
                let (a, b) = *region_edges(document_region).get(index).ok_or_else(|| Fem2dError::UnknownEdge { region_id: region_id.to_string(), edge: index })?;
                let mut lumps = std::collections::BTreeMap::new();
                if let Some(region) = regions.iter().find(|region| region.region_id == region_id) {
                    lump_edges(region, a, b, &mut std::collections::HashSet::new(), &mut lumps);
                }
                if lumps.is_empty() {
                    return Err(Fem2dError::UnknownEdge { region_id: region_id.to_string(), edge: index });
                }
                lumps
            }
            FemSupportTarget::Segment { start, end } => {
                let (a, b) = (position(start)?, position(end)?);
                let mut lumps = std::collections::BTreeMap::new();
                let mut seen = std::collections::HashSet::new();
                for region in regions {
                    lump_edges(region, a, b, &mut seen, &mut lumps);
                }
                if lumps.is_empty() {
                    lumps = chain_lumps(doc, a, b);
                }
                lumps
            }
        };
        for (node_id, length) in &lumps {
            let slot = restrained.entry(node_id.clone()).or_default();
            for dof in support.fixed.iter().map(|dof| Dof::from(*dof)) {
                if !slot.contains(&dof) {
                    slot.push(dof);
                }
            }
            for (suffix, dof, stiffness) in [("tx", Dof::Tx, support.spring.tx), ("ty", Dof::Ty, support.spring.ty)] {
                if stiffness > 0.0 && *length > 0.0 {
                    elements.push(GroundSpring::new(format!("{}_k{suffix}_{node_id}", support.id), node_id.clone(), dof, stiffness * length).into());
                }
            }
        }
    }
    supports.extend(restrained.into_iter().filter(|(_, fixed)| !fixed.is_empty()).map(|(node_id, fixed)| Support { node_id, fixed }));
    Ok(supports)
}

/// 📤️ Lumped self-weight nodal loads"""),
])
