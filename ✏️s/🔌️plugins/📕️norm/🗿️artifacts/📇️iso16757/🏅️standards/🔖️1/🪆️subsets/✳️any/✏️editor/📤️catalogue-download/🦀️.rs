//! 📤️ The IFC4 download of the whole catalogue: its job registration, its refusals and the row that starts it.

use crate::{DOCUMENT_SCHEMA, Iso16757Command, Iso16757PlayApp};
use semio_framework::{ToolFactoryKey, ToolJobFactory};
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError};
use semio_plugin::{ArtifactOwnedToolJobFactory, ArtifactToolPublicationContract, ArtifactToolPublicationLane, BuiltNode, EditorApp, Fault, FaultCode, FaultOrigin, InteractiveJobClassification, TreeWindows, UiAssemblyResult};
use semio_s_artifact_norm_iso16757_checks_common::part_libraries::part_5::{IfcLibraryError, ifc_notices};
use semio_s_plugin_norm_app_surface::handcrafted_panels::{Panel, action_row, stack};
use semio_s_plugin_norm_app_surface::chrome;
use semio_ui_locale::{Locale, LocalizedLabel};
use std::mem::size_of;

#[path = "📇️orders.rs"]
mod orders;
#[path = "🧵️work.rs"]
mod work;
use work::{CatalogueIfcWork, WORK_UNITS};

pub(crate) const TOOL_ID: &str = "exportIfcCatalogue";
pub(crate) const TITLE: (&str, &str) = ("Download IFC catalogue", "IFC-Katalog herunterladen");
const PUBLICATION: [ArtifactToolPublicationContract; 1] = [ArtifactToolPublicationContract { tool_id: TOOL_ID, lanes: &[ArtifactToolPublicationLane::HostOnly] }];

/// 📢️ The notices of the catalogue values an IFC library cannot carry.
pub(crate) fn notices() -> impl Iterator<Item = (&'static str, LocalizedLabel)> {
    ifc_notices().map(|(code, en, de)| (code, LocalizedLabel::native(&en, &de)))
}

fn refusal(error: IfcLibraryError) -> Fault {
    let ((code, _, _), parameter) = error.notice();
    let fault = Fault::new(FaultOrigin::App, FaultCode::new(code), code);
    match parameter { Some((name, value)) => fault.with_param(name, value), None => fault }
}

/// 🎟️ Bounds each export step and its host-owned output.
pub(crate) fn contract() -> semio_framework::ToolExecutionContract {
    semio_framework::ToolExecutionContract::bounded_first_step(semio_s_plugin_norm_app_surface::NORM_RETAINED_RAW_BYTES, 64, WORK_UNITS, semio_plugin::app::ArtifactOutputChunks::MAXIMUM_TOTAL_BYTES, 7_500)
}

/// 🏭️ Owns only the whole-catalogue download.
pub(crate) struct CatalogueExportFactory { keys: Vec<ToolFactoryKey> }

impl CatalogueExportFactory {
    pub(crate) fn new(controller: &str) -> Self { Self { keys: vec![ToolFactoryKey::new(controller, TOOL_ID)] } }

    pub(crate) fn admit(
        request: &mut Option<semio_plugin::ArtifactOwnedToolJobRequest<EditorApp<Iso16757PlayApp>>>,
        output: &mut Option<semio_plugin::ErasedToolJob>,
        cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        if request.as_ref().is_some_and(|request| !matches!(&*request.command, Iso16757Command::ExportIfcCatalogue(_))) {
            return Err(ValueError::invariant("ISO catalogue export tool mismatch").into());
        }
        let demand = RetirementDemand { release_bytes: size_of::<CatalogueIfcWork>(), depth: 1, ..Default::default() };
        semio_plugin::retained_command::producer::admit_retained_tool_producer_measured_scoped(
            request, output, cx, Iso16757Command::command_id,
            semio_s_plugin_norm_app_surface::NORM_RETAINED_RAW_BYTES, 1, false, demand,
            |_, scope| {
                scope.admit_owner(demand)?;
                Ok((CatalogueIfcWork::default(), RetainedCloneProgress::default()))
            },
        )
    }
}

impl ToolJobFactory for CatalogueExportFactory {
    type Payload = semio_plugin::retained_command::ArtifactRetainedCommandPayload<EditorApp<Iso16757PlayApp>>;
    type Job = semio_plugin::retained_command::ArtifactRetainedCommandJob<EditorApp<Iso16757PlayApp>>;
    fn keys(&self) -> &[ToolFactoryKey] { &self.keys }
    fn payload_schema_id(&self) -> &str { semio_s_plugin_norm_app_surface::NORM_RETAINED_PAYLOAD_SCHEMA }
    fn classification(&self) -> InteractiveJobClassification { InteractiveJobClassification::Migrated }
    fn execution_contract(&self) -> semio_framework::ToolExecutionContract { contract() }
    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: semio_s_plugin_norm_app_surface::NORM_RETAINED_RAW_BYTES, checkpoint_resume: false);
}

impl ArtifactOwnedToolJobFactory for CatalogueExportFactory {
    type Owner = EditorApp<Iso16757PlayApp>;
    const TOOL_IDS: &'static [&'static str] = &[TOOL_ID];
    const DOCUMENT_SCHEMA: &'static str = DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = &PUBLICATION;
}

/// 📤️ Adds the catalogue download below the class tree and fits the whole to what is drawn.
pub(crate) fn render(tree: BuiltNode, windows: &TreeWindows<'_>, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let ns = format!("{}.downloads", crate::Surface::Play.body_key(crate::handcrafted::CLASSES));
    let hint = chrome("All products, classes and scalar properties as one IFC4 type library.", "Alle Produkte, Klassen und skalaren Merkmale als eine IFC4-Typbibliothek.", locale);
    let row = action_row(crate::CONTROLLER_ID, &format!("{ns}.{TOOL_ID}"), &chrome(TITLE.0, TITLE.1, locale), Some(hint.to_string()), TOOL_ID, vec![])?;
    let downloads = Panel::new(&ns, windows, crate::CONTROLLER_ID, crate::handcrafted::DOMAIN)?.fixed(&format!("{ns}.formats"), &chrome("Downloads", "Downloads", locale), true, vec![row])?.build()?;
    stack(vec![tree, downloads]).and_then(semio_s_plugin_norm_app_surface::fit_surface)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
