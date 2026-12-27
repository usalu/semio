//! 🧩️ Typed runtime assembly published from artifact-owned composition contributions.

#![recursion_limit = "512"]

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::kernel::{ActivationEvent, CapabilityId, CapabilityRequest};
use semio_plugin::plugin_app_close_prelude::*;
use semio_plugin::{ExecutionMode, Plugin, PluginApp, PluginAssemblyError};

semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🗃️ The present owner-authored runtime app contributions.
    pub enum StdioMeshApps: PluginApp {
        GltfAnyEditor(VcsArtifactApp<EditorApp<semio_s_artifact_stdio_gltf_editor::editor::gltf::GltfAnyEditor>>),
        GltfAnyViewer(VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_gltf_editor::viewer::gltf::GltfAnyViewer>>),
        ObjAnyEditor(VcsArtifactApp<EditorApp<semio_s_artifact_stdio_obj::editor::obj::ObjAnyEditor>>),
        ObjAnyViewer(VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_obj::viewer::obj::ObjAnyViewer>>),
        StlAnyEditor(VcsArtifactApp<EditorApp<semio_s_artifact_stdio_stl::editor::stl::StlAnyEditor>>),
        StlAnyViewer(VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_stl::viewer::stl::StlAnyViewer>>),
        PlyAnyEditor(VcsArtifactApp<EditorApp<semio_s_artifact_stdio_ply::editor::ply::PlyAnyEditor>>),
        PlyAnyViewer(VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_ply::viewer::ply::PlyAnyViewer>>),
        LasAnyEditor(VcsArtifactApp<EditorApp<semio_s_artifact_stdio_las::editor::las::LasAnyEditor>>),
        LasAnyViewer(VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_las::viewer::las::LasAnyViewer>>),
    }
}

/// 🔌️ Builds the exact present artifact and app contributions.
pub fn plugin() -> Result<Plugin<StdioMeshApps>, PluginAssemblyError> {
    let mut builder = semio_plugin::PluginBuilder::<semio_plugin::NeedsLabel, StdioMeshApps>::new("stdio-mesh").label(semio_plugin::LocalizedLabel::native("Stdio Mesh", "Stdio Netz")).version(env!("CARGO_PKG_VERSION")).package_id("semio:stdio-mesh").schema_documents("stdio", semio_s_artifact_stdio_contract::STDIO_REGISTRY_SCHEMA_DOCUMENTS).depends_on("stdio", semio_framework::tree_pin!());
    builder = builder.runtime_host_artifact(semio_s_artifact_stdio_gltf::assembly()?.into_runtime()?);
    builder = builder.runtime_host_artifact(semio_s_artifact_stdio_obj::assembly()?.into_runtime()?);
    builder = builder.runtime_host_artifact(semio_s_artifact_stdio_stl::assembly()?.into_runtime()?);
    builder = builder.runtime_host_artifact(semio_s_artifact_stdio_ply::assembly()?.into_runtime()?);
    builder = builder.runtime_host_artifact(semio_s_artifact_stdio_las::assembly()?.into_runtime()?);
    let mut native_factories = Vec::new();
    native_factories.extend(semio_s_artifact_stdio_gltf::native_codecs().into_iter().filter(|factory| matches!(factory.id, "stdio.native.gltf.v1")));
    native_factories.extend(semio_s_artifact_stdio_obj::native_codecs().into_iter().filter(|factory| matches!(factory.id, "stdio.native.obj.v1")));
    native_factories.extend(semio_s_artifact_stdio_stl::native_codecs().into_iter().filter(|factory| matches!(factory.id, "stdio.native.stl.v1")));
    native_factories.extend(semio_s_artifact_stdio_ply::native_codecs().into_iter().filter(|factory| matches!(factory.id, "stdio.native.ply.v1")));
    native_factories.extend(semio_s_artifact_stdio_las::native_codecs().into_iter().filter(|factory| matches!(factory.id, "stdio.native.las.v1")));
    for kind in semio_hub_stdio_catalog_projection::native_codec_kind_specs(native_factories)? { builder = builder.artifact_kind(kind); }
    builder = builder.contributes_topic(semio_hub_stdio_catalog_projection::hosted_artifact_catalog_contribution_for("stdio-mesh", "semio:stdio-mesh", &[semio_s_artifact_stdio_gltf::contribution(), semio_s_artifact_stdio_obj::contribution(), semio_s_artifact_stdio_stl::contribution(), semio_s_artifact_stdio_ply::contribution(), semio_s_artifact_stdio_las::contribution()])?);
    builder = builder.editor::<semio_s_artifact_stdio_gltf_editor::editor::gltf::GltfAnyEditor>(semio_s_artifact_stdio_gltf_editor::editor::gltf::create_gltf_any_editor());
    builder = builder.viewer::<semio_s_artifact_stdio_gltf_editor::viewer::gltf::GltfAnyViewer>(semio_s_artifact_stdio_gltf_editor::viewer::gltf::create_gltf_any_viewer());
    builder = builder.editor::<semio_s_artifact_stdio_obj::editor::obj::ObjAnyEditor>(semio_s_artifact_stdio_obj::editor::obj::create_obj_any_editor());
    builder = builder.viewer::<semio_s_artifact_stdio_obj::viewer::obj::ObjAnyViewer>(semio_s_artifact_stdio_obj::viewer::obj::create_obj_any_viewer());
    builder = builder.editor::<semio_s_artifact_stdio_stl::editor::stl::StlAnyEditor>(semio_s_artifact_stdio_stl::editor::stl::create_stl_any_editor());
    builder = builder.viewer::<semio_s_artifact_stdio_stl::viewer::stl::StlAnyViewer>(semio_s_artifact_stdio_stl::viewer::stl::create_stl_any_viewer());
    builder = builder.editor::<semio_s_artifact_stdio_ply::editor::ply::PlyAnyEditor>(semio_s_artifact_stdio_ply::editor::ply::create_ply_any_editor());
    builder = builder.viewer::<semio_s_artifact_stdio_ply::viewer::ply::PlyAnyViewer>(semio_s_artifact_stdio_ply::viewer::ply::create_ply_any_viewer());
    builder = builder.editor::<semio_s_artifact_stdio_las::editor::las::LasAnyEditor>(semio_s_artifact_stdio_las::editor::las::create_las_any_editor());
    builder = builder.viewer::<semio_s_artifact_stdio_las::viewer::las::LasAnyViewer>(semio_s_artifact_stdio_las::viewer::las::create_las_any_viewer());
    builder = builder.activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_stdio_gltf::definition()?.identity().as_str().into() });
    builder = builder.activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_stdio_obj::definition()?.identity().as_str().into() });
    builder = builder.activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_stdio_stl::definition()?.identity().as_str().into() });
    builder = builder.activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_stdio_ply::definition()?.identity().as_str().into() });
    builder = builder.activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_stdio_las::definition()?.identity().as_str().into() });
    builder = builder.execution(ExecutionMode::Isolated).requests(CapabilityRequest { id: CapabilityId("artifacts.write".into()), scope: "plugin".into(), reason: "persist contributed editor operations to the open document".into(), optional: false });
    let mut plugin = builder.try_build()?;
    plugin.manifest.tags = vec!["stdio".into(), "3d-artifacts".into()];
    Ok(plugin)
}
