from pathlib import Path
from difflib import unified_diff
root=Path.cwd()
ticket=Path(__file__).parent
base=Path("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations")
p=base/"🧳️native-lifecycle/🌐️plane/🪟️compound/🦀️.rs"
old=(root/p).read_text(); s=old

def change(a,b):
 global s
 assert s.count(a)==1,(a[:120],s.count(a))
 s=s.replace(a,b,1)

change("    fn aperture_id(&self, index: usize) -> u32;", "    fn aperture_id(&self, index: usize) -> u32;\n    fn aperture_is_door(&self, index: usize) -> bool;\n    fn aperture_scalars(&self, index: usize) -> [Option<f64>; 3];")
anchor="/// 🛂️ One step checks one host, aperture, replacement identity or point."
row=r'''struct Opening<'a> { id: u32, host: u32, vertices: &'a Vec<[f64; 3]>, area: f64, height: f64, sill: f64 }
fn rows_len(original: &EnergyModelSnapshot, door: bool) -> usize {
    let rows = original.model.geometry.get();
    if door { rows.doors.len() } else { rows.fenestrations.len() }
}
fn row(original: &EnergyModelSnapshot, door: bool, rank: usize) -> Result<Opening<'_>, ValueError> {
    let rows = original.model.geometry.get();
    if door {
        let value = rows.doors.get(rank).ok_or_else(invalid)?;
        Ok(Opening { id: value.id.0, host: value.surface_id.0, vertices: value.vertices_m.get(), area: value.area_m2, height: value.height_m, sill: value.sill_height_m })
    } else {
        let value = rows.fenestrations.get(rank).ok_or_else(invalid)?;
        Ok(Opening { id: value.id.0, host: value.surface_id.0, vertices: value.vertices_m.get(), area: value.area_m2, height: value.height_m, sill: value.sill_height_m })
    }
}
fn row_work(original: &EnergyModelSnapshot, door: bool, rank: usize) -> Result<u64, ValueError> {
    let rows = original.model.geometry.get();
    if door { if rank < rows.doors.len() { rows.doors.rank_observation_work_demand(rank) } else { Ok(1) } }
    else if rank < rows.fenestrations.len() { rows.fenestrations.rank_observation_work_demand(rank) } else { Ok(1) }
}

'''
change(anchor,row+anchor)
change("    row: usize,\n    replacement:","    row: usize,\n    door: bool,\n    mixed: bool,\n    mixed_scan: usize,\n    identity_door: usize,\n    identity_scan: usize,\n    identity_bank: u8,\n    replacement:")
change("host_rank: None, row: 0, replacement:","host_rank: None, row: 0, door: false, mixed: false, mixed_scan: 0, identity_door: 0, identity_scan: 0, identity_bank: 0, replacement:")
change("self.row = 0; self.phase = 11;", "self.row = 0; self.phase = 20;")
change("            11 => Ok((birth::<CandidateHostPlane<S>>(), 1)),", "            20 => Ok((scalar(11 * size_of::<usize>() + 4 * size_of::<[f64; 3]>() + 7), row_work(original.get(), true, self.mixed_scan)?.checked_add(8).ok_or_else(invalid)?)),\n            11 => Ok((birth::<CandidateHostPlane<S>>(), 1)),")
change("                11 => { self.plane = Some(Box::new(CandidateHostPlane::new()));", "                20 => { if self.mixed_scan == rows_len(original.get(), true) { self.phase = if self.mixed { 21 } else { 11 }; } else { let opening = row(original.get(), true, self.mixed_scan)?; self.mixed |= opening.host == input.get().host_id(); self.mixed_scan += 1; } }\n                21 => {\n                    let geometry = original.get().model.geometry.get();\n                    if self.identity_door == geometry.doors.len() { self.phase = 11; }\n                    else {\n                        let door_id = geometry.doors.get(self.identity_door).ok_or_else(invalid)?.id;\n                        let limit = match self.identity_bank { 0 => geometry.surfaces.len(), 1 => geometry.fenestrations.len(), _ => self.identity_door };\n                        if self.identity_scan == limit { self.identity_scan = 0; if self.identity_bank == 2 { self.identity_bank = 0; self.identity_door += 1; } else { self.identity_bank += 1; } }\n                        else { let other = match self.identity_bank { 0 => geometry.surfaces.get(self.identity_scan).ok_or_else(invalid)?.id, 1 => geometry.fenestrations.get(self.identity_scan).ok_or_else(invalid)?.id, _ => geometry.doors.get(self.identity_scan).ok_or_else(invalid)?.id }; if other == door_id { self.refuse(RowOutcome::Duplicate); } else { self.identity_scan += 1; } }\n                    }\n                }\n                11 => { self.plane = Some(Box::new(CandidateHostPlane::new()));")
change("            11 => Ok((birth::<CandidateHostPlane<S>>(), 1)),", "            21 => { let geometry = original.get().model.geometry.get(); let door = row_work(original.get(), true, self.identity_door)?; let other = match self.identity_bank { 0 if self.identity_scan < geometry.surfaces.len() => geometry.surfaces.rank_observation_work_demand(self.identity_scan)?, 1 => row_work(original.get(), false, self.identity_scan)?, 2 => row_work(original.get(), true, self.identity_scan)?, _ => 1 }; Ok((scalar(11 * size_of::<usize>() + 4 * size_of::<[f64; 3]>() + 7), door.checked_add(other).and_then(|work| work.checked_add(8)).ok_or_else(invalid)?)) },\n            11 => Ok((birth::<CandidateHostPlane<S>>(), 1)),")
change("""        } else if self.row < geometry.fenestrations.len() {
            geometry.fenestrations.rank_observation_work_demand(self.row)?
        } else { 1 };""", """        } else { row_work(original.get(), self.door, self.row)? };""")
change("""let work = if self.scan < geometry.fenestrations.len() { geometry.fenestrations.rank_observation_work_demand(self.scan)? } else { 1 };""", """let work = row_work(original.get(), input.get().aperture_is_door(self.replacement), self.scan)?;""")
change("""let row = geometry.fenestrations.rank_observation_work_demand(self.row)?; let scan = if self.scan < geometry.fenestrations.len() { geometry.fenestrations.rank_observation_work_demand(self.scan)? } else { 1 };""", """let row = row_work(original.get(), self.door, self.row)?; let scan = row_work(original.get(), self.door, self.scan)?;""")
change("value.aperture_id(self.scan) == value.aperture_id(self.replacement)","value.aperture_is_door(self.scan) == value.aperture_is_door(self.replacement) && value.aperture_id(self.scan) == value.aperture_id(self.replacement)")
start=s.index("                7 => {\n                    let value = input.get();",s.index("pub fn advance_reply")); end=s.index("                9 => {",start)
s=s[:start]+r'''                7 => {
                    let value = input.get();
                    let door = value.aperture_is_door(self.replacement);
                    if self.scan == rows_len(original.get(), door) { self.refuse(RowOutcome::Missing); }
                    else {
                        let opening = row(original.get(), door, self.scan)?;
                        if opening.id != value.aperture_id(self.replacement) { self.scan += 1; }
                        else if opening.host != value.host_id() { self.refuse(RowOutcome::InvalidContext); }
                        else { self.scan = 0; self.replacement += 1; self.phase = 6; }
                    }
                }
'''+s[end:]
start=s.index("                9 => {\n                    let value = input.get();",s.index("pub fn advance_reply")); end=s.index("                _ => return Err(invalid().into()),",start)
s=s[:start]+r'''                9 => {
                    let value = input.get();
                    if self.row == rows_len(original.get(), self.door) {
                        if self.door { if self.mixed { self.refuse(RowOutcome::InvalidContext); } else { self.outcome = Some(None); } }
                        else { self.door = true; self.row = 0; self.scan = 0; }
                    } else {
                        let opening = row(original.get(), self.door, self.row)?;
                        if opening.host != value.host_id() { self.row += 1; }
                        else if self.scan == value.aperture_count() { self.selected = None; self.scan = 0; self.point = 0; self.phase = 18; }
                        else if self.door == value.aperture_is_door(self.scan) && opening.id == value.aperture_id(self.scan) { self.selected = Some(self.scan); self.scan = 0; self.point = 0; self.phase = 18; }
                        else { self.scan += 1; }
                    }
                }
                18 => {
                    if self.scan == rows_len(original.get(), self.door) { self.scan = 0; self.phase = 10; }
                    else if self.scan != self.row && row(original.get(), self.door, self.scan)?.id == row(original.get(), self.door, self.row)?.id { self.refuse(RowOutcome::Duplicate); }
                    else { self.scan += 1; }
                }
                10 => {
                    let value = input.get();
                    let opening = row(original.get(), self.door, self.row)?;
                    let points = self.selected.map_or_else(|| opening.vertices.as_slice(), |index| value.aperture_vertices(index).as_slice());
                    if self.point == 0 {
                        let prior = [opening.area, opening.height, opening.sill];
                        if let Some(index) = self.selected {
                            for (position, next) in value.aperture_scalars(index).into_iter().enumerate() {
                                if let Some(next) = next { self.changed |= prior[position] != next; }
                            }
                            self.changed |= points.len() != opening.vertices.len();
                        }
                        let supplied_invalid = self.selected.is_some_and(|index| value.aperture_scalars(index).into_iter().enumerate().any(|(position, next)| next.is_some_and(|number| !number.is_finite() || if position == 2 { number < 0.0 } else { number <= 0.0 })));
                        if !self.mixed && supplied_invalid { self.refuse(RowOutcome::Invalid); }
                    }
                    if self.outcome.is_some() { }
                    else if !self.mixed && !points.is_empty() && points.len() < 3 { self.refuse(RowOutcome::Invalid); }
                    else if self.point == points.len() { self.point = 0; self.phase = 17; }
                    else if !self.mixed && !point_on_plane(points[self.point], self.anchor, self.normal, S::TOLERANCE) { self.refuse(RowOutcome::InvalidContext); }
                    else { if self.selected.is_some() && self.point < opening.vertices.len() { self.changed |= points[self.point] != opening.vertices[self.point]; } self.point += 1; }
                }
                17 => {
                    let opening = row(original.get(), self.door, self.row)?;
                    let points = opening.vertices;
                    if self.mixed { self.row += 1; self.point = 0; self.phase = 9; }
                    else if !points.is_empty() && points.len() < 3 { self.refuse(RowOutcome::Invalid); }
                    else if self.point == points.len() { self.row += 1; self.point = 0; self.phase = 9; }
                    else if !point_on_plane(points[self.point], self.original_anchor, self.original_normal, S::TOLERANCE) { self.refuse(RowOutcome::InvalidContext); }
                    else { self.point += 1; }
                }
'''+s[end:]
s=s.replace("let geometry = original.get().model.geometry.get(); let work = row_work", "let work = row_work").replace("let geometry = original.get().model.geometry.get(); let row = row_work", "let row = row_work")
s=s.replace("value.aperture_work(self.scan)?.checked_add(value.aperture_work(self.replacement)?).ok_or_else(invalid)?", "value.aperture_work(self.scan)?.checked_add(value.aperture_work(self.replacement)?).and_then(|work| work.checked_mul(2)).ok_or_else(invalid)?")
s=s.replace("work.checked_add(input.get().aperture_work(self.replacement)?)", "work.checked_add(input.get().aperture_work(self.replacement)?.checked_mul(2).ok_or_else(invalid)?)")
s=s.replace("self.scan_work(original, false, 2)?.checked_add(extra)", "self.scan_work(original, false, 2)?.checked_add(extra.checked_mul(2).ok_or_else(invalid)?)")
s=s.replace("self.scan_work(original, false, 1)?.checked_add(extra)", "self.scan_work(original, false, 1)?.checked_add(extra.checked_mul(3).ok_or_else(invalid)?)")
s=s.replace("8 * size_of::<usize>() + 4 * size_of::<[f64; 3]>() + 4", "11 * size_of::<usize>() + 4 * size_of::<[f64; 3]>() + 7")
patch=list(unified_diff(old.splitlines(keepends=True),s.splitlines(keepends=True),fromfile="a/"+str(p),tofile="b/"+str(p)))
(ticket/"door-native-validation-draft.patch").write_text("".join(patch))
full = s
full = full.replace("use super::*;", """use super::*;
#[path = "📐️planar/🦀️.rs"] mod planar;
#[path = "🔁️walk/🦀️.rs"] mod walk;
#[path = "🪟️rings/🦀️.rs"] mod rings;
#[path = "🌗️proof/🦀️.rs"] mod proof;
pub use planar::Geometry as PlanarGeometry;
/// 🧱️ The model owner supplies the exact interzone boundary identity.
pub trait CompoundProofGeometry: PlanarGeometry { fn interzone_partner(surface: &StateSurface) -> Option<u32>; }
use proof::MixedProof;""", 1)
full = full.replace("S: OriginalFenestrationPlane>", "S: OriginalFenestrationPlane + CompoundProofGeometry>")
full = full.replace("S: OriginalFenestrationPlane]", "S: OriginalFenestrationPlane + CompoundProofGeometry]")
full = full.replace("    mixed_scan: usize,", "    mixed_scan: usize,\n    proof: Option<MixedProof>,", 1)
full = full.replace("mixed: false, mixed_scan: 0,", "mixed: false, mixed_scan: 0, proof: None,", 1)
needle = """let extra = if self.scan < input.get().aperture_count() { input.get().aperture_work(self.scan)? } else { 0 }; Ok((scalar(11 * size_of::<usize>() + 4 * size_of::<[f64; 3]>() + 7), self.scan_work(original, false, 2)?"""
assert full.count(needle) == 1
full = full.replace(needle, """let extra = if self.scan < input.get().aperture_count() { input.get().aperture_work(self.scan)? } else { 0 }; Ok((scalar(11 * size_of::<usize>() + 4 * size_of::<[f64; 3]>() + 7 + 2 * size_of::<Option<MixedProof>>()), self.scan_work(original, false, 2)?""", 1)
needle = """if self.door { if self.mixed { self.refuse(RowOutcome::InvalidContext); } else { self.outcome = Some(None); } }"""
assert full.count(needle) == 1
full = full.replace(needle, """if self.door { if self.mixed { self.proof = Some(MixedProof::new()); self.phase = 22; progress = receipt(scalar(2 * size_of::<Option<MixedProof>>() + 1)); } else { self.outcome = Some(None); } }""", 1)
needle = """            11 => Ok((birth::<CandidateHostPlane<S>>(), 1)),"""
assert full.count(needle) == 1
full = full.replace(needle, """            22 => { let (demand, work) = self.proof.as_ref().ok_or_else(invalid)?.quote(input, original, self.host_rank.ok_or_else(invalid)?)?; Ok((nested(demand, 1)?, work)) },
""" + needle, 1)
needle = """                11 => { self.plane = Some(Box::new(CandidateHostPlane::new()));"""
assert full.count(needle) == 1
full = full.replace(needle, """                22 => {
                    let proof = self.proof.as_mut().ok_or_else(invalid)?;
                    let paid = proof.step::<I, S>(input, original, self.host_rank.ok_or_else(invalid)?, (self.original_anchor, self.original_normal), (self.anchor, self.normal), &mut effect.nested(child(grant, 1)))?;
                    progress = add(paid, 1)?;
                    if let Some(result) = proof.result() { self.proof = None; self.outcome = Some(result); }
                }
""" + needle, 1)
(ticket/"door-native-validation-full-draft.patch").write_text("".join(unified_diff(old.splitlines(keepends=True), full.splitlines(keepends=True), fromfile="a/"+str(p), tofile="b/"+str(p))))

