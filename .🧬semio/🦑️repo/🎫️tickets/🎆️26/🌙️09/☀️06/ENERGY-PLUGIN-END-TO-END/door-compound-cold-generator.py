from pathlib import Path
from difflib import unified_diff
from os.path import relpath
root=Path.cwd()
ticket=Path(__file__).parent
base=Path("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any")
component=base/"🧬️schema/🧬️mutations/🧱️surface/🪟️compound-vertices"
patch=[]
def edit(path, changes):
 old=(root/path).read_text(); new=old
 for a,b in changes:
  assert new.count(a)==1, (path, a[:80],new.count(a))
  new=new.replace(a,b,1)
 patch.extend(unified_diff(old.splitlines(keepends=True),new.splitlines(keepends=True),fromfile="a/"+str(path),tofile="b/"+str(path)))

def replace_file(path, new):
 old=(root/path).read_text()
 patch.extend(unified_diff(old.splitlines(keepends=True),new.splitlines(keepends=True),fromfile="a/"+str(path),tofile="b/"+str(path)))

kind="""/// 🚪️ The original family of one stable opening identity.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ToValueDerive, FromValueDerive, semio_framework_dsl_record_derive::DslScalar, semio_framework_value::NativeReceive, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub enum CompoundOpeningKind { Window, Door }

"""
edit(component/"🦀️.rs",[("/// 🪟️ The new authored ring of one aperture;",kind+"/// 🪟️ The new authored ring of one aperture;"),("pub struct CompoundApertureVertices {\n    pub id: crate::model::EntityId,\n    pub new_vertices_m: Vec<[f64; 3]>,\n}","""pub struct CompoundApertureVertices {
    pub kind: CompoundOpeningKind,
    pub id: crate::model::EntityId,
    pub new_vertices_m: Vec<[f64; 3]>,
    pub new_area_m2: Option<f64>,
    pub new_height_m: Option<f64>,
    pub new_sill_height_m: Option<f64>,
}"""), ("    fn aperture_id(&self, index: usize) -> u32 { self.apertures[index].id.0 }", """    fn aperture_id(&self, index: usize) -> u32 { self.apertures[index].id.0 }
    fn aperture_is_door(&self, index: usize) -> bool { self.apertures[index].kind == CompoundOpeningKind::Door }
    fn aperture_scalars(&self, index: usize) -> [Option<f64>; 3] { let row = &self.apertures[index]; [row.new_area_m2, row.new_height_m, row.new_sill_height_m] }""")])
edit(base/"🧬️schema/🧬️mutations/🧱️surface/🦀️.rs",[("pub use replace_surface_with_apertures::{CompoundApertureVertices, ReplaceSurfaceWithApertures};", "pub use replace_surface_with_apertures::{CompoundApertureVertices, CompoundOpeningKind, ReplaceSurfaceWithApertures};")])
rel=relpath(root/base/"📐️geometry/🦀️.rs",root/component/"🧊️reference")
validator=r'''//! 🧊️ Validates an entire candidate before admitting any host or opening changes.
use super::{CompoundOpeningKind as Kind, ReplaceSurfaceWithApertures};
use crate::diff::ReferenceEnergyModelDiff as EnergyModelDiff;
use crate::snapshot::reference::EnergyModelSnapshot;
#[path = "GEOMETRY_PATH"]
pub(super) mod opening_geometry;
use opening_geometry as geom;
type Outcome = protocol::MutationOutcome<EnergyModelDiff>;

#[derive(Clone)]
struct Opening {
    kind: Kind,
    id: crate::model::EntityId,
    ring: Vec<[f64; 3]>,
    area: f64,
    height: f64,
    sill: f64,
}

fn reject(code: &'static str, text: &str, id: u32) -> Outcome {
    Outcome::error(code, text.to_string(), [id.to_string()])
}

fn openings(base: &EnergyModelSnapshot, host: crate::model::EntityId) -> Vec<Opening> {
    let windows = base.model.fenestrations.iter().filter(|row| row.surface_id == host).map(|row| Opening { kind: Kind::Window, id: row.id, ring: row.vertices_m.clone(), area: row.area_m2, height: row.height_m, sill: row.sill_height_m });
    let doors = base.model.doors.iter().filter(|row| row.surface_id == host).map(|row| Opening { kind: Kind::Door, id: row.id, ring: row.vertices_m.clone(), area: row.area_m2, height: row.height_m, sill: row.sill_height_m });
    windows.chain(doors).collect()
}

fn valid_host(surface: &crate::model::Surface) -> bool {
    let points = &surface.vertices_m;
    let normal = crate::geometry::polygon_normal(points);
    points.len() >= 3 && points.iter().flatten().all(|coordinate| coordinate.is_finite())
        && normal.iter().all(|coordinate| coordinate.is_finite())
        && normal.iter().map(|coordinate| coordinate.abs()).sum::<f64>() >= 1e-12
        && crate::geometry::polygon_lies_on_plane(points, points, crate::model::FENESTRATION_PLANE_TOLERANCE_M)
        && surface.encloses_area()
}

fn valid_group(host: &crate::model::Surface, rows: &[Opening]) -> bool {
    let Some(frame) = geom::Frame::of(&host.vertices_m) else { return false };
    let boundary = frame.flatten(&host.vertices_m);
    if !geom::signed_area(&boundary).is_finite() || !geom::simple(&boundary) { return false; }
    let mut polygons: Vec<Vec<geom::P2>> = Vec::new();
    for (index, row) in rows.iter().enumerate() {
        if ![row.area, row.height, row.sill].iter().all(|value| value.is_finite()) || row.area <= 0.0 || row.height <= 0.0 || row.sill < 0.0 { return false; }
        let (bay, count) = (index, rows.len());
        let ring = geom::place_aperture(&host.vertices_m, &row.ring, row.area, row.height, row.sill, bay, count);
        if !geom::finite(&ring) || !crate::geometry::polygon_lies_on_plane(&ring, &host.vertices_m, crate::model::FENESTRATION_PLANE_TOLERANCE_M) { return false; }
        let flat = frame.flatten(&ring);
        if !geom::signed_area(&flat).is_finite() || !geom::simple(&flat) || !geom::contains(&boundary, &flat) || polygons.iter().any(|other| geom::overlaps(other, &flat)) { return false; }
        polygons.push(flat);
    }
    let windows: f64 = rows.iter().filter(|row| row.kind == Kind::Window).map(|row| row.area).sum();
    let doors: f64 = rows.iter().filter(|row| row.kind == Kind::Door).map(|row| row.area).sum();
    doors + windows <= crate::geometry::surface_area_m2(&host.vertices_m) + crate::model::OPENING_AREA_TOLERANCE_M2
}

pub(super) fn validate(payload: &ReplaceSurfaceWithApertures, base: &EnergyModelSnapshot) -> Result<bool, Outcome> {
    let mut hosts = base.model.surfaces.iter().filter(|row| row.id == payload.id);
    let Some(surface) = hosts.next() else { return Err(reject("mutation.target-missing", "Surface does not exist.", payload.id.0)) };
    if hosts.next().is_some() { return Err(reject("mutation.target-mismatch", "Surface identity is not unique.", payload.id.0)); }
    let host = crate::model::Surface { vertices_m: payload.new_vertices_m.clone(), ..surface.clone() };
    if !valid_host(surface) || !valid_host(&host) { return Err(reject("mutation.invariant", "Original and candidate host polygons must be valid.", payload.id.0)); }
    let original = openings(base, payload.id);
    let mixed = original.iter().any(|row| row.kind == Kind::Door);
    if mixed {
        for (index, door) in base.model.doors.iter().enumerate() {
            if base.model.surfaces.iter().any(|row| row.id == door.id) || base.model.fenestrations.iter().any(|row| row.id == door.id) || base.model.doors.iter().take(index).any(|row| row.id == door.id) {
                return Err(reject("mutation.target-mismatch", "Door identity must be unique among surfaces and openings.", door.id.0));
            }
        }
    }
    for (index, replacement) in payload.apertures.iter().enumerate() {
        if payload.apertures.iter().take(index).any(|prior| prior.kind == replacement.kind && prior.id == replacement.id) { return Err(reject("mutation.target-mismatch", "Opening is listed more than once.", replacement.id.0)); }
        let found = match replacement.kind { Kind::Window => base.model.fenestrations.iter().find(|row| row.id == replacement.id).map(|row| row.surface_id), Kind::Door => base.model.doors.iter().find(|row| row.id == replacement.id).map(|row| row.surface_id) };
        match found { None => return Err(reject("mutation.target-missing", "Opening does not exist in the specified family.", replacement.id.0)), Some(host) if host != payload.id => return Err(reject("mutation.target-mismatch", "Opening belongs to another host.", replacement.id.0)), _ => {} }
    }
    for row in &original {
        let count = match row.kind { Kind::Window => base.model.fenestrations.iter().filter(|other| other.id == row.id).count(), Kind::Door => base.model.doors.iter().filter(|other| other.id == row.id).count() };
        if count != 1 { return Err(reject("mutation.target-mismatch", "Opening identity is not unique in its family.", row.id.0)); }
    }
    if mixed {
        for face in &base.model.surfaces {
            if let crate::model::OutsideBoundary::Interzone(partner) = face.outside_boundary_condition {
                if face.id < partner {
                    let other = if face.id == payload.id { Some(partner) } else if partner == payload.id { Some(face.id) } else { None };
                    if other.is_some_and(|id| base.model.fenestrations.iter().any(|row| row.surface_id == id) || base.model.doors.iter().any(|row| row.surface_id == id)) {
                        return Err(reject("mutation.invariant", "Interzone openings must occur on one side only.", payload.id.0));
                    }
                }
            }
        }
    }
    if mixed && !valid_group(surface, &original) { return Err(reject("mutation.invariant", "Original openings are not valid on their host.", payload.id.0)); }
    let mut candidate = original.clone();
    let mut changed = surface.vertices_m != payload.new_vertices_m;
    for replacement in &payload.apertures {
        let row = candidate.iter_mut().find(|row| row.kind == replacement.kind && row.id == replacement.id).expect("validated hosted opening");
        changed |= row.ring != replacement.new_vertices_m;
        row.ring = replacement.new_vertices_m.clone();
        if let Some(value) = replacement.new_area_m2 { if !value.is_finite() || value <= 0.0 { return Err(reject("mutation.invariant", "Opening area must be finite and positive.", row.id.0)); } changed |= row.area != value; row.area = value; }
        if let Some(value) = replacement.new_height_m { if !value.is_finite() || value <= 0.0 { return Err(reject("mutation.invariant", "Opening height must be finite and positive.", row.id.0)); } changed |= row.height != value; row.height = value; }
        if let Some(value) = replacement.new_sill_height_m { if !value.is_finite() || value < 0.0 { return Err(reject("mutation.invariant", "Opening sill must be finite and nonnegative.", row.id.0)); } changed |= row.sill != value; row.sill = value; }
    }
    if mixed {
        if !valid_group(&host, &candidate) { return Err(reject("mutation.target-mismatch", "Candidate openings must be valid, contained and nonoverlapping.", payload.id.0)); }
    } else {
        for (prior, next) in original.iter().zip(&candidate) {
            let valid = |ring: &[[f64; 3]], surface: &crate::model::Surface| (ring.is_empty() || ring.len() >= 3) && ring.iter().flatten().all(|coordinate| coordinate.is_finite()) && crate::geometry::polygon_lies_on_plane(ring, &surface.vertices_m, crate::model::FENESTRATION_PLANE_TOLERANCE_M);
            if !valid(&prior.ring, surface) { return Err(reject("mutation.invariant", "Original fenestration must lie on its host.", prior.id.0)); }
            if !valid(&next.ring, &host) { return Err(reject("mutation.target-mismatch", "Candidate fenestration must lie on its host.", next.id.0)); }
        }
    }
    Ok(changed)
}

impl<Op> protocol::ColdMutationKind<EnergyModelSnapshot, Op> for ReplaceSurfaceWithApertures
where Op: protocol::ColdMutation<EnergyModelSnapshot, ReferenceDiff = EnergyModelDiff> + From<Self> {
    fn diff(&self, base: &EnergyModelSnapshot) -> Outcome { super::diff::diff(self, base) }
    fn inverse(&self, base: &EnergyModelSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> { super::inverse::inverse(self, base) }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
'''.replace("GEOMETRY_PATH",rel)
replace_file(component/"🧊️reference/🦀️.rs",validator)

diff = r'''//! 🔺️ Publishes one private reference delta only after the complete candidate is valid.
use super::{reference::validate, CompoundOpeningKind as Kind, ReplaceSurfaceWithApertures};
use crate::{diff::{DoorPatch, FenestrationPatch, ModelPatch, ReferenceEnergyModelDiff, SurfacePatch}, diff_patch::Rows, snapshot::reference::EnergyModelSnapshot};

/// 🧱️ Replaces the host and mixed opening fields in one reference delta.
pub fn diff(payload: &ReplaceSurfaceWithApertures, base: &EnergyModelSnapshot) -> protocol::MutationOutcome<ReferenceEnergyModelDiff> {
    match validate(payload, base) {
        Err(outcome) => return outcome,
        Ok(false) => return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Surface {} and its openings are unchanged.", payload.id.0)),
        Ok(true) => {}
    }
    let mut fenestrations = Rows::default();
    let mut doors = Rows::default();
    for replacement in &payload.apertures {
        match replacement.kind {
            Kind::Window => {
                let old = base.model.fenestrations.iter().find(|row| row.id == replacement.id).expect("validated window");
                let vertices_m = (old.vertices_m != replacement.new_vertices_m).then(|| replacement.new_vertices_m.clone());
                let area_m2 = replacement.new_area_m2.filter(|value| *value != old.area_m2);
                let height_m = replacement.new_height_m.filter(|value| *value != old.height_m);
                let sill_height_m = replacement.new_sill_height_m.filter(|value| *value != old.sill_height_m);
                if vertices_m.is_some() || area_m2.is_some() || height_m.is_some() || sill_height_m.is_some() {
                    fenestrations.absorb(Rows::modifying(FenestrationPatch { vertices_m, area_m2, height_m, sill_height_m, ..FenestrationPatch::of(replacement.id) }));
                }
            }
            Kind::Door => {
                let old = base.model.doors.iter().find(|row| row.id == replacement.id).expect("validated door");
                let vertices_m = (old.vertices_m != replacement.new_vertices_m).then(|| replacement.new_vertices_m.clone());
                let area_m2 = replacement.new_area_m2.filter(|value| *value != old.area_m2);
                let height_m = replacement.new_height_m.filter(|value| *value != old.height_m);
                let sill_height_m = replacement.new_sill_height_m.filter(|value| *value != old.sill_height_m);
                if vertices_m.is_some() || area_m2.is_some() || height_m.is_some() || sill_height_m.is_some() {
                    doors.absorb(Rows::modifying(DoorPatch { vertices_m, area_m2, height_m, sill_height_m, ..DoorPatch::of(replacement.id) }));
                }
            }
        }
    }
    let surface = base.model.surfaces.iter().find(|row| row.id == payload.id).expect("validated surface");
    let surfaces = if surface.vertices_m == payload.new_vertices_m { Rows::default() } else { Rows::modifying(SurfacePatch { vertices_m: Some(payload.new_vertices_m.clone()), ..SurfacePatch::of(payload.id) }) };
    protocol::MutationOutcome::new(ReferenceEnergyModelDiff::of(ModelPatch { surfaces, fenestrations, doors, ..Default::default() }))
}
'''
replace_file(component/"🔺️diff/🦀️.rs",diff)
inverse=r'''//! ↩️ Captures original authored geometry and only the scalar fields named by the operation.
use super::{reference::validate, CompoundApertureVertices, CompoundOpeningKind as Kind, ReplaceSurfaceWithApertures};
use crate::snapshot::reference::EnergyModelSnapshot;

/// 🚪️ Captures one inverse preserving original IDs, families, empty rings and scalar authority.
pub fn inverse<Op: From<ReplaceSurfaceWithApertures>>(payload: &ReplaceSurfaceWithApertures, base: &EnergyModelSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    if !matches!(validate(payload, base), Ok(true)) { return Ok(Vec::new()); }
    let surface = base.model.surfaces.iter().find(|row| row.id == payload.id).expect("validated surface");
    let mut apertures = Vec::new();
    for row in &base.model.fenestrations {
        if let Some(change) = payload.apertures.iter().find(|change| change.kind == Kind::Window && change.id == row.id) {
            apertures.push(CompoundApertureVertices { kind: Kind::Window, id: row.id, new_vertices_m: row.vertices_m.clone(), new_area_m2: change.new_area_m2.map(|_| row.area_m2), new_height_m: change.new_height_m.map(|_| row.height_m), new_sill_height_m: change.new_sill_height_m.map(|_| row.sill_height_m) });
        }
    }
    for row in &base.model.doors {
        if let Some(change) = payload.apertures.iter().find(|change| change.kind == Kind::Door && change.id == row.id) {
            apertures.push(CompoundApertureVertices { kind: Kind::Door, id: row.id, new_vertices_m: row.vertices_m.clone(), new_area_m2: change.new_area_m2.map(|_| row.area_m2), new_height_m: change.new_height_m.map(|_| row.height_m), new_sill_height_m: change.new_sill_height_m.map(|_| row.sill_height_m) });
        }
    }
    Ok(vec![Op::from(ReplaceSurfaceWithApertures { id: payload.id, new_vertices_m: surface.vertices_m.clone(), apertures: apertures.into_iter().collect() })])
}
'''
replace_file(component/"↩️inverse/🦀️.rs",inverse)
test = r'''
#[test]
fn mixed_openings_are_atomic_and_inverse_preserves_derived_authority() {
    use super::super::{CompoundOpeningKind as Kind, inverse};
    let (mut base, mut payload) = fixture();
    let ring = |x: f64, a: f64, b: f64, lo: f64, hi: f64| vec![[x,a,lo],[x,b,lo],[x,b,hi],[x,a,hi]];
    base.model.fenestrations[0].vertices_m = ring(0.0,0.2,0.9,0.5,1.5);
    base.model.doors.push(crate::model::Door { id: EntityId(3), name: "door".into(), surface_id: EntityId(1), construction_id: EntityId(1), area_m2: 0.45, height_m: 1.5, sill_height_m: 0.0, vertices_m: ring(0.0,1.6,1.9,0.0,1.5) });
    payload.apertures.clear();
    payload.apertures.push(CompoundApertureVertices { kind: Kind::Window, id: EntityId(2), new_vertices_m: ring(1.0,0.2,0.9,0.5,1.5), new_area_m2: None, new_height_m: None, new_sill_height_m: None });
    payload.apertures.push(CompoundApertureVertices { kind: Kind::Door, id: EntityId(3), new_vertices_m: ring(1.0,1.6,1.9,0.0,1.5), new_area_m2: Some(0.45), new_height_m: None, new_sill_height_m: None });
    assert!(matches!(validate(&payload, &base), Ok(true)));
    let undo = inverse::inverse::<ReplaceSurfaceWithApertures>(&payload, &base).unwrap();
    assert_eq!(undo.len(), 1);
    assert_eq!(undo[0].apertures[1].kind, Kind::Door);
    assert_eq!(undo[0].apertures[1].id, EntityId(3));
    assert_eq!(undo[0].apertures[1].new_area_m2, Some(0.45));
    base.model.fenestrations[0].vertices_m.clear();
    assert!(matches!(validate(&payload, &base), Ok(true)));
    let undo = inverse::inverse::<ReplaceSurfaceWithApertures>(&payload, &base).unwrap();
    assert!(undo[0].apertures[0].new_vertices_m.is_empty());
    payload.apertures.get_mut(1).unwrap().new_vertices_m = ring(1.0,0.3,0.8,0.6,1.4);
    assert!(validate(&payload, &base).is_err());
}
'''
test_path=component/"🧊️reference/🧪️tests/🦀️.rs"
old=(root/test_path).read_text()
new=old.replace("CompoundApertureVertices { id: EntityId(2), new_vertices_m: ring(1.0) }", "CompoundApertureVertices { kind: super::super::CompoundOpeningKind::Window, id: EntityId(2), new_vertices_m: ring(1.0), new_area_m2: None, new_height_m: None, new_sill_height_m: None }")
assert new != old
patch.extend(unified_diff(old.splitlines(keepends=True),(new+test).splitlines(keepends=True),fromfile="a/"+str(test_path),tofile="b/"+str(test_path)))

(ticket/"door-compound-cold-draft.patch").write_text("".join(patch))
