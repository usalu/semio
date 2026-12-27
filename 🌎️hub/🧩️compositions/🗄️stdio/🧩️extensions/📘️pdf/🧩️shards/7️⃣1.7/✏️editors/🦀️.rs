//! 🧱️ One runtime shard of `stdio-pdf`: its declared apps close in their own crate, so this crate alone instantiates their app-generic runtime.

#![recursion_limit = "256"]

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::kernel::{ActivationEvent, CapabilityId, CapabilityRequest};
use semio_plugin::plugin_app_close_prelude::*;
use semio_plugin::{ExecutionMode, Plugin, PluginApp, PluginAssemblyError};

semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🗃️ The owner-authored runtime apps of this shard.
    pub enum StdioPdf17EditorApps: PluginApp {
        StdioPdf17BaseEditorApps(semio_hub_stdio_pdf17_base_editor_apps::StdioPdf17BaseEditorApps),
        StdioPdf17ProfileEditorApps(semio_hub_stdio_pdf17_profile_editor_apps::StdioPdf17ProfileEditorApps),
    }
}

impl From<VcsArtifactApp<EditorApp<semio_s_artifact_stdio_pdf::editor::pdf17a::Pdf17AEditor>>> for StdioPdf17EditorApps {
    fn from(app: VcsArtifactApp<EditorApp<semio_s_artifact_stdio_pdf::editor::pdf17a::Pdf17AEditor>>) -> Self {
        Self::StdioPdf17BaseEditorApps(app.into())
    }
}

impl From<VcsArtifactApp<EditorApp<semio_s_artifact_stdio_pdf::editor::pdf17::Pdf17Editor>>> for StdioPdf17EditorApps {
    fn from(app: VcsArtifactApp<EditorApp<semio_s_artifact_stdio_pdf::editor::pdf17::Pdf17Editor>>) -> Self {
        Self::StdioPdf17BaseEditorApps(app.into())
    }
}

impl From<VcsArtifactApp<EditorApp<semio_s_artifact_stdio_pdf::editor::pdf17e::Pdf17EEditor>>> for StdioPdf17EditorApps {
    fn from(app: VcsArtifactApp<EditorApp<semio_s_artifact_stdio_pdf::editor::pdf17e::Pdf17EEditor>>) -> Self {
        Self::StdioPdf17BaseEditorApps(app.into())
    }
}

impl From<VcsArtifactApp<EditorApp<semio_s_artifact_stdio_pdf::editor::pdf17h::Pdf17HEditor>>> for StdioPdf17EditorApps {
    fn from(app: VcsArtifactApp<EditorApp<semio_s_artifact_stdio_pdf::editor::pdf17h::Pdf17HEditor>>) -> Self {
        Self::StdioPdf17BaseEditorApps(app.into())
    }
}

impl From<VcsArtifactApp<EditorApp<semio_s_artifact_stdio_pdf::editor::pdf17ua::Pdf17UaEditor>>> for StdioPdf17EditorApps {
    fn from(app: VcsArtifactApp<EditorApp<semio_s_artifact_stdio_pdf::editor::pdf17ua::Pdf17UaEditor>>) -> Self {
        Self::StdioPdf17ProfileEditorApps(app.into())
    }
}

impl From<VcsArtifactApp<EditorApp<semio_s_artifact_stdio_pdf::editor::pdf17vt::Pdf17VtEditor>>> for StdioPdf17EditorApps {
    fn from(app: VcsArtifactApp<EditorApp<semio_s_artifact_stdio_pdf::editor::pdf17vt::Pdf17VtEditor>>) -> Self {
        Self::StdioPdf17ProfileEditorApps(app.into())
    }
}

impl From<VcsArtifactApp<EditorApp<semio_s_artifact_stdio_pdf::editor::pdf17x::Pdf17XEditor>>> for StdioPdf17EditorApps {
    fn from(app: VcsArtifactApp<EditorApp<semio_s_artifact_stdio_pdf::editor::pdf17x::Pdf17XEditor>>) -> Self {
        Self::StdioPdf17ProfileEditorApps(app.into())
    }
}

/// 🧩️ Builds the `semio-hub-stdio-pdf-1-7-editors` component of `stdio-pdf`: the plugin's identity with this shard's apps only.
pub fn plugin() -> Result<Plugin<StdioPdf17EditorApps>, PluginAssemblyError> {
    let mut builder = semio_plugin::PluginBuilder::<semio_plugin::NeedsLabel, StdioPdf17EditorApps>::new("stdio-pdf").label(semio_plugin::LocalizedLabel::native("Stdio PDF", "Stdio PDF")).version(env!("CARGO_PKG_VERSION")).package_id("semio:stdio-pdf").schema_documents("stdio", semio_s_artifact_stdio_contract::STDIO_REGISTRY_SCHEMA_DOCUMENTS).depends_on("stdio", semio_framework::tree_pin!());
    builder = builder.runtime_host_artifact(semio_s_artifact_stdio_pdf::assembly()?.into_runtime()?);
    let mut native_factories = Vec::new();
    native_factories.extend(semio_s_artifact_stdio_pdf::native_codecs().into_iter().filter(|factory| matches!(factory.id, "stdio.native.pdf.v1" | "stdio.native.pdf17.v1")));
    for kind in semio_hub_stdio_catalog_projection::native_codec_kind_specs(native_factories)? { builder = builder.artifact_kind(kind); }
    builder = builder.contributes_topic(semio_hub_stdio_catalog_projection::hosted_artifact_catalog_contribution_for("stdio-pdf", "semio:stdio-pdf", &[semio_s_artifact_stdio_pdf::contribution()])?);
    builder = builder.component("semio-hub-stdio-pdf-1-7-editors");
    builder = builder.editor::<semio_s_artifact_stdio_pdf::editor::pdf17a::Pdf17AEditor>(semio_s_artifact_stdio_pdf::editor::pdf17a::create_pdf17_a_editor());
    builder = builder.editor::<semio_s_artifact_stdio_pdf::editor::pdf17::Pdf17Editor>(semio_s_artifact_stdio_pdf::editor::pdf17::create_pdf17_editor());
    builder = builder.editor::<semio_s_artifact_stdio_pdf::editor::pdf17e::Pdf17EEditor>(semio_s_artifact_stdio_pdf::editor::pdf17e::create_pdf17_e_editor());
    builder = builder.editor::<semio_s_artifact_stdio_pdf::editor::pdf17h::Pdf17HEditor>(semio_s_artifact_stdio_pdf::editor::pdf17h::create_pdf17_h_editor());
    builder = builder.editor::<semio_s_artifact_stdio_pdf::editor::pdf17ua::Pdf17UaEditor>(semio_s_artifact_stdio_pdf::editor::pdf17ua::create_pdf17_ua_editor());
    builder = builder.editor::<semio_s_artifact_stdio_pdf::editor::pdf17vt::Pdf17VtEditor>(semio_s_artifact_stdio_pdf::editor::pdf17vt::create_pdf17_vt_editor());
    builder = builder.editor::<semio_s_artifact_stdio_pdf::editor::pdf17x::Pdf17XEditor>(semio_s_artifact_stdio_pdf::editor::pdf17x::create_pdf17_x_editor());
    builder = builder.activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_stdio_pdf::definition()?.identity().as_str().into() });
    builder = builder.execution(ExecutionMode::Isolated).requests(CapabilityRequest { id: CapabilityId("artifacts.write".into()), scope: "plugin".into(), reason: "persist contributed editor operations to the open document".into(), optional: false });
    let mut plugin = builder.try_build()?;
    plugin.manifest.tags = vec!["stdio".into()];
    Ok(plugin)
}
