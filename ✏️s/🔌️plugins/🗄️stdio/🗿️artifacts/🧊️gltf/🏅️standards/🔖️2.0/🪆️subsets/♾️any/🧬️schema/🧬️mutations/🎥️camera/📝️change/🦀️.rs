//! 🧬️ Direct change-camera mutation owner: payload, validation, typed diff, inverse, and outcomes.
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::diff::*;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::*;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfSnapshot;
use crate::standards::v2_0::subsets::any::schema::modules::mutation_support::top_level::rejection_outcome;
use crate::standards::v2_0::subsets::any::schema::modules::mutation_support::top_level::GltfTopLevelMutationRejection;
use crate::standards::v2_0::subsets::any::schema::modules::mutation_support::structure_geometry::checked_index;

pub const ID: &str = "s.stdio.gltf.mutation.change-camera.v1";


#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct GltfChangeCameraPayload {
    pub camera: usize,
    pub name: Option<String>,
    pub projection: GltfCameraProjection,
}

/// 🗺️ Validates the request against `base` and answers the sparse change, empty when nothing differs.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn plan(p: &GltfChangeCameraPayload, base: &GltfSnapshot) -> Result<GltfDiff, GltfTopLevelMutationRejection> {
    checked_index(p.camera, base.document.cameras.len(), "document/cameras")?;
    let current = &base.document.cameras[p.camera];
    let next = GltfCamera { name: p.name.clone(), projection: p.projection.clone(), ..current.clone() };
    Ok(GltfDiff { cameras: (current != &next).then(|| GltfCollectionDiff { removed: Vec::new(), modified: vec![GltfModified { index: p.camera, diff: next }], added: Vec::new(), amended: Vec::new() }), ..Default::default() })
}

/// ↩️ The mutations that restore `base`, applied last to first.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn inverse<Op>(p: &GltfChangeCameraPayload, base: &GltfSnapshot) -> Vec<Op>
where
    Op: From<crate::standards::v2_0::subsets::any::schema::mutations::change_camera::ChangeCameraMutation>,
{
    if !matches!(plan(p, base), Ok(diff) if diff != GltfDiff::default()) {
        return Vec::new();
    }
    vec![mutation(GltfChangeCameraPayload { camera: p.camera, name: base.document.cameras[p.camera].name.clone(), projection: base.document.cameras[p.camera].projection.clone() })]
}

//#region 🧬️DirectMutation
#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, dsl::MutationLeaf, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol, payload = Apply)]
#[value(tag = "phase", content = "value", rename_all = "camelCase")]
pub enum ChangeCameraMutation {
    Apply(GltfChangeCameraPayload),
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn mutation<Op>(payload: GltfChangeCameraPayload) -> Op
where
    Op: From<crate::standards::v2_0::subsets::any::schema::mutations::change_camera::ChangeCameraMutation>,
{
    Op::from(ChangeCameraMutation::Apply(payload))
}

impl<Op> protocol::MutationKind<GltfSnapshot, Op> for ChangeCameraMutation
where
    Op: protocol::Mutation<GltfSnapshot, Diff = GltfDiff> + From<ChangeCameraMutation>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "change", entity: "camera", kind: "change-camera", record: "ChangedCamera" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Change Camera", "Kamera ändern")
    }

    fn target(&self) -> Vec<String> {
        vec!["change-camera".to_string()]
    }
}

impl<Op> protocol::ColdMutationKind<GltfSnapshot, Op> for ChangeCameraMutation
where
    Op: protocol::ColdMutation<GltfSnapshot, ReferenceDiff = GltfDiff> + From<ChangeCameraMutation>,
{
    fn diff(&self, base: &GltfSnapshot) -> protocol::MutationOutcome<GltfDiff> {
        match self {
            Self::Apply(payload) => match plan(payload, base) {
                Ok(diff) => protocol::MutationOutcome::new(diff),
                Err(error) => rejection_outcome(&error.code, &error.path, error.detail),
            },
        }
    }
    fn inverse(&self, base: &GltfSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        match self {
            Self::Apply(payload) => Ok(inverse(payload, base)),
        }
    }
}
//#endregion 🧬️DirectMutation
