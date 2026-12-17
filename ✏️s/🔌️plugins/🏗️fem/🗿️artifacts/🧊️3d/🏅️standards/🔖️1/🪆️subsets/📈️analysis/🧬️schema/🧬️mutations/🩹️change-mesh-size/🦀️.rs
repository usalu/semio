//! 🩹️ Sparse local mesh size intent and cold replay.
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::{snapshot::{Fem3dSnapshot, Fem3dSnapshotValue}, structure::FemMeshTarget};
use semio_s_artifact_fem_3d_diff::standards::v1::subsets::any::schema::diff::Fem3dDiff;
use semio_framework_value_derive::{FromValue, ToValue};
use protocol::{MutationKind, SemanticDescriptor};

/// 📏️ Only the authored local mesh-size fields.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct Fem3dMeshSizePatch {
    #[value(skip_serializing_if = "Option::is_none")]
    pub size: Option<f64>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub radius: Option<f64>,
    pub clear_radius: bool,
    #[value(skip_serializing_if = "Option::is_none")]
    #[dsl(statements, block)]
    pub target: Option<FemMeshTarget>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub point_x: Option<f64>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub point_y: Option<f64>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub point_z: Option<f64>,
}

/// 🩹️ Changes authored properties of one local mesh size.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
#[dsl(keyword = "change-mesh-size")]
pub struct ChangeMeshSize { pub id: String, pub patch: Fem3dMeshSizePatch }

impl<Op> MutationKind<Fem3dSnapshot, Op> for ChangeMeshSize where Op: protocol::Mutation<Fem3dSnapshot, Diff = Fem3dDiff> + From<ChangeMeshSize> {
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "change", entity: "mesh-size", kind: "change-mesh-size", record: "ChangedMeshSize" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel { semio_ui_locale::LocalizedLabel::native("Change mesh size", "Netzgröße ändern") }
    fn target(&self) -> Vec<String> { vec![self.id.clone()] }
}
impl ChangeMeshSize {
    fn diff(&self, base: &Fem3dSnapshotValue) -> protocol::MutationOutcome<Fem3dDiff> {
        let Some(mut mesh) = base.mesh.clone() else { return protocol::MutationOutcome::error("mutation.target-missing", "Mesh size does not exist.", [self.id.clone()]); };
        let Some(row) = mesh.sizes.iter_mut().find(|row| row.id == self.id) else { return protocol::MutationOutcome::error("mutation.target-missing", "Mesh size does not exist.", [self.id.clone()]); };
        let p = &self.patch;
        let axes = p.point_x.is_some() || p.point_y.is_some() || p.point_z.is_some();
        if p.clear_radius && p.radius.is_some() || axes && p.target.is_some() { return protocol::MutationOutcome::fatal("mutation.invariant", "Conflicting mesh size fields.", [self.id.clone()]); }
        if let Some(size) = p.size { row.size = size; }
        if p.clear_radius { row.radius = None; } else if let Some(radius) = p.radius { row.radius = Some(radius); }
        if let Some(target) = &p.target { *row.target = target.clone(); }
        if axes {
            let FemMeshTarget::Point { at } = row.target.as_mut() else { return protocol::MutationOutcome::error("mutation.target-kind", "Point coordinates require a point target.", [self.id.clone()]); };
            if let Some(x) = p.point_x { at[0] = x; }
            if let Some(y) = p.point_y { at[1] = y; }
            if let Some(z) = p.point_z { at[2] = z; }
        }
        if let Some(breach) = semio_s_artifact_fem_3d_guards::standards::v1::subsets::any::schema::guards::mesh_breach(&mesh, base) { return protocol::MutationOutcome::fatal("mutation.invariant", breach, [self.id.clone()]); }
        if base.mesh.as_ref() == Some(&mesh) { return protocol::MutationOutcome::empty().warning("mutation.no-op", "Mesh size is unchanged."); }
        protocol::MutationOutcome::new(Fem3dDiff { mesh: Some(mesh), ..Default::default() })
    }
}
impl<Op> protocol::ColdMutationKind<Fem3dSnapshotValue, Op> for ChangeMeshSize where Op: protocol::ColdMutation<Fem3dSnapshotValue, ReferenceDiff = Fem3dDiff> + From<ChangeMeshSize> {
    fn diff(&self, base: &Fem3dSnapshotValue) -> protocol::MutationOutcome<Fem3dDiff> { self.diff(base) }
    fn inverse(&self, base: &Fem3dSnapshotValue) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        if self.diff(base).diff().mesh.is_none() { return Ok(Vec::new()); }
        let row = base.mesh.as_ref().and_then(|mesh| mesh.sizes.iter().find(|row| row.id == self.id)).unwrap();
        let p = &self.patch;
        let at = match row.target.as_ref() { FemMeshTarget::Point { at } => Some(*at), _ => None };
        Ok(vec![Op::from(ChangeMeshSize { id: self.id.clone(), patch: Fem3dMeshSizePatch {
            size: p.size.map(|_| row.size),
            radius: if p.radius.is_some() || p.clear_radius { row.radius } else { None },
            clear_radius: (p.radius.is_some() || p.clear_radius) && row.radius.is_none(),
            target: p.target.as_ref().map(|_| row.target.as_ref().clone()),
            point_x: p.point_x.and_then(|_| at.map(|a| a[0])),
            point_y: p.point_y.and_then(|_| at.map(|a| a[1])),
            point_z: p.point_z.and_then(|_| at.map(|a| a[2])),
        } })])
    }
}
