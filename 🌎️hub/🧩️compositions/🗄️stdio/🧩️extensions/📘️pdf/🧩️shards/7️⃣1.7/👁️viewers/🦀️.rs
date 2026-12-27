//! 🧱️ One runtime shard of `stdio-pdf`: its declared apps close in their own crate, so this crate alone instantiates their app-generic runtime.

#![recursion_limit = "256"]

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::kernel::{ActivationEvent, CapabilityId, CapabilityRequest};
use semio_plugin::plugin_app_close_prelude::*;
use semio_plugin::{ExecutionMode, Plugin, PluginApp, PluginAssemblyError};

semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🗃️ The owner-authored runtime apps of this shard.
    pub enum StdioPdf17ViewerApps: PluginApp {
        StdioPdf17BaseViewerApps(semio_hub_stdio_pdf17_base_viewer_apps::StdioPdf17BaseViewerApps),
        StdioPdf17ProfileViewerApps(semio_hub_stdio_pdf17_profile_viewer_apps::StdioPdf17ProfileViewerApps),
    }
}

impl From<VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_pdf::viewer::pdf17a::Pdf17AViewer>>> for StdioPdf17ViewerApps {
    fn from(app: VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_pdf::viewer::pdf17a::Pdf17AViewer>>) -> Self {
        Self::StdioPdf17BaseViewerApps(app.into())
    }
}

impl From<VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_pdf::viewer::pdf17::Pdf17Viewer>>> for StdioPdf17ViewerApps {
    fn from(app: VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_pdf::viewer::pdf17::Pdf17Viewer>>) -> Self {
        Self::StdioPdf17BaseViewerApps(app.into())
    }
}

impl From<VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_pdf::viewer::pdf17e::Pdf17EViewer>>> for StdioPdf17ViewerApps {
    fn from(app: VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_pdf::viewer::pdf17e::Pdf17EViewer>>) -> Self {
        Self::StdioPdf17BaseViewerApps(app.into())
    }
}

impl From<VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_pdf::viewer::pdf17h::Pdf17HViewer>>> for StdioPdf17ViewerApps {
    fn from(app: VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_pdf::viewer::pdf17h::Pdf17HViewer>>) -> Self {
        Self::StdioPdf17BaseViewerApps(app.into())
    }
}

impl From<VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_pdf::viewer::pdf17ua::Pdf17UaViewer>>> for StdioPdf17ViewerApps {
    fn from(app: VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_pdf::viewer::pdf17ua::Pdf17UaViewer>>) -> Self {
        Self::StdioPdf17ProfileViewerApps(app.into())
    }
}

impl From<VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_pdf::viewer::pdf17vt::Pdf17VtViewer>>> for StdioPdf17ViewerApps {
    fn from(app: VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_pdf::viewer::pdf17vt::Pdf17VtViewer>>) -> Self {
        Self::StdioPdf17ProfileViewerApps(app.into())
    }
}

impl From<VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_pdf::viewer::pdf17x::Pdf17XViewer>>> for StdioPdf17ViewerApps {
    fn from(app: VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_pdf::viewer::pdf17x::Pdf17XViewer>>) -> Self {
        Self::StdioPdf17ProfileViewerApps(app.into())
    }
}

/// 🧩️ Builds the `semio-hub-stdio-pdf-1-7-viewers` component of `stdio-pdf`: the plugin's identity with this shard's apps only.
pub fn plugin() -> Result<Plugin<StdioPdf17ViewerApps>, PluginAssemblyError> {
    let mut builder = semio_plugin::PluginBuilder::<semio_plugin::NeedsLabel, StdioPdf17ViewerApps>::new("stdio-pdf").label(semio_plugin::LocalizedLabel::native("Stdio PDF", "Stdio PDF")).version(env!("CARGO_PKG_VERSION")).package_id("semio:stdio-pdf").schema_documents("stdio", semio_s_artifact_stdio_contract::STDIO_REGISTRY_SCHEMA_DOCUMENTS).depends_on("stdio", semio_framework::tree_pin!());
    builder = builder.runtime_host_artifact(semio_s_artifact_stdio_pdf::assembly()?.into_runtime()?);
    let mut native_factories = Vec::new();
    native_factories.extend(semio_s_artifact_stdio_pdf::native_codecs().into_iter().filter(|factory| matches!(factory.id, "stdio.native.pdf.v1" | "stdio.native.pdf17.v1")));
    for kind in semio_hub_stdio_catalog_projection::native_codec_kind_specs(native_factories)? { builder = builder.artifact_kind(kind); }
    builder = builder.contributes_topic(semio_hub_stdio_catalog_projection::hosted_artifact_catalog_contribution_for("stdio-pdf", "semio:stdio-pdf", &[semio_s_artifact_stdio_pdf::contribution()])?);
    builder = builder.component("semio-hub-stdio-pdf-1-7-viewers");
    builder = builder.viewer::<semio_s_artifact_stdio_pdf::viewer::pdf17a::Pdf17AViewer>(semio_s_artifact_stdio_pdf::viewer::pdf17a::create_pdf17_a_viewer());
    builder = builder.viewer::<semio_s_artifact_stdio_pdf::viewer::pdf17::Pdf17Viewer>(semio_s_artifact_stdio_pdf::viewer::pdf17::create_pdf17_viewer());
    builder = builder.viewer::<semio_s_artifact_stdio_pdf::viewer::pdf17e::Pdf17EViewer>(semio_s_artifact_stdio_pdf::viewer::pdf17e::create_pdf17_e_viewer());
    builder = builder.viewer::<semio_s_artifact_stdio_pdf::viewer::pdf17h::Pdf17HViewer>(semio_s_artifact_stdio_pdf::viewer::pdf17h::create_pdf17_h_viewer());
    builder = builder.viewer::<semio_s_artifact_stdio_pdf::viewer::pdf17ua::Pdf17UaViewer>(semio_s_artifact_stdio_pdf::viewer::pdf17ua::create_pdf17_ua_viewer());
    builder = builder.viewer::<semio_s_artifact_stdio_pdf::viewer::pdf17vt::Pdf17VtViewer>(semio_s_artifact_stdio_pdf::viewer::pdf17vt::create_pdf17_vt_viewer());
    builder = builder.viewer::<semio_s_artifact_stdio_pdf::viewer::pdf17x::Pdf17XViewer>(semio_s_artifact_stdio_pdf::viewer::pdf17x::create_pdf17_x_viewer());
    builder = builder.activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_stdio_pdf::definition()?.identity().as_str().into() });
    builder = builder.execution(ExecutionMode::Isolated).requests(CapabilityRequest { id: CapabilityId("artifacts.write".into()), scope: "plugin".into(), reason: "persist contributed editor operations to the open document".into(), optional: false });
    let mut plugin = builder.try_build()?;
    plugin.manifest.tags = vec!["stdio".into()];
    Ok(plugin)
}
