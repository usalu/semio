//! 🧭️ Moves the read-only viewer to another screen or part of the form; only viewer configuration changes.
use crate::forms_config::{FormsConfig, FormsConfigMutation, SetViewPosition};
use crate::viewer::forms::walkthrough::move_viewer;
use crate::FormsSnapshot;
use semio_framework_value::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Fault, ViewEmit};

#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "go-to-view-page")]
pub struct GoToViewPage {
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub screen: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
}

pub fn handle(payload: &GoToViewPage, _doc: &ArtifactView<'_, FormsSnapshot>, cfg: &ConfigView<'_, FormsConfig>) -> Result<ViewEmit<FormsConfigMutation>, Fault> {
    let (screen, page) = move_viewer((cfg.snapshot.viewer_screen, cfg.snapshot.viewer_page), payload.screen.as_deref(), payload.page.as_deref(), payload.value.as_deref());
    Ok(ViewEmit::config(vec![FormsConfigMutation::SetViewPosition(SetViewPosition { screen, page })]))
}
