//! 🧱️ One runtime shard of `stdio-pdf`: its declared apps close in their own crate, so this crate alone instantiates their app-generic runtime.

#![recursion_limit = "256"]

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::kernel::{ActivationEvent, CapabilityId, CapabilityRequest};
use semio_plugin::plugin_app_close_prelude::*;
use semio_plugin::{ExecutionMode, Plugin, PluginApp, PluginAssemblyError};

semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🗃️ The owner-authored runtime apps of this shard.
    pub enum StdioPdf14Apps: PluginApp {
        StdioPdf14EditorApps(semio_hub_stdio_pdf14_editor_apps::StdioPdf14EditorApps),
        StdioPdf14ViewerApps(semio_hub_stdio_pdf14_viewer_apps::StdioPdf14ViewerApps),
    }
}

impl From<VcsArtifactApp<EditorApp<semio_s_artifact_stdio_pdf::editor::pdf14a::Pdf14AEditor>>> for StdioPdf14Apps {
    fn from(app: VcsArtifactApp<EditorApp<semio_s_artifact_stdio_pdf::editor::pdf14a::Pdf14AEditor>>) -> Self {
        Self::StdioPdf14EditorApps(app.into())
    }
}

impl From<VcsArtifactApp<EditorApp<semio_s_artifact_stdio_pdf::editor::pdf14::Pdf14Editor>>> for StdioPdf14Apps {
    fn from(app: VcsArtifactApp<EditorApp<semio_s_artifact_stdio_pdf::editor::pdf14::Pdf14Editor>>) -> Self {
        Self::StdioPdf14EditorApps(app.into())
    }
}

impl From<VcsArtifactApp<EditorApp<semio_s_artifact_stdio_pdf::editor::pdf14x::Pdf14XEditor>>> for StdioPdf14Apps {
    fn from(app: VcsArtifactApp<EditorApp<semio_s_artifact_stdio_pdf::editor::pdf14x::Pdf14XEditor>>) -> Self {
        Self::StdioPdf14EditorApps(app.into())
    }
}

impl From<VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_pdf::viewer::pdf14a::Pdf14AViewer>>> for StdioPdf14Apps {
    fn from(app: VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_pdf::viewer::pdf14a::Pdf14AViewer>>) -> Self {
        Self::StdioPdf14ViewerApps(app.into())
    }
}

impl From<VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_pdf::viewer::pdf14::Pdf14Viewer>>> for StdioPdf14Apps {
    fn from(app: VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_pdf::viewer::pdf14::Pdf14Viewer>>) -> Self {
        Self::StdioPdf14ViewerApps(app.into())
    }
}

impl From<VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_pdf::viewer::pdf14x::Pdf14XViewer>>> for StdioPdf14Apps {
    fn from(app: VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_pdf::viewer::pdf14x::Pdf14XViewer>>) -> Self {
        Self::StdioPdf14ViewerApps(app.into())
    }
}

/// 🧩️ Builds the `semio-hub-stdio-pdf-1-4` component of `stdio-pdf`: the plugin's identity with this shard's apps only.
pub fn plugin() -> Result<Plugin<StdioPdf14Apps>, PluginAssemblyError> {
    let mut builder = semio_plugin::PluginBuilder::<semio_plugin::NeedsLabel, StdioPdf14Apps>::new("stdio-pdf").label(semio_plugin::LocalizedLabel::native("Stdio PDF", "Stdio PDF")).version(env!("CARGO_PKG_VERSION")).package_id("semio:stdio-pdf").schema_documents("stdio", semio_s_artifact_stdio_contract::STDIO_REGISTRY_SCHEMA_DOCUMENTS).depends_on("stdio", semio_framework::tree_pin!());
    builder = builder.runtime_host_artifact(semio_s_artifact_stdio_pdf::assembly()?.into_runtime()?);
    let mut native_factories = Vec::new();
    native_factories.extend(semio_s_artifact_stdio_pdf::native_codecs().into_iter().filter(|factory| matches!(factory.id, "stdio.native.pdf.v1" | "stdio.native.pdf17.v1")));
    for kind in semio_hub_stdio_catalog_projection::native_codec_kind_specs(native_factories)? { builder = builder.artifact_kind(kind); }
    builder = builder.contributes_topic(semio_hub_stdio_catalog_projection::hosted_artifact_catalog_contribution_for("stdio-pdf", "semio:stdio-pdf", &[semio_s_artifact_stdio_pdf::contribution()])?);
    builder = builder.component("semio-hub-stdio-pdf-1-4");
    builder = builder.editor::<semio_s_artifact_stdio_pdf::editor::pdf14a::Pdf14AEditor>(semio_s_artifact_stdio_pdf::editor::pdf14a::create_pdf14_a_editor());
    builder = builder.viewer::<semio_s_artifact_stdio_pdf::viewer::pdf14a::Pdf14AViewer>(semio_s_artifact_stdio_pdf::viewer::pdf14a::create_pdf14_a_viewer());
    builder = builder.editor::<semio_s_artifact_stdio_pdf::editor::pdf14::Pdf14Editor>(semio_s_artifact_stdio_pdf::editor::pdf14::create_pdf14_editor());
    builder = builder.viewer::<semio_s_artifact_stdio_pdf::viewer::pdf14::Pdf14Viewer>(semio_s_artifact_stdio_pdf::viewer::pdf14::create_pdf14_viewer());
    builder = builder.editor::<semio_s_artifact_stdio_pdf::editor::pdf14x::Pdf14XEditor>(semio_s_artifact_stdio_pdf::editor::pdf14x::create_pdf14_x_editor());
    builder = builder.viewer::<semio_s_artifact_stdio_pdf::viewer::pdf14x::Pdf14XViewer>(semio_s_artifact_stdio_pdf::viewer::pdf14x::create_pdf14_x_viewer());
    builder = builder.activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_stdio_pdf::definition()?.identity().as_str().into() });
    builder = builder.execution(ExecutionMode::Isolated).requests(CapabilityRequest { id: CapabilityId("artifacts.write".into()), scope: "plugin".into(), reason: "persist contributed editor operations to the open document".into(), optional: false });
    let mut plugin = builder.try_build()?;
    plugin.manifest.tags = vec!["stdio".into()];
    Ok(plugin)
}
