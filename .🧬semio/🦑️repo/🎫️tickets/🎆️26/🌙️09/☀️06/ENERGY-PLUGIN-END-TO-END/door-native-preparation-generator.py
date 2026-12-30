from pathlib import Path
from difflib import unified_diff
root=Path.cwd();ticket=Path(__file__).parent
p=Path("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧱️surface/🪟️compound-vertices/🧳️native/🦀️.rs")
old=(root/p).read_text();s=old

def change(a,b):
 global s
 assert s.count(a)==1,(a[:120],s.count(a));s=s.replace(a,b,1)
change("use super::{CompoundApertureVertices, ReplaceSurfaceWithApertures, inverse_owner::CompoundApertureInverse};", "use super::{CompoundApertureVertices, CompoundOpeningKind, ReplaceSurfaceWithApertures, inverse_owner::CompoundApertureInverse};")
change("state::StateFenestration", "state::{StateDoor, StateFenestration}")
change("    aperture_source: Sourced<SealedShared<StateFenestration>>,...", "") if False else None
change("    aperture_source: Sourced<SealedShared<StateFenestration>>,\n    diff:","    aperture_source: Sourced<SealedShared<StateFenestration>>,\n    door: Option<Box<GeometryVertexRowPreparation<StateDoor>>>,\n    door_source: Sourced<SealedShared<StateDoor>>,\n    diff:")
anchor="    fn vertices<'a>(&self, input: RetainedCloneRef<'a, ReplaceSurfaceWithApertures>) -> RetainedCloneRef<'a, Vertices> {"
add=r'''    fn door_row<'a>(&self, original: RetainedCloneRef<'a, EnergyModelSnapshot>) -> RetainedCloneRef<'a, StateDoor> {
        let rank = self.row;
        original.project(2, |value| value.model.geometry.get()).project(2, |value| &value.doors).project(rank, |rows| rows.get(rank).expect("validated original door rank"))
    }
    fn mask(&self, input: RetainedCloneRef<'_, ReplaceSurfaceWithApertures>) -> [bool; 3] {
        let item = &input.get().apertures[self.selected];
        [item.new_area_m2.is_some(), item.new_height_m.is_some(), item.new_sill_height_m.is_some()]
    }
    fn door_work(&self, input: RetainedCloneRef<'_, ReplaceSurfaceWithApertures>, original: RetainedCloneRef<'_, EnergyModelSnapshot>, selected: bool) -> Result<u64, ValueError> {
        let rows = &original.get().model.geometry.get().doors;
        let row = if self.row < rows.len() { rows.rank_observation_work_demand(self.row)? } else { 1 };
        let index = if selected { input.get().apertures.get_source_work_demand(self.selected).map_err(|_| invalid())? }
            else if self.scan < input.get().apertures.len() { input.get().apertures.get_source_work_demand(self.scan).map_err(|_| invalid())? } else { 0 };
        row.checked_add(index).and_then(|work| work.checked_mul(4)).and_then(|work| work.checked_add(16)).ok_or_else(invalid)
    }
    fn close_door_quote(&self, body: usize) -> Result<Quote, ValueError> { let items: [&dyn Cursor; 2] = [&self.door_source, &self.door]; Ok((custody::chain_demand(&items, body)?, custody::chain_work(&items, body)?)) }
'''
change(anchor,add+anchor)
change("13 => Ok((scalar(4 * size_of::<usize>() + 2), self.selection(input, original, true)?)),", "13 => Ok((scalar(4 * size_of::<usize>() + 2), self.selection(input, original, true)?)),")
change("let overhead = self.selected_work(input, original, false)?; let (d, w) = self.inverse.as_ref().ok_or_else(invalid)?.quote(self.row(original), nested_body, max.saturating_sub(overhead))?;", "let overhead = self.selected_work(input, original, true)?; let (d, w) = self.inverse.as_ref().ok_or_else(invalid)?.quote(self.row(original), self.mask(input), nested_body, max.saturating_sub(overhead))?;")
change("15 => Ok((birth::<GeometryVertexRowPreparation<StateFenestration>>(), 1)),", "15 => Ok((birth::<GeometryVertexRowPreparation<StateFenestration>>(), self.selected_work(input, original, true)?)),")
change("            21 => { let (d, w)", r'''            24 => Ok((scalar(4 * size_of::<usize>() + 2), self.door_work(input, original, false)?)),
            25 => { let overhead = self.door_work(input, original, true)?; let (d,w) = self.inverse.as_ref().ok_or_else(invalid)?.quote(self.door_row(original), self.mask(input), nested_body, max.saturating_sub(overhead))?; Self::child_quote(d,w,overhead) },
            26 => Ok((birth::<GeometryVertexRowPreparation<StateDoor>>(), self.door_work(input, original, true)?)),
            27 => { let overhead = self.door_work(input, original, true)?; let (d,w) = self.door.as_ref().ok_or_else(invalid)?.quote(self.vertices(input), self.door_row(original), nested_body, max.saturating_sub(overhead))?; Self::child_quote(d,w,overhead) },
            28 => { let (d,w) = self.door.as_ref().ok_or_else(invalid)?.take_quote()?; Ok((nested(d, 2 * size_of::<Sourced<SealedShared<StateDoor>>>() + 1)?, w)) },
            29 => { let door = self.door_source.get().ok_or_else(invalid)?.borrow(); let (d,w) = self.root()?.quote_with_door(original, self.host()?.surface()?, self.host_rank, None, Some((door,self.row)), nested_body, max.saturating_sub(1))?; Self::child_quote(d,w,1) },
            30 => self.close_door_quote(body),
            31 => { let (d,w) = self.root()?.quote_with_door(original, self.host()?.surface()?, self.host_rank, None, None, nested_body, max.saturating_sub(1))?; Self::child_quote(d,w,1) },
            21 => { let (d, w)''')
change("else if self.phase == 20 && stage.ready() { self.phase = 21; }", "else if self.phase == 20 && stage.accepts_door() { self.row = 0; self.scan = 0; self.phase = 24; }")
change("else if rows.get(self.row).ok_or_else(invalid)?.id == input.get().apertures[self.scan].id", "else if input.get().apertures[self.scan].kind == CompoundOpeningKind::Window && rows.get(self.row).ok_or_else(invalid)?.id == input.get().apertures[self.scan].id")
change("let overhead = self.selected_work(input, original, false)?; let budget = max.saturating_sub(overhead); let row = self.row(original); let stage = self.inverse.as_mut().ok_or_else(invalid)?;", "let overhead = self.selected_work(input, original, true)?; let budget = max.saturating_sub(overhead); let row = self.row(original); let mask = self.mask(input); let stage = self.inverse.as_mut().ok_or_else(invalid)?;")
change("stage.advance_reply(row, nested_body, budget, &mut effect.nested(child(grant, 1)), reply, false),\n                        stage.advance_reply(row, nested_body, budget, &mut effect.nested(child(grant, 1)), reply, true)", "stage.advance_reply(row, mask, nested_body, budget, &mut effect.nested(child(grant, 1)), reply, false),\n                        stage.advance_reply(row, mask, nested_body, budget, &mut effect.nested(child(grant, 1)), reply, true)")
change("15 => { self.aperture = Some(Box::new(GeometryVertexRowPreparation::new())); self.phase = 16; receipt(birth::<GeometryVertexRowPreparation<StateFenestration>>()) },", "15 => { let item = &input.get().apertures[self.selected]; self.aperture = Some(Box::new(GeometryVertexRowPreparation::new_with_scalars(item.new_area_m2, item.new_height_m, item.new_sill_height_m))); self.phase = 16; receipt(birth::<GeometryVertexRowPreparation<StateFenestration>>()) },")
anchor="                21 => { let extra = 2 * size_of::<Option<EnergyModelDiff>>()"
phases=r'''                24 => {
                    let rows = &original.get().model.geometry.get().doors;
                    if self.row == rows.len() { self.phase = 31; }
                    else if self.scan == input.get().apertures.len() { self.row += 1; self.scan = 0; }
                    else if input.get().apertures[self.scan].kind == CompoundOpeningKind::Door && rows.get(self.row).ok_or_else(invalid)?.id == input.get().apertures[self.scan].id { self.selected = self.scan; self.started = false; self.phase = 25; }
                    else { self.scan += 1; }
                    receipt(scalar(4 * size_of::<usize>() + 2))
                },
                25 => {
                    let overhead = self.door_work(input, original, true)?; let budget = max.saturating_sub(overhead); let row = self.door_row(original); let mask = self.mask(input); let stage = self.inverse.as_mut().ok_or_else(invalid)?;
                    let step = protocol::retained_routed!(self.flight, effect, recover, 7, body, budget, None, *work,
                        |reply| stage.advance_reply(row, mask, nested_body, budget, &mut effect.nested(child(grant, 1)), reply, false),
                        stage.advance_reply(row, mask, nested_body, budget, &mut effect.nested(child(grant, 1)), reply, true));
                    let progress = add(step?.progress(), 1)?; if !stage.accepts_row() { self.started = true; } if self.started && (stage.accepts_row() || stage.ready()) { self.started = false; self.phase = 26; } progress
                },
                26 => { let item = &input.get().apertures[self.selected]; self.door = Some(Box::new(GeometryVertexRowPreparation::new_with_scalars(item.new_area_m2,item.new_height_m,item.new_sill_height_m))); self.phase = 27; receipt(birth::<GeometryVertexRowPreparation<StateDoor>>()) },
                27 => {
                    let overhead = self.door_work(input, original, true)?; let budget = max.saturating_sub(overhead); let row = self.door_row(original); let vertices = self.vertices(input); let stage = self.door.as_mut().ok_or_else(invalid)?;
                    let step = protocol::retained_routed!(self.flight, effect, recover, 8, body, budget, None, *work,
                        |reply| stage.advance_reply(vertices, row, nested_body, budget, &mut effect.nested(child(grant,1)), reply, false),
                        stage.advance_reply(vertices, row, nested_body, budget, &mut effect.nested(child(grant,1)), reply, true));
                    let progress = add(step?.progress(),1)?; if stage.ready() { self.phase = 28; } progress
                },
                28 => { let extra = 2 * size_of::<Sourced<SealedShared<StateDoor>>>() + 1; let (value,progress) = self.door.as_mut().ok_or_else(invalid)?.take(&mut effect.nested(child(grant,extra)))?.ok_or_else(invalid)?; self.door_source = value; self.started = false; self.phase = 29; add(progress,extra)? },
                29 => {
                    let surface = self.host.as_ref().ok_or_else(invalid)?.surface()?; let door = self.door_source.get().ok_or_else(invalid)?.borrow(); let stage = self.root.as_mut().ok_or_else(invalid)?; let budget = max.saturating_sub(1);
                    let step = protocol::retained_routed!(self.flight, effect, recover, 9, body, budget, None, *work,
                        |reply| stage.advance_reply_with_door(original,surface,self.host_rank,None,Some((door,self.row)),nested_body,budget,&mut effect.nested(child(grant,1)),reply,false),
                        stage.advance_reply_with_door(original,surface,self.host_rank,None,Some((door,self.row)),nested_body,budget,&mut effect.nested(child(grant,1)),reply,true));
                    let step = step?; let progress = add(step.progress(),1)?; if step.progress() != RetainedCloneProgress::default() || !stage.accepts_door() { self.started = true; }
                    if self.started && stage.accepts_door() { self.door.as_mut().ok_or_else(invalid)?.begin_close(); self.started = false; self.phase = 30; } progress
                },
                30 => { let step = custody::chain_step(&mut self.flight,&mut [&mut self.door_source as &mut dyn Cursor,&mut self.door as &mut dyn Cursor],None,body,effect,work,recover)?; if self.door_source.finished() && self.door.is_none() { self.row += 1; self.scan = 0; self.phase = 24; } step.progress() },
                31 => {
                    let surface = self.host.as_ref().ok_or_else(invalid)?.surface()?; let stage = self.root.as_mut().ok_or_else(invalid)?; let budget = max.saturating_sub(1);
                    let step = protocol::retained_routed!(self.flight,effect,recover,10,body,budget,None,*work,
                        |reply| stage.advance_reply_with_door(original,surface,self.host_rank,None,None,nested_body,budget,&mut effect.nested(child(grant,1)),reply,false),
                        stage.advance_reply_with_door(original,surface,self.host_rank,None,None,nested_body,budget,&mut effect.nested(child(grant,1)),reply,true));
                    let progress = add(step?.progress(),1)?; if stage.ready() { self.phase = 21; } progress
                },
'''
change(anchor,phases+anchor)
change("custody_impl!(aperture_source, aperture, root,", "custody_impl!(door_source, door, aperture_source, aperture, root,")
change("aperture: None, aperture_source: Default::default(), diff:", "aperture: None, aperture_source: Default::default(), door: None, door_source: Default::default(), diff:")
baseline = s
change("type Validation = CompoundGeometryValidation<ReplaceSurfaceWithApertures, CompoundPlane>;", r'''impl semio_s_artifact_energy_model_native_mutations_lifecycle::plane::PlanarGeometry for CompoundPlane {
    const COINCIDENCE: f64 = super::super::reference::opening_geometry::COINCIDENCE_M;
    const PLANARITY: f64 = super::super::reference::opening_geometry::PLANARITY_M;
    const MIN_AREA: f64 = super::super::reference::opening_geometry::MINIMUM_AREA_M2;
    const OPENING_AREA_TOLERANCE: f64 = crate::model::OPENING_AREA_TOLERANCE_M2;
    fn triangle_area(origin: [f64; 3], first: [f64; 3], second: [f64; 3]) -> f64 { crate::geometry::surface_triangle_area_m2(origin, first, second) }
    fn distance(a: [f64; 2], b: [f64; 2]) -> f64 { super::super::reference::opening_geometry::apart(a, b) }
    fn nearest(p: [f64; 2], a: [f64; 2], b: [f64; 2]) -> [f64; 2] { super::super::reference::opening_geometry::nearest_on_segment(p, a, b) }
    fn crosses(a: [f64; 2], b: [f64; 2], c: [f64; 2], d: [f64; 2]) -> bool { super::super::reference::opening_geometry::crosses(a, b, c, d) }
}
impl semio_s_artifact_energy_model_native_mutations_lifecycle::plane::CompoundProofGeometry for CompoundPlane {
    fn interzone_partner(surface: &crate::snapshot::state::StateSurface) -> Option<u32> {
        match surface.outside_boundary_condition.get() { crate::model::OutsideBoundary::Interzone(id) => Some(id.0), _ => None }
    }
}
type Validation = CompoundGeometryValidation<ReplaceSurfaceWithApertures, CompoundPlane>;''')
(ticket/"door-native-preparation-full-draft.patch").write_text("".join(unified_diff(old.splitlines(keepends=True),s.splitlines(keepends=True),fromfile="a/"+str(p),tofile="b/"+str(p))))
s = baseline
(ticket/"door-native-preparation-draft.patch").write_text("".join(unified_diff(old.splitlines(keepends=True),s.splitlines(keepends=True),fromfile="a/"+str(p),tofile="b/"+str(p))))
