//! 🧩️ Typed region field intent shared by local edits, replay and collaboration.
use semio_s_artifact_fem_2d_diff::standards::v1::subsets::any::schema::diff::Fem2dRegionPatch;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshot;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshotValue;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemRegion;
use protocol::MutationKind;
use protocol::SemanticDescriptor;
use protocol::ColdMutationKind;
use semio_framework_value_derive::FromValue;
use semio_framework_value_derive::ToValue;

/// 📍️ Moves one boundary vertex, stating the vertex and both neighbours it was aimed at; ring 0 is the outline, ring `n` the opening `n - 1`.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct Fem2dBoundaryPointEdit {
    pub ring: u32,
    pub vertex: u32,
    pub previous: [f64; 2],
    pub from: [f64; 2],
    pub next: [f64; 2],
    pub to: [f64; 2],
}

impl Fem2dBoundaryPointEdit {
    /// 🎯️ Aims an edit at one existing vertex, initially leaving it in place.
    pub fn new(region: &FemRegion, ring: usize, vertex: usize, point: [f64; 2]) -> Option<Self> {
        let points = if ring == 0 { &region.outline } else { region.holes.get(ring - 1)? };
        let from = *points.get(vertex)?;
        Some(Self { ring: ring as u32, vertex: vertex as u32, previous: points[(vertex + points.len() - 1) % points.len()], from, next: points[(vertex + 1) % points.len()], to: point })
    }
}

/// ➕️ Inserts a vertex at `index`, or removes the one there, stating the ring size and neighbours it was aimed at.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct Fem2dBoundaryVertexEdit {
    pub ring: u32,
    pub index: u32,
    pub insert: bool,
    pub point: [f64; 2],
    pub count: u32,
    pub previous: [f64; 2],
    pub next: [f64; 2],
}

/// 🩹️ Changes only supplied properties of an existing region, or exactly one aimed boundary vertex.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
#[dsl(keyword = "change-region")]
pub struct ChangeRegion {
    pub id: String,
    pub patch: Fem2dRegionPatch,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub boundary_point: Option<Fem2dBoundaryPointEdit>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub boundary_vertex: Option<Fem2dBoundaryVertexEdit>,
}

impl ChangeRegion {
    /// 🏷️ A plain field change.
    pub fn fields(id: String, patch: Fem2dRegionPatch) -> Self {
        Self { id, patch, boundary_point: None, boundary_vertex: None }
    }

    /// 🧮️ The field patch this intent means on `region`; refused when a boundary edit is mixed with other changes or its aim drifted.
    pub fn effective_patch(&self, region: &FemRegion) -> Result<Fem2dRegionPatch, (&'static str, &'static str)> {
        let ring = match (&self.boundary_point, &self.boundary_vertex) {
            (None, None) => return Ok(self.patch.clone()),
            (Some(edit), None) => edit.ring as usize,
            (None, Some(edit)) => edit.ring as usize,
            (Some(_), Some(_)) => return Err(("mutation.invariant", "carries two boundary edits")),
        };
        if self.patch != Fem2dRegionPatch::default() {
            return Err(("mutation.invariant", "mixes a boundary edit with field changes"));
        }
        let drifted = ("mutation.precondition-drifted", "has a boundary that changed since the edit was aimed");
        let mut outline = region.outline.clone();
        let mut holes = region.holes.clone();
        let points = if ring == 0 { &mut outline } else { holes.get_mut(ring - 1).ok_or(drifted)? };
        let len = points.len();
        if let Some(edit) = &self.boundary_point {
            let at = edit.vertex as usize;
            if at >= len || points[(at + len - 1) % len] != edit.previous || points[at] != edit.from || points[(at + 1) % len] != edit.next {
                return Err(drifted);
            }
            points[at] = edit.to;
        }
        if let Some(edit) = &self.boundary_vertex {
            let at = edit.index as usize;
            let after = if edit.insert { at } else { at + 1 };
            if len == 0 || edit.count as usize != len || at > len || (at == len && !edit.insert) || points[(at + len - 1) % len] != edit.previous || points[after % len] != edit.next {
                return Err(drifted);
            }
            if edit.insert {
                points.insert(at, edit.point);
            } else if points[at] == edit.point {
                points.remove(at);
            } else {
                return Err(drifted);
            }
        }
        Ok(if ring == 0 { Fem2dRegionPatch { outline: Some(outline), ..Default::default() } } else { Fem2dRegionPatch { holes: Some(holes), ..Default::default() } })
    }
}

impl<Op> MutationKind<Fem2dSnapshot, Op> for ChangeRegion where Op: protocol::Mutation<Fem2dSnapshot, Diff = semio_s_artifact_fem_2d_diff::standards::v1::subsets::any::schema::diff::Fem2dDiff> + From<ChangeRegion> {
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "change", entity: "region", kind: "change-region", record: "ChangedRegion" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Change region \"{}\"", self.id), &format!("Region \"{}\" ändern", self.id))
    }
    fn target(&self) -> Vec<String> { vec![self.id.clone()] }
}
impl<Op> protocol::ColdMutationKind<Fem2dSnapshotValue, Op> for ChangeRegion where Op: protocol::ColdMutation<Fem2dSnapshotValue, ReferenceDiff = semio_s_artifact_fem_2d_diff::standards::v1::subsets::any::schema::diff::Fem2dDiff> + From<ChangeRegion> {
    fn diff(&self, base: &Fem2dSnapshotValue) -> protocol::MutationOutcome<semio_s_artifact_fem_2d_diff::standards::v1::subsets::any::schema::diff::Fem2dDiff> { super::diff::diff(self, base) }

    fn inverse(&self, base: &Fem2dSnapshotValue) -> Result<Vec<Op>, semio_framework_value::ValueError> { super::inverse::inverse(self, base) }
}
