from pathlib import Path
from difflib import unified_diff
root=Path.cwd();ticket=Path(__file__).parent
p=Path("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧱️surface/🪟️compound-vertices/🧳️native/↩️inverse/🦀️.rs")
old=(root/p).read_text(); s=old

def change(a,b):
 global s
 assert s.count(a)==1,(a[:120],s.count(a));s=s.replace(a,b,1)
change("use super::CompoundApertureVertices;", "use super::{CompoundApertureVertices, CompoundOpeningKind};")
anchor="/// 🪟️ Prepares one original aperture ring under its exact retained row authority."
traits=r'''/// 🧾️ Reads exact original fields from one retained opening family.
pub trait HistoricalOpening: Send + Sync + 'static {
    fn identity(&self) -> crate::model::EntityId;
    fn kind() -> CompoundOpeningKind;
    fn vertices(&self) -> &Vertices;
    fn scalars(&self) -> [f64; 3];
}
impl HistoricalOpening for crate::snapshot::state::StateFenestration {
    fn identity(&self) -> crate::model::EntityId { self.id }
    fn kind() -> CompoundOpeningKind { CompoundOpeningKind::Window }
    fn vertices(&self) -> &Vertices { self.vertices_m.get() }
    fn scalars(&self) -> [f64; 3] { [self.area_m2, self.height_m, self.sill_height_m] }
}
impl HistoricalOpening for crate::snapshot::state::StateDoor {
    fn identity(&self) -> crate::model::EntityId { self.id }
    fn kind() -> CompoundOpeningKind { CompoundOpeningKind::Door }
    fn vertices(&self) -> &Vertices { self.vertices_m.get() }
    fn scalars(&self) -> [f64; 3] { [self.area_m2, self.height_m, self.sill_height_m] }
}

'''
change(anchor,traits+anchor)
change("    original: Bound,\n    vertices:","    original: Bound,\n    mask: [bool; 3],\n    vertices:")
change("pub fn new() -> Self { Self { original: Default::default(), vertices:","pub fn new(mask: [bool; 3]) -> Self { Self { original: Default::default(), mask, vertices:")
change("fn source<'a>(row: RetainedCloneRef<'a, crate::snapshot::state::StateFenestration>) -> RetainedCloneRef<'a, Vertices> { row.project(0, |value| value.vertices_m.get()) }", "fn source<'a, R: HistoricalOpening>(row: RetainedCloneRef<'a, R>) -> RetainedCloneRef<'a, Vertices> { row.project(0, |value| value.vertices()) }")
assert s.count("pub fn quote(&self, row: RetainedCloneRef<'_, crate::snapshot::state::StateFenestration>, body:")==2
s=s.replace("pub fn quote(&self, row: RetainedCloneRef<'_, crate::snapshot::state::StateFenestration>, body:","pub fn quote<R: HistoricalOpening>(&self, row: RetainedCloneRef<'_, R>, body:",1)
assert s.count("pub fn advance_reply<'r>(&mut self, row: RetainedCloneRef<'_, crate::snapshot::state::StateFenestration>, body:")==2
s=s.replace("pub fn advance_reply<'r>(&mut self, row: RetainedCloneRef<'_, crate::snapshot::state::StateFenestration>, body:","pub fn advance_reply<'r, R: HistoricalOpening>(&mut self, row: RetainedCloneRef<'_, R>, body:",1)
change("self.item.set(CompoundApertureVertices { id: row.get().id, new_vertices_m: vertices });", """let original = row.get().scalars();
                    self.item.set(CompoundApertureVertices { kind: R::kind(), id: row.get().identity(), new_vertices_m: vertices, new_area_m2: self.mask[0].then_some(original[0]), new_height_m: self.mask[1].then_some(original[1]), new_sill_height_m: self.mask[2].then_some(original[2]) });""")
change("pub fn quote(&self, row: RetainedCloneRef<'_, crate::snapshot::state::StateFenestration>, body:","pub fn quote<R: HistoricalOpening>(&self, row: RetainedCloneRef<'_, R>, mask: [bool; 3], body:")
change("if self.phase < 4 { if let Some(history) = self.history.as_ref() { row.check_binding(&history.original.0)?; } }", "if self.phase < 4 { if let Some(history) = self.history.as_ref() { row.check_binding(&history.original.0)?; if history.mask != mask { return Err(invalid()); } } }")
change("pub fn advance_reply<'r>(&mut self, row: RetainedCloneRef<'_, crate::snapshot::state::StateFenestration>, body:","pub fn advance_reply<'r, R: HistoricalOpening>(&mut self, row: RetainedCloneRef<'_, R>, mask: [bool; 3], body:")
change("if recover && self.phase < 4 { if let Some(history) = self.history.as_ref() { row.check_binding(&history.original.0)?; } }", "if recover && self.phase < 4 { if let Some(history) = self.history.as_ref() { row.check_binding(&history.original.0)?; if history.mask != mask { return Err(invalid()); } } }")
assert s.count("Some(self.quote(row, body, max))")==2
i=s.rfind("Some(self.quote(row, body, max))");s=s[:i]+s[i:].replace("Some(self.quote(row, body, max))", "Some(self.quote(row, mask, body, max))",1)
change("HistoricalAperture::new()", "HistoricalAperture::new(mask)")
change("CompoundApertureVertices { id: crate::model::EntityId(7), new_vertices_m: vec![[0.0, 0.0, 0.0]] }", "CompoundApertureVertices { kind: CompoundOpeningKind::Door, id: crate::model::EntityId(7), new_vertices_m: vec![[0.0, 0.0, 0.0]], new_area_m2: Some(1.0), new_height_m: None, new_sill_height_m: None }")
change("CompoundApertureVertices { id: crate::model::EntityId(id), new_vertices_m: vec![[id as f64, 0.0, 0.0]] }", "CompoundApertureVertices { kind: if id % 2 == 0 { CompoundOpeningKind::Window } else { CompoundOpeningKind::Door }, id: crate::model::EntityId(id), new_vertices_m: vec![[id as f64, 0.0, 0.0]], new_area_m2: Some(id as f64), new_height_m: None, new_sill_height_m: None }")
change("for (index, row) in rows.iter().enumerate() { assert_eq!(row.id.0 as usize, index); }", "for (index, row) in rows.iter().enumerate() { assert_eq!(row.id.0 as usize, index); assert_eq!(row.kind, if index % 2 == 0 { CompoundOpeningKind::Window } else { CompoundOpeningKind::Door }); assert_eq!(row.new_area_m2, Some(index as f64)); assert_eq!(row.new_height_m, None); }")
(ticket/"door-native-inverse-draft.patch").write_text("".join(unified_diff(old.splitlines(keepends=True),s.splitlines(keepends=True),fromfile="a/"+str(p),tofile="b/"+str(p))))
