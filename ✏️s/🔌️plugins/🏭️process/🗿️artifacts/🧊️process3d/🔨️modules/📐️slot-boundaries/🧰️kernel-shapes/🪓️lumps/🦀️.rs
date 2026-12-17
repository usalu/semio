//! 🪓️ Process3D copy of the lump splitter. Splits a solid into its edge-connected lumps, each a NEW solid with its own copied faces and the void shells it encloses.

use semio_framework_3d_brep_validation::is_point_edge;
use std::collections::BTreeMap;
use semio_framework_3d_brep_representation::arena::{ArenaId,FaceId};
use semio_framework_3d_brep_construction::euler::{add_shell, add_solid};
use semio_framework_3d_brep_construction::transform::FaceCopier;
use semio_framework_3d_brep_queries::classification::point_in_solid;
use semio_framework_3d_brep_queries::mass_properties::{solid_center_of_mass, solid_volume};
use semio_framework_3d_brep_representation::arena::{ShellId, SolidId};
use semio_framework_3d_brep_representation::contract::PointClassification;
use semio_framework_3d_brep_representation::error::KernelError;
use semio_framework_3d_brep_representation::topology::history::OpRecorder;
use semio_framework_3d_brep_representation::topology::Body;

/// 📏️ Centre-of-mass distance below which two lumps tie on an axis and the next axis decides.
pub const LUMP_ORDER_TOLERANCE: f64 = 1e-6;

/// 🪓️ The lumps of `solid` as new solids ordered by centre of mass (x, y, z within [`LUMP_ORDER_TOLERANCE`]) and then volume; `solid` itself stays untouched.
///
/// 🔗️ [Connected component](https://en.wikipedia.org/wiki/Component_(graph_theory))
pub fn split_into_lumps(body: &mut Body, solid: SolidId, rec: &mut OpRecorder) -> Result<Vec<SolidId>, KernelError> {
    let data = body.solids.get(solid).cloned().ok_or_else(|| KernelError::MissingEntity(format!("solid {solid}")))?;
    let mut copy = |body: &mut Body, shell: ShellId| -> Result<Vec<ShellId>, KernelError> {
        let mut shells = Vec::new();
        for lump in connected_lumps(body, &body.shell_faces(shell)) {
            let mut copier = FaceCopier::default();
            for face in lump {
                copier.copy(body, face, rec)?;
            }
            shells.push(add_shell(body, copier.faces().to_vec(), rec));
        }
        Ok(shells)
    };
    let outers = copy(body, data.outer)?;
    let mut voids = Vec::new();
    for &shell in &data.inners {
        voids.extend(copy(body, shell)?);
    }
    let solids: Vec<SolidId> = outers.into_iter().map(|outer| add_solid(body, outer, Vec::new(), rec)).collect();
    let hulls: Vec<f64> = solids.iter().map(|&id| solid_volume(body, id, 1e-6)).collect::<Result<_, _>>()?;
    for void in voids {
        let probe = body.shell_faces(void).into_iter().flat_map(|face| body.face_coedges(face)).find_map(|coedge| body.coedges.get(coedge).and_then(|c| body.edges.get(c.edge)).and_then(|edge| body.vertices.get(edge.v0)).map(|vertex| vertex.position)).ok_or_else(|| KernelError::MissingEntity("void shell vertex".into()))?;
        let mut host: Option<usize> = None;
        for (index, &id) in solids.iter().enumerate() {
            if matches!(point_in_solid(body, id, probe, 1e-6), Ok(PointClassification::Inside)) && host.is_none_or(|known| hulls[index] < hulls[known]) {
                host = Some(index);
            }
        }
        let host = host.ok_or_else(|| KernelError::MissingEntity("lump enclosing a void shell".into()))?;
        body.solids.get_mut(solids[host]).expect("live solid").inners.push(void);
    }
    let mut measured = Vec::new();
    for &id in &solids {
        let volume = solid_volume(body, id, 1e-6)?;
        let centre = solid_center_of_mass(body, id, 1e-4)?;
        measured.push((id, [centre.x, centre.y, centre.z], volume));
    }
    measured.sort_by(|a, b| {
        for axis in 0..3 {
            if (a.1[axis] - b.1[axis]).abs() > LUMP_ORDER_TOLERANCE {
                return a.1[axis].total_cmp(&b.1[axis]);
            }
        }
        a.2.total_cmp(&b.2)
    });
    Ok(measured.into_iter().map(|(id, _, _)| id).collect())
}

/// 🧩 The edge-connected lumps of `faces`: faces that share a non-degenerate edge belong to one lump, so a boolean result that keeps two disjoint bodies in one shell record still counts two shells.
fn connected_lumps(body: &Body, faces: &[FaceId]) -> Vec<Vec<FaceId>> {
    let mut parent: Vec<usize> = (0..faces.len()).collect();
    fn root(parent: &mut [usize], mut x: usize) -> usize {
        while parent[x] != x {
            parent[x] = parent[parent[x]];
            x = parent[x];
        }
        x
    }
    let mut owner: BTreeMap<u32, usize> = BTreeMap::new();
    for (index, &face) in faces.iter().enumerate() {
        for coedge in body.face_coedges(face) {
            let Some(c) = body.coedges.get(coedge) else { continue };
            if is_point_edge(body, c.edge) {
                continue;
            }
            match owner.entry(c.edge.raw_index()) {
                std::collections::btree_map::Entry::Occupied(known) => {
                    let (a, b) = (root(&mut parent, *known.get()), root(&mut parent, index));
                    parent[a] = b;
                }
                std::collections::btree_map::Entry::Vacant(slot) => {
                    slot.insert(index);
                }
            }
        }
    }
    let mut lumps: BTreeMap<usize, Vec<FaceId>> = BTreeMap::new();
    for (index, &face) in faces.iter().enumerate() {
        let key = root(&mut parent, index);
        lumps.entry(key).or_default().push(face);
    }
    lumps.into_values().collect()
}
