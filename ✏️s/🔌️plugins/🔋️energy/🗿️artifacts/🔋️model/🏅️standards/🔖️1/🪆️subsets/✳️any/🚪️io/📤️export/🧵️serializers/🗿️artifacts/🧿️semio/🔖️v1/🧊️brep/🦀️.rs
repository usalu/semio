//! 🧊️ model -> `s.stdio.semio@v1/brep`: metres, `z` up as authored. A surface is a planar face whose windows are inner loops, a window is
//! its own face, a zone is a shell and, when every edge of the shell is shared by two opposed faces, a solid.

use super::{loss, newell, openings, physics_losses, plain_model, Ids};
use crate::snapshot::EnergyModelSnapshot;
use semio_framework_diagnostic::Diagnostic;
use semio_framework_value::ValueError;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint3;
use semio_s_artifact_stdio_semio_brep_snapshot::schema::snapshot::{BrepCurve, BrepEdge, BrepFace, BrepLoop, BrepLoopEdge, BrepShell, BrepShellFace, BrepSolid, BrepSolidShell, BrepSurface, BrepVertex, SemioBrepSnapshot};
use std::collections::BTreeMap;

#[derive(Default)]
struct Topology {
    hub: SemioBrepSnapshot,
    vertices: BTreeMap<[u64; 3], usize>,
    edges: BTreeMap<(usize, usize), String>,
}

impl Topology {
    fn vertex(&mut self, point: [f64; 3]) -> usize {
        let key = point.map(|value| (value + 0.0).to_bits());
        let next = self.hub.vertices.len();
        let index = *self.vertices.entry(key).or_insert(next);
        if index == next {
            self.hub.vertices.push(BrepVertex { id: format!("v{next}"), point: SemioPoint3 { x: point[0], y: point[1], z: point[2] }, tol: 1e-7 });
        }
        index
    }

    fn edge(&mut self, from: usize, to: usize) -> BrepLoopEdge {
        let key = (from.min(to), from.max(to));
        let next = self.edges.len();
        let id = self.edges.entry(key).or_insert_with(|| format!("e{next}")).clone();
        if next < self.edges.len() {
            let (origin, end) = (self.hub.vertices[key.0].point, self.hub.vertices[key.1].point);
            let direction = SemioPoint3 { x: end.x - origin.x, y: end.y - origin.y, z: end.z - origin.z };
            self.hub.edges.push(BrepEdge { id: id.clone(), start_vertex: format!("v{}", key.0), end_vertex: format!("v{}", key.1), curve: BrepCurve::Line { origin, direction }, tol: 1e-7 });
        }
        BrepLoopEdge { edge: id, orientation: from == key.0 }
    }

    fn ring(&mut self, id: String, ring: &[[f64; 3]], uses: &mut BTreeMap<String, Vec<bool>>) -> String {
        let corners: Vec<usize> = ring.iter().map(|point| self.vertex(*point)).collect();
        let edges: Vec<BrepLoopEdge> = (0..corners.len()).map(|index| self.edge(corners[index], corners[(index + 1) % corners.len()])).collect();
        for edge in &edges {
            uses.entry(edge.edge.clone()).or_default().push(edge.orientation);
        }
        self.hub.loops.push(BrepLoop { id: id.clone(), edges });
        id
    }

    fn face(&mut self, id: &str, outer: &[[f64; 3]], holes: &[Vec<[f64; 3]>], uses: &mut BTreeMap<String, Vec<bool>>) -> Option<BrepShellFace> {
        let normal = newell(outer)?;
        let outer_loop = self.ring(format!("{id}/outer"), outer, uses);
        let inner_loops = holes
            .iter()
            .enumerate()
            .map(|(index, hole)| {
                let reversed: Vec<[f64; 3]> = hole.iter().rev().copied().collect();
                self.ring(format!("{id}/inner{index}"), &reversed, uses)
            })
            .collect();
        let surface = BrepSurface::Plane { origin: SemioPoint3 { x: outer[0][0], y: outer[0][1], z: outer[0][2] }, normal: SemioPoint3 { x: normal[0], y: normal[1], z: normal[2] } };
        self.hub.faces.push(BrepFace { id: id.into(), outer_loop, inner_loops, surface, orientation: true, tol: 1e-7 });
        Some(BrepShellFace { face: id.into(), orientation: true })
    }
}

/// 🧊️ The zone shells of an energy model.
pub fn brep_of(snapshot: &EnergyModelSnapshot) -> Result<(SemioBrepSnapshot, Vec<Diagnostic>), ValueError> {
    let model = plain_model(snapshot)?;
    let mut diagnostics = physics_losses(&model);
    let mut topology = Topology::default();
    let (mut zone_ids, mut face_ids) = (Ids::default(), Ids::default());
    for zone in &model.zones {
        let (mut faces, mut uses) = (Vec::new(), BTreeMap::new());
        for surface in model.surfaces.iter().filter(|surface| surface.zone_id == zone.id) {
            let openings = openings(&model, surface, &mut diagnostics);
            let holes: Vec<Vec<[f64; 3]>> = openings.iter().map(|opening| opening.ring.clone()).collect();
            let face = topology.face(&face_ids.take(&surface.name, "surface", surface.id.0), &surface.vertices_m, &holes, &mut uses);
            if face.is_none() {
                diagnostics.push(loss("energy.hub.degenerate-surface", format!("{:?} encloses no area and is left out", surface.name)));
                continue;
            }
            faces.extend(face);
            for opening in &openings {
                faces.extend(topology.face(&face_ids.take(&opening.window.name, "window", opening.window.id.0), &opening.ring, &[], &mut uses));
            }
        }
        let id = zone_ids.take(&zone.name, "zone", zone.id.0);
        let closed = !uses.is_empty() && uses.values().all(|orientations| orientations.len() == 2 && orientations[0] != orientations[1]);
        topology.hub.shells.push(BrepShell { id: id.clone(), faces });
        if closed {
            topology.hub.solids.push(BrepSolid { id: id.clone(), shells: vec![BrepSolidShell { shell: id, is_void: false }] });
        } else {
            diagnostics.push(loss("energy.hub.zone-not-closed", format!("zone {:?} does not enclose a watertight volume; it is a shell without a solid", zone.name)));
        }
    }
    diagnostics.push(loss("energy.hub.semantics-dropped", "surface classes, boundary conditions, zone attributes and window optics are not carried by a brep"));
    Ok((topology.hub, diagnostics))
}
