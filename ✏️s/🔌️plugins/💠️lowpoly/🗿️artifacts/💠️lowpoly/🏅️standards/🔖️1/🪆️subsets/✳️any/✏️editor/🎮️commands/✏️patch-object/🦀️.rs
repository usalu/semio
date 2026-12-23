//! ✏️ Lowpoly play app command — patches a scalar field (name / smooth shading) on an object. A lone
//! command in its group, so (per TEMPLATE.md §5.7's `module_inception` rule) the payload lives directly
//! at this file's top level rather than in a same-named inner `pub mod`.

use semio_s_artifact_lowpoly_lowpoly_config::{LowpolyConfig, LowpolyConfigMutation};
use semio_s_artifact_lowpoly_lowpoly_view::editor::lowpoly::session::LowpolyScratch;
use semio_s_artifact_lowpoly_lowpoly_mut_objects::rename_object::RenameObject;
use semio_s_artifact_lowpoly_lowpoly_mutations::LowpolyMutation;
use semio_s_artifact_lowpoly_lowpoly_model::faults::LowpolyFaultKind;
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
#[cfg(test)]
use serde::{Deserialize, Serialize};

//#region 🔖️PatchObject
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
#[cfg_attr(test, derive(Serialize, Deserialize))]
#[dsl(keyword = "patch-object")]
pub struct PatchObject {
    pub object_id: String,
    pub field: String,
    pub value_json: Option<String>,
}

pub fn handle(payload: &PatchObject, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
    let value = payload.value_json.as_deref().and_then(|json| semio_framework_pack_json::from_json_str::<semio_framework_value::DslValue>(json, semio_framework_pack_json::JsonMemberPolicy::Reject).ok());
    let object = doc.snapshot.objects.iter().find(|object| object.id == payload.object_id).ok_or_else(|| LowpolyFaultKind::ObjectMissing.fault(payload.object_id.clone()))?;
    match payload.field.as_str() {
        "name" => {
            let name = value.as_ref().and_then(|entry| entry.as_str()).map(str::trim).filter(|name| !name.is_empty()).ok_or_else(|| LowpolyFaultKind::OperationRefused.fault("a name is a non-empty text"))?;
            if name == object.name {
                return Err(LowpolyFaultKind::NothingChanged.fault("the object already has this name"));
            }
            Ok(Emit::mutations(vec![LowpolyMutation::RenameObject(RenameObject { id: payload.object_id.clone(), new_name: name.to_string() })]))
        }
        "smoothShading" => {
            let smooth = value.as_ref().and_then(|entry| entry.as_bool()).unwrap_or(!object.smooth_shading);
            crate::mesh_edit::set_object_shading(doc, cfg, ctx, object, smooth)
        }
        field => Err(LowpolyFaultKind::OperationRefused.fault(format!("objects have no field {field:?}"))),
    }
}
//#endregion 🔖️PatchObject

//#region 🧪️Tests
//#endregion 🧪️Tests
