//! 📤️ Process 3d play app commands — shell effects: model export/import round-trips through the host.

use semio_s_artifact_process_process3d_config::{Process3dConfig, Process3dConfigMutation};
use semio_s_artifact_process_process3d_io::{export_process3d_model, import_process3d_model, Process3dLoss};
use semio_s_artifact_process_process3d_mutations::Process3dMutation;
use semio_s_artifact_process_process3d_model::snapshot::Process3dSnapshot;
use semio_framework::kernel::Effect;
use semio_framework::DslValue;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, FaultCode, FaultOrigin};
use semio_framework_value_derive::{FromValue, ToValue};

/// 📣️ One notice per loss, in the language of the view that asked.
fn loss_notices(losses: &[Process3dLoss], locale: semio_ui_locale::Locale) -> impl Iterator<Item = Effect> + '_ {
    losses.iter().map(move |loss| Effect::Notify { message: semio_s_artifact_process_process3d_kit::process3d_notice_text(loss.code, &loss.params, locale) })
}

//#region 🔖️ExportModel
pub mod export_model {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "export-model")]
    pub struct ExportModel {
        pub format: String,
    }

    pub fn handle(
        payload: &ExportModel,
        doc: &ArtifactView<'_, Process3dSnapshot>,
        cfg: &ConfigView<'_, Process3dConfig>,
        ctx: &mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx,
    ) -> Result<Emit<Process3dMutation, Process3dConfigMutation>, Fault> {
        match export_process3d_model(doc.snapshot, cfg.snapshot.resolved_up_to, &payload.format).map_err(|error| Fault::new(FaultOrigin::App, FaultCode::new("process3d.media.export"), error))? {
            Some(export) => {
                let mut effects = vec![Effect::DownloadMediaExport {
                    filename: export.filename,
                    mime_type: export.mime_type,
                    data: match export.data {
                        DslValue::String(text) => text,
                        other => semio_framework_pack_json::to_json_string(&other),
                    },
                    encoding: export.encoding,
                }];
                effects.extend(loss_notices(&export.losses, ctx.locale()));
                Ok(Emit { effects, ..Default::default() })
            }
            None => Ok(Emit::default()),
        }
    }
}
//#endregion 🔖️ExportModel

//#region 🔖️LoadModelRequest
pub mod load_model_request {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "load-model-request")]
    pub struct LoadModelRequest {}

    pub fn handle(
        _payload: &LoadModelRequest,
        _doc: &ArtifactView<'_, Process3dSnapshot>,
        _cfg: &ConfigView<'_, Process3dConfig>,
        _ctx: &mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx,
    ) -> Result<Emit<Process3dMutation, Process3dConfigMutation>, Fault> {
        Ok(Emit::effect(Effect::RequestFileOpen {
            req: semio_plugin::RequestId(111),
            accept: semio_s_artifact_process_process3d_io::process3d_model_import_accept(),
            read_as: Some("dataUrl".into()),
            import_action: "importModelFile".into(),
            multiple: false,
            args: None,
            max_file_bytes: Some(semio_s_artifact_process_process3d_io::PROCESS3D_MODEL_FILE_BYTES),
        }))
    }
}
//#endregion 🔖️LoadModelRequest

//#region 🔖️ImportModelFile
pub mod import_model_file {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "import-model-file")]
    pub struct ImportModelFile {
        pub name: String,
        pub payload: String,
    }

    /// 📤️ Importing a model file replaces the whole document (stock geometry + a cleared timeline),
    /// which has no in-history mutation (see `📓️taxonomy.md`'s forbidden vocabulary), so this routes
    /// through `editor::process3d::reset_process3d_document_effect` (a `Effect::LoadDocument`).
    pub fn handle(
        payload: &ImportModelFile,
        _doc: &ArtifactView<'_, Process3dSnapshot>,
        _cfg: &ConfigView<'_, Process3dConfig>,
        ctx: &mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx,
    ) -> Result<Emit<Process3dMutation, Process3dConfigMutation>, Fault> {
        match import_process3d_model(&payload.name.to_ascii_lowercase(), &payload.payload) {
            Ok(import) => {
                let mut effects = vec![semio_s_artifact_process_process3d_kit::reset_process3d_document_effect(&import.snapshot)];
                effects.extend(loss_notices(&import.losses, ctx.locale()));
                Ok(Emit { effects, ..Default::default() })
            }
            Err(error) => Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("process3d.media.import"), error.to_string())),
        }
    }
}
//#endregion 🔖️ImportModelFile
