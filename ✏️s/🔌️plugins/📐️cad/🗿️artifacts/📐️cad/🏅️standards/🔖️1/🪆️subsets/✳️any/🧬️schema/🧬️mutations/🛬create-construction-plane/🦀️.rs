//! 🛬️ Adds one named construction plane, at `index` or at the end.
use semio_s_artifact_cad_cad_model::{snapshot::CadSnapshot, snapshot::CadConstructionPlane};
use semio_s_artifact_cad_cad_model_diff::{CadDiff, CadConstructionPlanesDelta};
use protocol::MutationKind;

/// 🛬️ Adds one named construction plane, at `index` or at the end.
#[derive(Clone, Debug, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, dsl::MutationLeaf, semio_framework_value_derive::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "create-construction-plane")]
pub struct CreateConstructionPlane {
    #[dsl(block)]
    pub plane: CadConstructionPlane,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub index: Option<u32>,
}

impl<Op> MutationKind<CadSnapshot, Op> for CreateConstructionPlane
where
    Op: protocol::Mutation<CadSnapshot, Diff = CadDiff> + From<crate::delete_construction_plane::DeleteConstructionPlane>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "create", entity: "construction-plane", kind: "create-construction-plane", record: "CreatedConstructionPlane" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Create plane \"{}\"", self.plane.label), &format!("Ebene \"{}\" erstellen", self.plane.label))
    }
    fn target(&self) -> Vec<String> {
        vec![self.plane.id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<CadSnapshot, Op> for CreateConstructionPlane
where
    Op: protocol::ColdMutation<CadSnapshot, ReferenceDiff = CadDiff> + From<crate::delete_construction_plane::DeleteConstructionPlane>,
{
    fn diff(&self, base: &CadSnapshot) -> protocol::MutationOutcome<CadDiff> {
        if base.construction_planes.iter().any(|row| row.id == self.plane.id) {
            return protocol::MutationOutcome::fatal("mutation.duplicate-id", format!("Plane \"{}\" already exists.", self.plane.id), [self.plane.id.clone()]);
        }
        let index = self.index.map_or(base.construction_planes.len(), |index| index as usize);
        if let Some(reason) = crate::create_construction_plane::refusal(&self.plane).or_else(|| (index > base.construction_planes.len()).then(|| format!("Insertion index {index} exceeds the {} planes.", base.construction_planes.len()))) {
            return protocol::MutationOutcome::fatal("mutation.invariant", reason, [self.plane.id.clone()]);
        }
        protocol::MutationOutcome::new(CadDiff { construction_planes: Some(CadConstructionPlanesDelta::insertion(index, self.plane.clone())), ..Default::default() })
    }
    fn inverse(&self, _base: &CadSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        Ok(vec![Op::from(crate::delete_construction_plane::DeleteConstructionPlane { plane_id: self.plane.id.clone() })])
    }
}

/// 🛡️ Why `plane` cannot be part of a document: an empty or reserved id, a non-finite origin, or axes that are not orthonormal.
pub fn refusal(plane: &CadConstructionPlane) -> Option<String> {
    if plane.id.is_empty() || plane.id.starts_with("world.") {
        return Some(format!("\"{}\" is not a free plane id.", plane.id));
    }
    let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let finite = plane.origin.iter().chain(&plane.x_axis).chain(&plane.y_axis).all(|component| component.is_finite());
    let orthonormal = (dot(plane.x_axis, plane.x_axis) - 1.0).abs() < 1e-6 && (dot(plane.y_axis, plane.y_axis) - 1.0).abs() < 1e-6 && dot(plane.x_axis, plane.y_axis).abs() < 1e-6;
    (!finite || !orthonormal).then(|| "A construction plane needs a finite origin and two orthonormal axes.".into())
}
