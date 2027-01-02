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

/// 🪪️ Borrows the actual mounted render view and its originating Source through scene construction.
struct IfcSceneRenderProvenance<'a,'v>{view:&'a semio_plugin::ArtifactView<'v,IfcSnapshot>,context:semio_plugin::AppRenderOperationContext,incarnation:u64,source:semio_framework_value::retained_clone::OriginalSourceTurnIdentity,operation:u64,generation:u64}
impl<'a,'v> IfcSceneRenderProvenance<'a,'v>{
 fn capture(view:&'a semio_plugin::ArtifactView<'v,IfcSnapshot>,cx:&mut semio_framework_job::StepContext<'_>)->Option<Self>{let context=view.committed_render_operation()?;let incarnation=view.committed_document_incarnation()?;let source=cx.original_source_turn_identity()?;cx.original_source_parent().ok()?;let operation=cx.operation().0;let generation=cx.generation().0;let work=4u64.saturating_mul((std::mem::size_of::<semio_plugin::AppRenderOperationContext>()+std::mem::size_of::<semio_framework_value::retained_clone::OriginalSourceTurnIdentity>()+32) as u64);if context.app_instance_id==0||incarnation==0||operation==0||generation==0||cx.should_yield()||cx.fuel_remaining()<work{return None}cx.consume_fuel(work);Some(Self{view,context,incarnation,source,operation,generation})}
 fn valid(&self,document:&IfcSnapshot,current:&semio_plugin::ArtifactView<'_,IfcSnapshot>,cx:&semio_framework_job::StepContext<'_>)->bool{std::ptr::eq(self.view.snapshot,document)&&std::ptr::eq(current.snapshot,document)&&current.committed_render_operation()==Some(self.context)&&current.committed_document_incarnation()==Some(self.incarnation)&&cx.original_source_turn_identity()==Some(self.source)&&cx.operation().0==self.operation&&cx.generation().0==self.generation}
 fn render_pages(&self,document:&IfcSnapshot,cx:&semio_framework_job::StepContext<'_>,world:semio_ui_scene::World3dScene,name:&str,requests:&WindowResourceRequests<'_>)->semio_plugin::UiAssemblyResult<BuiltNode>{
  if !self.valid(document,self.view,cx){return Err(semio_plugin::ui_assembly_error("ifc.scene-render-origin"))}let id=MeshWindowKit::KIND_ID;let pages=semio_plugin::prepare_scene_pages(id,world,requests.window_id)?;
  if !self.valid(document,self.view,cx){return Err(semio_plugin::ui_assembly_error("ifc.scene-render-origin"))}semio_plugin::scene_surface_from_pages(id,SurfaceKind::World3d,&pages,name,None,requests)
 }
}

pub fn render_with(document: &IfcSnapshot, limits: geometry::GeometryLimits, progress: &mut dyn FnMut(geometry::GeometryProgress) -> bool, locale:semio_plugin::Locale) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    let scene = geometry::project_with(document, limits, progress);
    render_scene(scene, None, locale, None, None, None)
}

fn render_scene(scene: geometry::GeometryScene, interaction:Option<&semio_plugin::app::InteractionView<'_>>, locale:semio_plugin::Locale, requests:Option<&WindowResourceRequests<'_>>, origin:Option<&IfcSceneRenderProvenance<'_,'_>>, current:Option<(&IfcSnapshot,&semio_framework_job::StepContext<'_>)>) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    let scene = scene.into_presentation();
    let mut world = semio_plugin::world3d_scene(world3d_camera_json(scene.position, scene.target, 45.), scene.meshes_json, scene.instances_json, world3d_selection_json_with_granularity("pick", interaction.map_or(&[][..],|interaction|interaction.selection(semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::semantics::DOMAIN).ids.as_slice()), None, Some(semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::semantics::GRANULARITY)), &semio_plugin::WorldSunConfig::default());
    let issues: Vec<semio_framework_pack_json::Value> = scene.issues.iter().map(|issue| semio_framework_pack_json::json!({ "entity": issue.entity.to_string(), "reason": issue.reason.clone() })).collect();
    let status = match scene.status { geometry::GeometryStatus::Complete => "complete", geometry::GeometryStatus::Cancelled => "cancelled", geometry::GeometryStatus::Limited => "limited" };
    world.status_json = Some(semio_framework_pack_json::to_string(&semio_framework_pack_json::json!({
        "status": status, "work": scene.work, "issues": semio_framework_pack_json::array(issues),
        "label": { "en": "IFC Representation Geometry", "de": "IFC-Repräsentationsgeometrie" }
    })));
    if let Some(origin)=origin { let Some((document,cx))=current else{return Err(semio_plugin::ui_assembly_error("ifc.scene-render-origin"))};if !origin.valid(document,origin.view,cx){return Err(semio_plugin::ui_assembly_error("ifc.scene-render-origin"))} }
    let id = MeshWindowKit::KIND_ID;
    let name = semio_plugin::surface_name(locale, "IFC representation geometry", "IFC-Repräsentationsgeometrie");
    match (requests,origin,current) {
        (Some(requests),Some(origin),Some((document,cx))) => origin.render_pages(document,cx,world,name,requests),
        (Some(requests),_,_) => semio_plugin::scene_surface_with_resources(id, SurfaceKind::World3d, world, name, None, requests),
        (None,_,_) => semio_plugin::scene_surface_owned(id, SurfaceKind::World3d, world, name, None),
    }
}

pub fn render(document: &IfcSnapshot, locale:semio_plugin::Locale) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    render_with(document, geometry::GeometryLimits::default(), &mut |_| true, locale)
}

pub fn render_in_context(document: &IfcSnapshot, cx: &mut semio_framework_job::StepContext<'_>, locale:semio_plugin::Locale) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    render_context_with_selection(document, cx, None, locale, None, None)
}

/// 🚚️ Publishes viewport geometry through the host's addressed scene pages when advertised.
pub fn render_selected_in_context(document: &semio_plugin::ArtifactView<'_,IfcSnapshot>, cx: &mut semio_framework_job::StepContext<'_>, interaction: &semio_plugin::app::InteractionView<'_>, view: &ViewModel) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    let requests = WindowResourceRequests::scene(view, MeshWindowKit::KIND_ID);
    let origin=IfcSceneRenderProvenance::capture(document,cx);
    render_context_with_selection(document.snapshot, cx, Some(interaction), view.locale, requests.as_ref(), origin.as_ref())
}

fn render_context_with_selection(document:&IfcSnapshot,cx:&mut semio_framework_job::StepContext<'_>,interaction:Option<&semio_plugin::app::InteractionView<'_>>,locale:semio_plugin::Locale,requests:Option<&WindowResourceRequests<'_>>,origin:Option<&IfcSceneRenderProvenance<'_,'_>>)->semio_plugin::UiAssemblyResult<BuiltNode>{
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
    render_scene(scene, interaction, locale, requests, origin, Some((document,cx)))
}
