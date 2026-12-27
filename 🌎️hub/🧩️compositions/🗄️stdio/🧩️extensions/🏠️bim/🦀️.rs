//! 🧩️ Typed runtime assembly published from artifact-owned composition contributions.

#![recursion_limit = "512"]

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::kernel::{ActivationEvent, CapabilityId, CapabilityRequest};
use semio_plugin::plugin_app_close_prelude::*;
use semio_plugin::{ExecutionMode, Plugin, PluginApp, PluginAssemblyError};

semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🗃️ The present owner-authored runtime app contributions.
    pub enum StdioBimApps: PluginApp {
        Ifc2x3AnyEditor(VcsArtifactApp<EditorApp<semio_s_artifact_stdio_ifc_2x3_base::editor::ifc2x3_any::Ifc2x3AnyEditor>>),
        Ifc2x3AnyViewer(VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_ifc_2x3_viewer::viewer::ifc2x3_any::Ifc2x3AnyViewer>>),
        Ifc2x3CobieEditor(VcsArtifactApp<EditorApp<semio_s_artifact_stdio_ifc_2x3_cobie::editor::ifc2x3_cobie::Ifc2x3CobieEditor>>),
        Ifc2x3CobieViewer(VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_ifc_2x3_cobie::viewer::ifc2x3_cobie::Ifc2x3CobieViewer>>),
        Ifc2x3Cv20Editor(VcsArtifactApp<EditorApp<semio_s_artifact_stdio_ifc_2x3_cv20::editor::ifc2x3_cv20::Ifc2x3Cv20Editor>>),
        Ifc2x3Cv20Viewer(VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_ifc_2x3_cv20::viewer::ifc2x3_cv20::Ifc2x3Cv20Viewer>>),
        Ifc2x3SavEditor(VcsArtifactApp<EditorApp<semio_s_artifact_stdio_ifc_2x3_sav::editor::ifc2x3_sav::Ifc2x3SavEditor>>),
        Ifc2x3SavViewer(VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_ifc_2x3_sav::viewer::ifc2x3_sav::Ifc2x3SavViewer>>),
        Ifc4AnyEditor(VcsArtifactApp<EditorApp<semio_s_artifact_stdio_ifc_4::editor::ifc4_any::Ifc4AnyEditor>>),
        Ifc4AnyViewer(VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_ifc_4::viewer::ifc4_any::Ifc4AnyViewer>>),
        Ifc4x3AnyEditor(VcsArtifactApp<EditorApp<semio_s_artifact_stdio_ifc_4x3::editor::Ifc4x3AnyEditor>>),
        Ifc4x3AnyViewer(VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_ifc_4x3::viewer::Ifc4x3AnyViewer>>),
        BcfAnyEditor(VcsArtifactApp<EditorApp<semio_s_artifact_stdio_bcf::editor::bcf::BcfAnyEditor>>),
        BcfAnyViewer(VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_bcf::viewer::bcf::BcfAnyViewer>>),
    }
}

/// 🔌️ Builds the exact present artifact and app contributions.
pub fn plugin() -> Result<Plugin<StdioBimApps>, PluginAssemblyError> {
    let mut builder = semio_plugin::PluginBuilder::<semio_plugin::NeedsLabel, StdioBimApps>::new("stdio-bim").label(semio_plugin::LocalizedLabel::native("Stdio BIM", "Stdio BIM")).version(env!("CARGO_PKG_VERSION")).package_id("semio:stdio-bim").schema_documents("stdio", semio_s_artifact_stdio_contract::STDIO_REGISTRY_SCHEMA_DOCUMENTS).depends_on("stdio", semio_framework::tree_pin!());
    builder = builder.runtime_host_artifact(semio_s_artifact_stdio_ifc_catalog::assembly()?.into_runtime()?);
    builder = builder.runtime_host_artifact(semio_s_artifact_stdio_bcf::assembly()?.into_runtime()?);
    let mut native_factories = Vec::new();
    native_factories.extend(semio_s_artifact_stdio_bcf::native_codecs().into_iter().filter(|factory| matches!(factory.id, "stdio.native.bcf.v1")));
    for kind in semio_hub_stdio_catalog_projection::native_codec_kind_specs(native_factories)? { builder = builder.artifact_kind(kind); }
    builder = builder.contributes_topic(semio_hub_stdio_catalog_projection::hosted_artifact_catalog_contribution_for("stdio-bim", "semio:stdio-bim", &[semio_s_artifact_stdio_ifc_catalog::contribution(), semio_s_artifact_stdio_bcf::contribution()])?);
    builder = builder.editor::<semio_s_artifact_stdio_ifc_2x3_base::editor::ifc2x3_any::Ifc2x3AnyEditor>(semio_s_artifact_stdio_ifc_2x3_base::editor::ifc2x3_any::create_ifc2x3_any_editor());
    builder = builder.viewer::<semio_s_artifact_stdio_ifc_2x3_viewer::viewer::ifc2x3_any::Ifc2x3AnyViewer>(semio_s_artifact_stdio_ifc_2x3_viewer::viewer::ifc2x3_any::create_ifc2x3_any_viewer());
    builder = builder.editor::<semio_s_artifact_stdio_ifc_2x3_cobie::editor::ifc2x3_cobie::Ifc2x3CobieEditor>(semio_s_artifact_stdio_ifc_2x3_cobie::editor::ifc2x3_cobie::create_ifc2x3_cobie_editor());
    builder = builder.viewer::<semio_s_artifact_stdio_ifc_2x3_cobie::viewer::ifc2x3_cobie::Ifc2x3CobieViewer>(semio_s_artifact_stdio_ifc_2x3_cobie::viewer::ifc2x3_cobie::create_ifc2x3_cobie_viewer());
    builder = builder.editor::<semio_s_artifact_stdio_ifc_2x3_cv20::editor::ifc2x3_cv20::Ifc2x3Cv20Editor>(semio_s_artifact_stdio_ifc_2x3_cv20::editor::ifc2x3_cv20::create_ifc2x3_cv20_editor());
    builder = builder.viewer::<semio_s_artifact_stdio_ifc_2x3_cv20::viewer::ifc2x3_cv20::Ifc2x3Cv20Viewer>(semio_s_artifact_stdio_ifc_2x3_cv20::viewer::ifc2x3_cv20::create_ifc2x3_cv20_viewer());
    builder = builder.editor::<semio_s_artifact_stdio_ifc_2x3_sav::editor::ifc2x3_sav::Ifc2x3SavEditor>(semio_s_artifact_stdio_ifc_2x3_sav::editor::ifc2x3_sav::create_ifc2x3_sav_editor());
    builder = builder.viewer::<semio_s_artifact_stdio_ifc_2x3_sav::viewer::ifc2x3_sav::Ifc2x3SavViewer>(semio_s_artifact_stdio_ifc_2x3_sav::viewer::ifc2x3_sav::create_ifc2x3_sav_viewer());
    builder = builder.editor::<semio_s_artifact_stdio_ifc_4::editor::ifc4_any::Ifc4AnyEditor>(semio_s_artifact_stdio_ifc_4::editor::ifc4_any::create_ifc4_any_editor());
    builder = builder.viewer::<semio_s_artifact_stdio_ifc_4::viewer::ifc4_any::Ifc4AnyViewer>(semio_s_artifact_stdio_ifc_4::viewer::ifc4_any::create_ifc4_any_viewer());
    builder = builder.editor::<semio_s_artifact_stdio_ifc_4x3::editor::Ifc4x3AnyEditor>(semio_s_artifact_stdio_ifc_4x3::editor::create_ifc4x3_any_editor());
    builder = builder.viewer::<semio_s_artifact_stdio_ifc_4x3::viewer::Ifc4x3AnyViewer>(semio_s_artifact_stdio_ifc_4x3::viewer::create_ifc4x3_any_viewer());
    builder = builder.editor::<semio_s_artifact_stdio_bcf::editor::bcf::BcfAnyEditor>(semio_s_artifact_stdio_bcf::editor::bcf::create_bcf_any_editor());
    builder = builder.viewer::<semio_s_artifact_stdio_bcf::viewer::bcf::BcfAnyViewer>(semio_s_artifact_stdio_bcf::viewer::bcf::create_bcf_any_viewer());
    builder = builder.activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_stdio_ifc::definition()?.identity().as_str().into() });
    builder = builder.activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_stdio_bcf::definition()?.identity().as_str().into() });
    builder = builder.execution(ExecutionMode::Isolated).requests(CapabilityRequest { id: CapabilityId("artifacts.write".into()), scope: "plugin".into(), reason: "persist contributed editor operations to the open document".into(), optional: false });
    let mut plugin = builder.try_build()?;
    plugin.manifest.tags = vec!["stdio".into(), "3d-artifacts".into()];
    Ok(plugin)
}
