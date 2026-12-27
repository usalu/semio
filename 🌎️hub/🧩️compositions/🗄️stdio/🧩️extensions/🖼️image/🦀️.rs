//! 🧩️ Typed runtime assembly published from artifact-owned composition contributions.

#![recursion_limit = "512"]

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::kernel::{ActivationEvent, CapabilityId, CapabilityRequest};
use semio_plugin::plugin_app_close_prelude::*;
use semio_plugin::{ExecutionMode, Plugin, PluginApp, PluginAssemblyError};

semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🗃️ The present owner-authored runtime app contributions.
    pub enum StdioImageApps: PluginApp {
        StdioPngApps(semio_hub_stdio_png_apps::StdioPngApps),
        StdioJpgApps(semio_hub_stdio_jpg_apps::StdioJpgApps),
        StdioBmpApps(semio_hub_stdio_bmp_apps::StdioBmpApps),
        StdioTiffApps(semio_hub_stdio_tiff_apps::StdioTiffApps),
        StdioGifApps(semio_hub_stdio_gif_apps::StdioGifApps),
        StdioSvgApps(semio_hub_stdio_svg_apps::StdioSvgApps),
    }
}

/// 🔌️ Builds the exact present artifact and app contributions.
pub fn plugin() -> Result<Plugin<StdioImageApps>, PluginAssemblyError> {
    let mut builder = semio_plugin::PluginBuilder::<semio_plugin::NeedsLabel, StdioImageApps>::new("stdio-image").label(semio_plugin::LocalizedLabel::native("Stdio Image", "Stdio Bild")).version(env!("CARGO_PKG_VERSION")).package_id("semio:stdio-image").schema_documents("stdio", semio_s_artifact_stdio_contract::STDIO_REGISTRY_SCHEMA_DOCUMENTS).depends_on("stdio", semio_framework::tree_pin!());
    builder = builder.runtime_host_artifact(semio_s_artifact_stdio_svg::assembly()?.into_runtime()?);
    builder = builder.runtime_host_artifact(semio_s_artifact_stdio_png::assembly()?.into_runtime()?);
    builder = builder.runtime_host_artifact(semio_s_artifact_stdio_jpg::assembly()?.into_runtime()?);
    builder = builder.runtime_host_artifact(semio_s_artifact_stdio_gif::assembly()?.into_runtime()?);
    builder = builder.runtime_host_artifact(semio_s_artifact_stdio_bmp::assembly()?.into_runtime()?);
    builder = builder.runtime_host_artifact(semio_s_artifact_stdio_tiff::assembly()?.into_runtime()?);
    let mut native_factories = Vec::new();
    native_factories.extend(semio_s_artifact_stdio_svg::native_codecs().into_iter().filter(|factory| matches!(factory.id, "stdio.native.svg.v1")));
    native_factories.extend(semio_s_artifact_stdio_png::native_codecs().into_iter().filter(|factory| matches!(factory.id, "stdio.native.png.v1")));
    native_factories.extend(semio_s_artifact_stdio_jpg::native_codecs().into_iter().filter(|factory| matches!(factory.id, "stdio.native.jpg.v1")));
    native_factories.extend(semio_s_artifact_stdio_gif::native_codecs().into_iter().filter(|factory| matches!(factory.id, "stdio.native.gif.87a.v1" | "stdio.native.gif.89a.v1")));
    native_factories.extend(semio_s_artifact_stdio_bmp::native_codecs().into_iter().filter(|factory| matches!(factory.id, "stdio.native.bmp.v1")));
    native_factories.extend(semio_s_artifact_stdio_tiff::native_codecs().into_iter().filter(|factory| matches!(factory.id, "stdio.native.tiff.v1")));
    for kind in semio_hub_stdio_catalog_projection::native_codec_kind_specs(native_factories)? { builder = builder.artifact_kind(kind); }
    builder = builder.contributes_topic(semio_hub_stdio_catalog_projection::hosted_artifact_catalog_contribution_for("stdio-image", "semio:stdio-image", &[semio_s_artifact_stdio_svg::contribution(), semio_s_artifact_stdio_png::contribution(), semio_s_artifact_stdio_jpg::contribution(), semio_s_artifact_stdio_gif::contribution(), semio_s_artifact_stdio_bmp::contribution(), semio_s_artifact_stdio_tiff::contribution()])?);
    builder = builder.registered::<semio_hub_stdio_png_registration::PngEditorCreate>(semio_hub_stdio_png_registration::png_editor_registration());
    builder = builder.registered::<semio_hub_stdio_png_registration::PngViewerCreate>(semio_hub_stdio_png_registration::png_viewer_registration());
    builder = builder.registered::<semio_hub_stdio_jpg_registration::JpgAnyEditorCreate>(semio_hub_stdio_jpg_registration::jpg_any_editor_registration());
    builder = builder.registered::<semio_hub_stdio_jpg_registration::JpgAnyViewerCreate>(semio_hub_stdio_jpg_registration::jpg_any_viewer_registration());
    builder = builder.registered::<semio_hub_stdio_jpg_registration::JpgBaselineEditorCreate>(semio_hub_stdio_jpg_registration::jpg_baseline_editor_registration());
    builder = builder.registered::<semio_hub_stdio_jpg_registration::JpgBaselineViewerCreate>(semio_hub_stdio_jpg_registration::jpg_baseline_viewer_registration());
    builder = builder.registered::<semio_hub_stdio_bmp_registration::BmpEditorCreate>(semio_hub_stdio_bmp_registration::bmp_editor_registration());
    builder = builder.registered::<semio_hub_stdio_bmp_registration::BmpViewerCreate>(semio_hub_stdio_bmp_registration::bmp_viewer_registration());
    builder = builder.registered::<semio_hub_stdio_tiff_registration::TiffAnyEditorCreate>(semio_hub_stdio_tiff_registration::tiff_any_editor_registration());
    builder = builder.registered::<semio_hub_stdio_tiff_registration::TiffAnyViewerCreate>(semio_hub_stdio_tiff_registration::tiff_any_viewer_registration());
    builder = builder.registered::<semio_hub_stdio_tiff_registration::TiffBaselineEditorCreate>(semio_hub_stdio_tiff_registration::tiff_baseline_editor_registration());
    builder = builder.registered::<semio_hub_stdio_tiff_registration::TiffBaselineViewerCreate>(semio_hub_stdio_tiff_registration::tiff_baseline_viewer_registration());
    builder = builder.registered::<semio_hub_stdio_gif_registration::Gif87aEditorCreate>(semio_hub_stdio_gif_registration::gif87a_editor_registration());
    builder = builder.registered::<semio_hub_stdio_gif_registration::Gif87aViewerCreate>(semio_hub_stdio_gif_registration::gif87a_viewer_registration());
    builder = builder.registered::<semio_hub_stdio_gif_registration::Gif89aEditorCreate>(semio_hub_stdio_gif_registration::gif89a_editor_registration());
    builder = builder.registered::<semio_hub_stdio_gif_registration::Gif89aViewerCreate>(semio_hub_stdio_gif_registration::gif89a_viewer_registration());
    builder = builder.registered::<semio_hub_stdio_svg_registration::SvgAnyEditorCreate>(semio_hub_stdio_svg_registration::svg_any_editor_registration());
    builder = builder.registered::<semio_hub_stdio_svg_registration::SvgAnyViewerCreate>(semio_hub_stdio_svg_registration::svg_any_viewer_registration());
    builder = builder.registered::<semio_hub_stdio_svg_registration::SvgBasicEditorCreate>(semio_hub_stdio_svg_registration::svg_basic_editor_registration());
    builder = builder.registered::<semio_hub_stdio_svg_registration::SvgBasicViewerCreate>(semio_hub_stdio_svg_registration::svg_basic_viewer_registration());
    builder = builder.registered::<semio_hub_stdio_svg_registration::SvgTinyEditorCreate>(semio_hub_stdio_svg_registration::svg_tiny_editor_registration());
    builder = builder.registered::<semio_hub_stdio_svg_registration::SvgTinyViewerCreate>(semio_hub_stdio_svg_registration::svg_tiny_viewer_registration());
    builder = builder.activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_stdio_svg::definition()?.identity().as_str().into() });
    builder = builder.activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_stdio_png::definition()?.identity().as_str().into() });
    builder = builder.activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_stdio_jpg::definition()?.identity().as_str().into() });
    builder = builder.activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_stdio_gif::definition()?.identity().as_str().into() });
    builder = builder.activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_stdio_bmp::definition()?.identity().as_str().into() });
    builder = builder.activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_stdio_tiff::definition()?.identity().as_str().into() });
    builder = builder.execution(ExecutionMode::Isolated).requests(CapabilityRequest { id: CapabilityId("artifacts.write".into()), scope: "plugin".into(), reason: "persist contributed editor operations to the open document".into(), optional: false });
    let mut plugin = builder.try_build()?;
    plugin.manifest.tags = vec!["stdio".into()];
    Ok(plugin)
}
