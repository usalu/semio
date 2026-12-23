//! 📥️ `importModel`: without a file it asks the host for an IFC or model JSON file; with the file's text it replaces the document with that model through the load effect, outside undo history.

use semio_s_artifact_bim_model_dispatch_context::editor::bim::dispatch_context::BimDispatchCtx;
use semio_s_artifact_bim_model_io::standards::v1::subsets::any::io::import::read_model_file;
use semio_s_artifact_bim_model_kit::editor::bim::kit::fault;
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation;
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::BIM_MODEL_DOCUMENT_SCHEMA;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::io::binary::snapshot::encode;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_framework::kernel::UiDirtyScope;
use semio_plugin::{ArtifactView, ConfigView, Effect, Emit, Fault, RequestId};
use semio_s_artifact_bim_model_tests::editor::bim::config::{BimConfig, BimConfigMutation};
use value_derive::{FromValue, ToValue};

/// 🪪️ The action that asks for and takes the file.
pub const ACTION: &str = "importModel";
/// 📎️ The extensions of the files taken.
pub const ACCEPT: &str = ".ifc,.json";
/// 📏️ The largest file taken.
pub const MAXIMUM_BYTES: u32 = 64 * 1024 * 1024;

#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[dsl(keyword = "import-model")]
pub struct ImportModel {
    /// 📰️ The name of the picked file.
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// 📄️ The text of the picked file; absent to ask for one.
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub payload: Option<String>,
    /// 🔘️ The state a toggle that triggers the import reports; the import ignores it.
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub pressed: Option<bool>,
}

/// 🔁️ The whole-document replacement by `model`.
pub fn load_effect(model: &ModelSnapshot) -> Effect {
    let spr = semio_framework_async::poll::resolve_ready(store::os_store::text_format::empty_document_spr("bim", BIM_MODEL_DOCUMENT_SCHEMA));
    Effect::LoadDocument { pack: encode(model), spr }
}

pub fn handle(payload: &ImportModel, _doc: &ArtifactView<'_, ModelSnapshot>, _cfg: &ConfigView<'_, BimConfig>, _ctx: &mut BimDispatchCtx) -> Result<Emit<ModelMutation, BimConfigMutation>, Fault> {
    let Some(text) = &payload.payload else {
        let effect = Effect::RequestFileOpen { req: RequestId(0x6269_6d6d), accept: ACCEPT.into(), read_as: None, import_action: ACTION.into(), args: None, multiple: false, max_file_bytes: Some(MAXIMUM_BYTES) };
        return Ok(Emit { ui_scope: UiDirtyScope::None, ..Emit::effect(effect) });
    };
    let (model, notes) = read_model_file(text).map_err(|message| fault("bim.import.unreadable", format!("{}: {message}", payload.name.as_deref().unwrap_or("file"))))?;
    let mut emit = Emit::effect(load_effect(&model));
    if !notes.is_empty() {
        emit.effects.push(Effect::Notify { message: notes.join("\n") });
    }
    Ok(emit)
}
