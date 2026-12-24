//! 🛫️ Removes one named construction plane.
use semio_s_artifact_cad_cad_model::{snapshot::CadSnapshot};
use semio_s_artifact_cad_cad_model_diff::{CadDiff, CadConstructionPlanesDelta};
use protocol::MutationKind;

/// 🛫️ Removes one named construction plane.
#[derive(Clone, Debug, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, dsl::MutationLeaf, semio_framework_value_derive::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "delete-construction-plane")]
pub struct DeleteConstructionPlane {
    pub plane_id: String,
}

impl<Op> MutationKind<CadSnapshot, Op> for DeleteConstructionPlane
where
    Op: protocol::Mutation<CadSnapshot, Diff = CadDiff> + From<crate::create_construction_plane::CreateConstructionPlane>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "delete", entity: "construction-plane", kind: "delete-construction-plane", record: "DeletedConstructionPlane" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Delete plane", "Ebene löschen")
    }
    fn target(&self) -> Vec<String> {
        vec![self.plane_id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<CadSnapshot, Op> for DeleteConstructionPlane
where
    Op: protocol::ColdMutation<CadSnapshot, ReferenceDiff = CadDiff> + From<crate::create_construction_plane::CreateConstructionPlane>,
{
    fn diff(&self, base: &CadSnapshot) -> protocol::MutationOutcome<CadDiff> {
        let Some(index) = base.construction_planes.iter().position(|row| row.id == self.plane_id) else {
            return protocol::MutationOutcome::error("mutation.target-missing", format!("Plane \"{}\" does not exist.", self.plane_id), [self.plane_id.clone()]);
        };
        protocol::MutationOutcome::new(CadDiff { construction_planes: Some(CadConstructionPlanesDelta::removal(&base.construction_planes, index)), ..Default::default() })
    }
    fn inverse(&self, base: &CadSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        Ok(base.construction_planes.iter().enumerate().find(|(_, row)| row.id == self.plane_id).map(|(index, row)| vec![Op::from(crate::create_construction_plane::CreateConstructionPlane { plane: row.clone(), index: u32::try_from(index).ok() })]).unwrap_or_default())
    }
}
