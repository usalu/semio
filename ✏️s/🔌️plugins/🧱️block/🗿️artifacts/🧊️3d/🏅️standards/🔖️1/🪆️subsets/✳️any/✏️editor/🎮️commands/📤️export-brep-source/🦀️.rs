//! 📤️ Exports the original Semio BRep through the Block 3D file command.
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_block_3d_editor_config::{Block3dConfig, Block3dConfigMutation};
use semio_s_artifact_block_3d_model::Block3dSnapshot;
use semio_s_artifact_block_3d_mutations::Block3dMutation;
use semio_s_plugin_block_exchange::{Language, Publication, language};
use semio_s_plugin_block_exchange::brep_source_export::{self as shared, Target};
use semio_framework::kernel::Effect;

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "exportBrepSource")]
#[value(rename_all = "camelCase")]
pub struct ExportBrepSource { #[value(default)] pub retained_byte_range_transport: Option<String> }

fn target<'a>(selection: &'a [String], active: Option<&'a str>) -> Target<'a> {
    let mut surfaces = selection.iter().filter_map(|id| id.strip_prefix("surface:"));
    match (surfaces.next(), surfaces.next()) {
        (Some(id), None) => Target::Exact(id),
        (Some(_), Some(_)) => Target::Choose,
        _ => active.filter(|id| !id.is_empty()).map_or(Target::Unique, Target::Exact),
    }
}

#[derive(Default)]
pub struct BrepExport { inner: shared::BrepExport }
impl BrepExport {
    pub fn close_demand(&self, body: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> { self.inner.close_demand(body) }
    pub fn close(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> { self.inner.close(cx) }
    pub fn terminal_is_empty(&self) -> bool { self.inner.terminal_is_empty() }
    pub fn work_demand(&self, snapshot: &Block3dSnapshot, revision: [u8;32], transport: bool, body: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> { self.inner.work_demand(&snapshot.representations, revision, transport, body) }
    pub fn step_mounted(&mut self, snapshot: &Block3dSnapshot, active: Option<&str>, selection: &[String], locale: &str, operation: u64, generation: u64, revision: [u8;32], instance: u32, cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<Publication>, semio_framework_job::OriginalTurnFailure> { self.inner.step_mounted(&snapshot.representations, target(selection, active), locale, operation, generation, revision, instance, cx) }
    pub fn step(&mut self, snapshot: &Block3dSnapshot, active: Option<&str>, selection: &[String], locale: &str) -> Result<Option<Publication>, Fault> { self.inner.step(&snapshot.representations, target(selection, active), locale) }
}

pub fn export(snapshot: &Block3dSnapshot, active: Option<&str>, selection: &[String], locale: &str) -> Result<Publication, Fault> { shared::export(&snapshot.representations, target(selection, active), locale) }
/// 📣️ Delivers an original-source export to a caller without a mounted download lane.
pub fn inline(
    snapshot: &Block3dSnapshot, active: Option<&str>, selection: &[String], locale: &str,
) -> Result<Emit<Block3dMutation, Block3dConfigMutation>, Fault> {
    Ok(match export(snapshot, active, selection, locale)? {
        Publication::Inline(effects) => Emit { effects, ..Default::default() },
        Publication::Refused(message) => Emit::effect(Effect::Notify { message }),
        Publication::Segmented(_) => Emit::effect(Effect::Notify { message: match language(locale) {
            Some(Language::De) => "Zum Herunterladen dieser Datei ist das Editorfenster nötig.",
            Some(Language::En) => "Downloading this file needs the editor window.",
            None => "block3d.brep.download-requires-window",
        }.into() }),
    })
}

/// 📤️ Exports the inspector representation or the only original in the block.
pub fn handle(
    _: &ExportBrepSource, doc: &ArtifactView<'_, Block3dSnapshot>, cfg: &ConfigView<'_, Block3dConfig>,
) -> Result<Emit<Block3dMutation, Block3dConfigMutation>, Fault> {
    inline(doc.snapshot, cfg.snapshot.active_representation_id.as_deref(), &[], "")
}

