//! 🖼️ Shared IFC4 surface projection and explicit representation diagnostics.
use semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::{geometry, snapshot::IfcSnapshot};
use semio_plugin::{world3d_camera_json, world3d_selection_json_with_granularity, BuiltNode, MeshWindowKit, ViewModel, WindowKit, WindowResourceRequests};
use semio_plugin::app::SurfaceKind;
#[path = "retained-binding.rs"]
mod retained_binding;
pub use retained_binding::{Ifc4RenderMeshBinding, Ifc4RenderMeshTransfer, Ifc4RenderMeshTransferParts, Mesh3dResourceOwner};

#[cfg(test)]
#[path = "scene-resource-tests.rs"]
mod scene_resource_tests;

pub fn render_with(document: &IfcSnapshot, limits: geometry::GeometryLimits, progress: &mut dyn FnMut(geometry::GeometryProgress) -> bool, locale:semio_plugin::Locale) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    let scene = geometry::project_with(document, limits, progress);
    render_scene(scene, None, locale, None)
}

fn render_scene(scene: geometry::GeometryScene, interaction:Option<&semio_plugin::app::InteractionView<'_>>, locale:semio_plugin::Locale, requests:Option<&WindowResourceRequests<'_>>) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    let scene = scene.into_presentation();
    let mut world = semio_plugin::world3d_scene(world3d_camera_json(scene.position, scene.target, 45.), scene.meshes_json, scene.instances_json, world3d_selection_json_with_granularity("pick", interaction.map_or(&[][..],|interaction|interaction.selection(semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::semantics::DOMAIN).ids.as_slice()), None, Some(semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::semantics::GRANULARITY)), &semio_plugin::WorldSunConfig::default());
    let issues: Vec<semio_framework_pack_json::Value> = scene.issues.iter().map(|issue| semio_framework_pack_json::json!({ "entity": issue.entity.to_string(), "reason": issue.reason.clone() })).collect();
    let status = match scene.status { geometry::GeometryStatus::Complete => "complete", geometry::GeometryStatus::Cancelled => "cancelled", geometry::GeometryStatus::Limited => "limited" };
    world.status_json = Some(semio_framework_pack_json::to_string(&semio_framework_pack_json::json!({
        "status": status, "work": scene.work, "issues": semio_framework_pack_json::array(issues),
        "label": { "en": "IFC Representation Geometry", "de": "IFC-Repräsentationsgeometrie" }
    })));
    let id = MeshWindowKit::KIND_ID;
    let name = semio_plugin::surface_name(locale, "IFC representation geometry", "IFC-Repräsentationsgeometrie");
    match requests {
        Some(requests) => semio_plugin::scene_surface_with_resources(id, SurfaceKind::World3d, world, name, None, requests),
        None => semio_plugin::scene_surface_owned(id, SurfaceKind::World3d, world, name, None),
    }
}

pub fn render(document: &IfcSnapshot, locale:semio_plugin::Locale) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    render_with(document, geometry::GeometryLimits::default(), &mut |_| true, locale)
}

pub fn render_in_context(document: &IfcSnapshot, cx: &mut semio_framework_job::StepContext<'_>, locale:semio_plugin::Locale) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    render_context_with_selection(document, cx, None, locale, None)
}

/// 🚚️ Publishes viewport geometry through the host's addressed scene pages when advertised.
pub fn render_selected_in_context(document: &IfcSnapshot, cx: &mut semio_framework_job::StepContext<'_>, interaction: &semio_plugin::app::InteractionView<'_>, view: &ViewModel) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    let requests = WindowResourceRequests::scene(view, MeshWindowKit::KIND_ID);
    render_context_with_selection(document, cx, Some(interaction), view.locale, requests.as_ref())
}

fn render_context_with_selection(document:&IfcSnapshot,cx:&mut semio_framework_job::StepContext<'_>,interaction:Option<&semio_plugin::app::InteractionView<'_>>,locale:semio_plugin::Locale,requests:Option<&WindowResourceRequests<'_>>)->semio_plugin::UiAssemblyResult<BuiltNode>{
    let _ = cx.set_stage("ifc-geometry");
    let limits = geometry::GeometryLimits { work: geometry::GeometryLimits::default().work.min(cx.fuel_remaining() as usize), ..geometry::GeometryLimits::default() };
    let mut scene = geometry::project_controlled(document, limits, &mut |_| {
        if cx.is_cancelled() { return geometry::GeometryControl::Cancel; }
        if cx.should_yield() { return geometry::GeometryControl::Limit; }
        cx.consume_fuel(1);
        geometry::GeometryControl::Continue
    });
    if cx.is_cancelled() { scene.status = geometry::GeometryStatus::Cancelled; }
    else if cx.should_yield() { scene.status = geometry::GeometryStatus::Limited; }
    render_scene(scene, interaction, locale, requests)
}
