//! 📏️ Changes one local mesh-size control by its id.

use protocol::{ColdMutationKind, MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_s_artifact_fem_2d_diff::standards::v1::subsets::any::schema::diff::Fem2dDiff;
use semio_s_artifact_fem_2d_guards::standards::v1::subsets::any::schema::guards::mesh_size_reference;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::{Fem2dSnapshot, Fem2dSnapshotValue};
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::{FemMeshSize, FemMeshTarget};

/// 🛠️ Only specified size, radius and destination fields are authored.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct Fem2dMeshSizePatch {
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<f64>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub radius: Option<f64>,
    #[value(default, skip_serializing_if = "std::ops::Not::not")]
    pub clear_radius: bool,
    #[dsl(statements, block)]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<FemMeshTarget>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub point_x: Option<f64>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub point_y: Option<f64>,
}

impl Fem2dMeshSizePatch {
    /// 🎯️ Applies the sparse patch to the live row and validates the resulting size.
    pub fn candidate(&self, before: &FemMeshSize) -> Result<FemMeshSize, String> {
        if self.radius.is_some() && self.clear_radius {
            return Err("A mesh size patch cannot both clear and set its radius.".into());
        }
        let shifts_point = self.point_x.is_some() || self.point_y.is_some();
        if self.target.is_some() && shifts_point {
            return Err("A mesh size patch cannot specify both a full target and point coordinates.".into());
        }
        let mut candidate = before.clone();
        if let Some(size) = self.size { candidate.size = size; }
        if self.clear_radius { candidate.radius = None; }
        if let Some(radius) = self.radius { candidate.radius = Some(radius); }
        if let Some(target) = &self.target {
            *candidate.target = target.clone();
        } else if shifts_point {
            let FemMeshTarget::Point { at } = candidate.target.as_mut() else {
                return Err("Point coordinates require a point mesh-size target.".into());
            };
            if let Some(x) = self.point_x { at[0] = x; }
            if let Some(y) = self.point_y { at[1] = y; }
        }
        match candidate.violation() {
            Some(message) => Err(message),
            None => Ok(candidate),
        }
    }

    fn inverse(&self, before: &FemMeshSize) -> Self {
        let changes_radius = self.radius.is_some() || self.clear_radius;
        let point = match before.target.as_ref() {
            FemMeshTarget::Point { at } => Some(*at),
            _ => None,
        };
        Self {
            size: self.size.map(|_| before.size),
            radius: changes_radius.then_some(before.radius).flatten(),
            clear_radius: changes_radius && before.radius.is_none(),
            target: self.target.as_ref().map(|_| before.target.as_ref().clone()),
            point_x: self.point_x.and_then(|_| point.map(|at| at[0])),
            point_y: self.point_y.and_then(|_| point.map(|at| at[1])),
        }
    }
}

/// 🩹️ Updates an existing control without touching analysis or other mesh-size rows.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
#[dsl(keyword = "change-mesh-size")]
pub struct ChangeMeshSize {
    pub id: String,
    #[dsl(block)]
    pub patch: Fem2dMeshSizePatch,
}

impl ChangeMeshSize {
    fn accepted<'a>(&self, base: &'a Fem2dSnapshotValue) -> Result<Option<(usize, &'a FemMeshSize, FemMeshSize)>, protocol::MutationOutcome<Fem2dDiff>> {
        let Some((index, before)) = base.mesh.as_ref().and_then(|mesh| mesh.sizes.iter().enumerate().find(|(_, row)| row.id == self.id)) else {
            return Err(protocol::MutationOutcome::error("mutation.target-missing", format!("Mesh size {:?} does not exist.", self.id), [self.id.clone()]));
        };
        let candidate = self.patch.candidate(before).map_err(|message| protocol::MutationOutcome::error("mutation.mesh-size-patch", message, [self.id.clone()]))?;
        if let Some(rejection) = mesh_size_reference(&candidate, base) { return Err(rejection); }
        Ok((&candidate != before).then_some((index, before, candidate)))
    }
}

impl<Op> MutationKind<Fem2dSnapshot, Op> for ChangeMeshSize
where
    Op: protocol::Mutation<Fem2dSnapshot, Diff = Fem2dDiff> + From<Self>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "change", entity: "mesh-size", kind: "change-mesh-size", record: "ChangedMeshSize" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Change mesh size", "Netzweite ändern")
    }

    fn target(&self) -> Vec<String> { vec![self.id.clone()] }
}

impl<Op> ColdMutationKind<Fem2dSnapshotValue, Op> for ChangeMeshSize
where
    Op: protocol::ColdMutation<Fem2dSnapshotValue, ReferenceDiff = Fem2dDiff> + From<Self>,
{
    fn diff(&self, base: &Fem2dSnapshotValue) -> protocol::MutationOutcome<Fem2dDiff> {
        match self.accepted(base) {
            Ok(Some((index, _, candidate))) => {
                let mut mesh = base.mesh.as_ref().expect("located mesh size").clone();
                mesh.sizes[index] = candidate;
                protocol::MutationOutcome::new(Fem2dDiff { mesh: Some(mesh), ..Default::default() })
            }
            Ok(None) => protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Mesh size {:?} already has the supplied values.", self.id)),
            Err(rejection) => rejection,
        }
    }

    fn inverse(&self, base: &Fem2dSnapshotValue) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        Ok(match self.accepted(base) {
            Ok(Some((_, before, _))) => vec![Op::from(Self { id: self.id.clone(), patch: self.patch.inverse(before) })],
            _ => Vec::new(),
        })
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
