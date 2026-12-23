//! 📤️ Fem2d play app commands — files in and out: `exportMedia` answers a `DownloadMediaExport`, `loadMediaRequest` a `RequestFileOpen` the shell answers
//! with `importMediaFile`, which replaces the document with what the file holds. The formats live in `🚪️io`; what a format cannot hold is named to the user.

use semio_s_artifact_fem_2d_io::files::{download_effect, notify_effect, open_effect, opened_bytes, Notice};
use semio_s_artifact_fem_2d_io::standards::v1::subsets::any::io::exchange::{export_file, import_file, IMPORT_EXTENSIONS};
use semio_s_artifact_fem_2d_io::standards::v1::subsets::any::io::reset_document_effect;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshot;
use semio_s_artifact_fem_2d_mutations::standards::v1::subsets::any::schema::mutations::Fem2dMutation;
use semio_framework_value_derive::FromValue;
use semio_framework_value_derive::ToValue;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, NoConfig, NoConfigMutation, ViewModel};
use semio_ui_locale::Locale;

/// 📣️ A refused conversion: a notice in the window's language, or a fault where no window can show one.
fn refused(notice: Notice, view: Option<&ViewModel>) -> Result<Emit<Fem2dMutation, NoConfigMutation>, Fault> {
    match view.and_then(|view| notify_effect(std::slice::from_ref(&notice), view.locale == Locale::De)) {
        Some(effect) => Ok(Emit::effect(effect)),
        None => Err(Fault::from(format!("{}: {}", notice.code.0, notice.text.en))),
    }
}

//#region 🔖️ExportMedia
pub mod export_media {
    use super::*;

    #[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "export-media")]
    pub struct ExportMedia {
        pub format: String,
    }

    pub fn handle(payload: &ExportMedia, doc: &ArtifactView<'_, Fem2dSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<Fem2dMutation, NoConfigMutation>, Fault> {
        handle_in_view(payload, doc, None)
    }

    /// 📤️ The download, and in a window the notice of what the format does not hold.
    pub fn handle_in_view(payload: &ExportMedia, doc: &ArtifactView<'_, Fem2dSnapshot>, view: Option<&ViewModel>) -> Result<Emit<Fem2dMutation, NoConfigMutation>, Fault> {
        let file = match export_file(doc.snapshot, payload.format.trim()) {
            Ok(file) => file,
            Err(notice) => return refused(notice, view),
        };
        let notice = view.and_then(|view| notify_effect(&file.notices, view.locale == Locale::De));
        let mut emit = Emit::effect(download_effect(file));
        emit.effects.extend(notice);
        Ok(emit)
    }
}
//#endregion 🔖️ExportMedia

//#region 🔖️LoadMediaRequest
pub mod load_media_request {
    use super::*;

    #[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "load-media-request")]
    pub struct LoadMediaRequest {}

    pub fn handle(_payload: &LoadMediaRequest, _doc: &ArtifactView<'_, Fem2dSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<Fem2dMutation, NoConfigMutation>, Fault> {
        Ok(Emit::effect(open_effect(&IMPORT_EXTENSIONS)))
    }
}
//#endregion 🔖️LoadMediaRequest

//#region 🔖️ImportMediaFile
pub mod import_media_file {
    use super::*;

    #[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "import-media-file")]
    pub struct ImportMediaFile {
        pub name: String,
        pub payload: String,
    }

    pub fn handle(payload: &ImportMediaFile, doc: &ArtifactView<'_, Fem2dSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<Fem2dMutation, NoConfigMutation>, Fault> {
        handle_in_view(payload, doc, None)
    }

    /// 📥️ Replaces the document with the imported model outside undo history, the way loading an example does.
    pub fn handle_in_view(payload: &ImportMediaFile, doc: &ArtifactView<'_, Fem2dSnapshot>, view: Option<&ViewModel>) -> Result<Emit<Fem2dMutation, NoConfigMutation>, Fault> {
        let imported = opened_bytes(&payload.payload).and_then(|bytes| import_file(doc.snapshot, &payload.name, &bytes));
        let (document, notices) = match imported {
            Ok(imported) => imported,
            Err(notice) => return refused(notice, view),
        };
        let mut effects = vec![reset_document_effect(&document)];
        effects.extend(view.and_then(|view| notify_effect(&notices, view.locale == Locale::De)));
        if let Some(operation) = doc.operation_optional() {
            semio_plugin::begin_supersede(operation.app_instance_id);
        }
        <Fem2dSnapshot as semio_framework_value::FromValue>::retire_decoded(document);
        Ok(Emit { effects, ..Default::default() })
    }
}
//#endregion 🔖️ImportMediaFile
