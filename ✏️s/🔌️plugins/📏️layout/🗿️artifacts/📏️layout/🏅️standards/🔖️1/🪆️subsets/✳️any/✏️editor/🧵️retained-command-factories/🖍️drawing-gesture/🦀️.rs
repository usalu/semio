//! 🖼️ Layout retains its original page command and genuine child read throughout every asynchronous turn.
use std::mem::size_of;
use semio_s_artifact_layout_layout_editor_commands::{canvas_pointer_down, canvas_pointer_move, canvas_pointer_up};
use semio_s_artifact_layout_layout_editor_commands::config::LayoutConfigMutation;
use semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::blueprint;
use semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::blueprint::{LAYOUT_PLAY_BODY_BLUEPRINT, config::LayoutWindowConfig};
use semio_framework_job::StepContext;
use semio_plugin::{AppOperationContext, Emit, WindowConfigSnapshot};
use semio_plugin::app::ChildContentView;
use semio_plugin::retained_command::ArtifactCommandSnapshotRead;
use semio_s_artifact_layout_layout_model::{LayoutBounds, snapshot::LayoutSnapshot};
use semio_s_artifact_layout_layout_mutations::LayoutMutation;
/// 🧾️ Borrows the original command roots for one retained turn.
pub struct PageDrawingInput<'a, 'read> {
 pub snapshot: &'a LayoutSnapshot,
 pub snapshot_read: &'a ArtifactCommandSnapshotRead<'read, LayoutSnapshot>,
 pub operation: &'a AppOperationContext,
 pub context: Option<PageDrawingContext<'a>>,
}
/// 🪟️ Borrows the invoking window and genuine child content.
#[derive(Clone, Copy)]
pub struct PageDrawingContext<'a> {
 pub children: &'a ChildContentView,
 pub window_config: Option<&'a WindowConfigSnapshot>,
 pub window_id: Option<&'a str>,
}
/// 📨️ Typed borrowed messages include the unrelated route for the selection guard.
pub enum PageDrawingCommand<'a> {
 Down(&'a mut canvas_pointer_down::CanvasPointerDown),
 Move(&'a mut canvas_pointer_move::CanvasPointerMove),
 Up(&'a mut canvas_pointer_up::CanvasPointerUp),
 Other,
}
use semio_framework_value::{ValueError,RetirementDemand,RetainedCloneProgress,retained_clone::{RetainedCloneSource,StagedSourceAdmission},retirement::{RetireOwned,controlled::ControlledRetirement}};
use semio_s_artifact_layout_layout_engine::scene::drawing_planning::source::OriginalPageDrawingSource;

use semio_plugin::app::{ChildEmitPreparation,MemberKeyRef,child_editor::read::ChildEditorRead,child_read::OriginalChildMemberLookup};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_model::vector_source::DRAWING_CHILD_VECTOR_READ;
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_plugin::app::child_read::command::{OriginalChildEditorCommandCursor,OriginalChildEditorCommandAuthority};

use semio_s_artifact_draw_drawing_editor::DrawingChildShapeCommand;
use semio_s_artifact_layout_layout_engine::scene::drawing_planning::DrawingAffine;
use semio_framework_io_ports::VectorPoint2;

fn page_pointer_world(
 sample: [f64; 4],
 rendered_world: [Option<f64>; 2],
 camera: &semio_s_artifact_layout_layout_model::LayoutCamera,
) -> Result<VectorPoint2, ValueError> {
 let point = semio_s_artifact_layout_layout_editor_commands::canvas::pointer_world(sample, rendered_world, camera)
     .ok_or_else(|| invalid_page("Invalid Drawing gesture sample, world point or camera"))?;
 Ok(VectorPoint2 { x: point.x, y: point.y })
}

/// 📍️ Projects a canvas sample only after checking the original page and issued child loan.
pub fn project_page_drawing_pointer(
 source: &OriginalPageDrawingSource,
 parent: &LayoutSnapshot,
 read: &ChildEditorRead<'_, DrawingSnapshot>,
 page_id: &str,
 config: &LayoutWindowConfig,
 sample: [f64; 4],
 rendered_world: [Option<f64>; 2],
) -> Result<[f64; 2], ValueError> {
 let selected = source.source();
 source.verify_original_read(parent, selected, read)?;
 let semio_s_artifact_layout_layout_model::DrawingSourceAddress::Page(index) = selected else { return Err(invalid_page("Drawing gesture requires a page member")) };
 let page = parent.pages.get(index).filter(|page| page.id == page_id).ok_or_else(|| invalid_page("Original Drawing gesture page changed"))?;
 let canvas = source.canvas_at(parent, selected)?.ok_or_else(|| invalid_page("Original Drawing canvas is absent"))?;
 let placement = DrawingAffine::canvas(canvas, &LayoutBounds { x: 0.0, y: 0.0, width: page.width, height: page.height, rotation: 0.0 })?;
 let world = page_pointer_world(sample, rendered_world, &config.camera)?;
 let drawing = placement.unmap(world)?;
 Ok([drawing.x, drawing.y])
}

/// 🧷️ Retains a projected child command through its paid original source admission.
#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
pub struct ShapeCommandAdmission {
 pub source: Option<RetainedCloneSource<DrawingChildShapeCommand>>,
 staged: Option<StagedSourceAdmission<DrawingChildShapeCommand, DrawingChildShapeCommand>>,
}
impl ShapeCommandAdmission {
 pub fn empty() -> Self { Self { source: None, staged: None } }
 pub fn birth_demand() -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<DrawingChildShapeCommand>() + size_of::<Option<StagedSourceAdmission<DrawingChildShapeCommand, DrawingChildShapeCommand>>>(), depth: 1, ..Default::default() } }
 pub fn next_demand(&self) -> Result<RetirementDemand, ValueError> { match self.staged.as_ref() { Some(staged) => staged.next_owned_demand(), None if self.source.is_some() => Ok(RetirementDemand::default()), None => Ok(Self::birth_demand()) } }
 pub fn begin(&mut self, command: DrawingChildShapeCommand, cx: &mut StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
  if self.source.is_some() || self.staged.is_some() { return Err(invalid_page("Drawing child command already admitted").into()) }
  let demand = Self::birth_demand();
  if cx.should_yield() || cx.is_cancelled() || !cx.retained_work_can_enter(demand) { return Ok(false) }
  let Some((paid, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| -> Result<bool, ValueError> {
   if !effect.performed(1)? { return Ok(false) }
   self.staged = Some(StagedSourceAdmission::owned(command));
   Ok(true)
  })? else { return Ok(false) };
  cx.consume_fuel(u64::try_from(work).unwrap_or(u64::MAX));
  if paid? { cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?; return Ok(true) }
  Ok(false)
 }
 pub fn advance(&mut self, cx: &mut StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
  let Some(staged) = self.staged.as_mut() else { return Ok(self.source.is_some()) };
  let demand = staged.next_owned_demand()?;
  if cx.should_yield() || cx.is_cancelled() || !cx.retained_work_can_enter(demand) || cx.fuel_remaining() < staged.next_owned_work_demand()? { return Ok(false) }
  let Some((turn, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| staged.advance_owned(&mut self.source, effect))? else { return Ok(false) };
  cx.consume_fuel(u64::try_from(work).unwrap_or(u64::MAX));
  let progress = match turn.result { Ok(step) => step.progress(), Err(error) => { cx.consume_retained(error.retained_progress())?; return Err(error.into()) } };
  cx.consume_retained(progress)?;
  if staged.terminal_is_empty() { self.staged = None }
  Ok(self.source.is_some() && self.staged.is_none())
 }
}
fn advance_source(
 source:&mut OriginalPageDrawingSource,parent:&LayoutSnapshot,read:Option<&ChildEditorRead<'_,DrawingSnapshot>>,cx:&mut StepContext<'_>,
)->Result<bool,semio_framework_job::OriginalTurnFailure>{
 let Some((result,performed))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|source.advance_original(parent,read,effect))?else{return Ok(false)};
 cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));
 cx.consume_retained(source.last_receipt())?;
 result.map_err(Into::into)
}
fn invalid_page(message:&'static str)->ValueError{ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,message)}
fn add_demand(a:RetirementDemand,b:RetirementDemand)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{copy_bytes:a.copy_bytes.checked_add(b.copy_bytes).ok_or_else(||invalid_page("Drawing command copy quote overflow"))?,capacity_bytes:a.capacity_bytes.checked_add(b.capacity_bytes).ok_or_else(||invalid_page("Drawing command capacity quote overflow"))?,release_bytes:a.release_bytes.checked_add(b.release_bytes).ok_or_else(||invalid_page("Drawing command release quote overflow"))?,depth:a.depth.max(b.depth)})}

#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
pub enum OriginalPagePointer {
 Down(canvas_pointer_down::CanvasPointerDown),
 Move(canvas_pointer_move::CanvasPointerMove),
 Up(canvas_pointer_up::CanvasPointerUp),
}
fn admits_surface(surface: Option<&str>) -> bool {
 surface == Some(blueprint::LAYOUT_PLAY_SURFACE_BLUEPRINT)
}

impl OriginalPagePointer {
 fn surface(&self) -> Option<&str> {
  match self { Self::Down(value) => value.surface_id.as_deref(), Self::Move(value) => value.surface_id.as_deref(), Self::Up(value) => value.surface_id.as_deref() }
 }
 fn pointer_id(&self) -> Option<i64> {
  match self { Self::Down(value) => value.pointer_id, Self::Move(value) => value.pointer_id, Self::Up(value) => value.pointer_id }
 }
 fn take(command: &mut PageDrawingCommand<'_>) -> Option<Self> {
  match command {
   PageDrawingCommand::Down(value) => Some(Self::Down(std::mem::replace(*value, canvas_pointer_down::CanvasPointerDown { pointer_id: None, surface_id: None, button: 0, extend: false, x: 0.0, y: 0.0, width: 0.0, height: 0.0, world_x: None, world_y: None, shift: false, alt: false, ctrl: false, meta: false }))),
   PageDrawingCommand::Move(value) => Some(Self::Move(std::mem::replace(*value, canvas_pointer_move::CanvasPointerMove { pointer_id: None, surface_id: None, x: 0.0, y: 0.0, width: 0.0, height: 0.0, samples: Vec::new(), world_x: None, world_y: None, shift: false, alt: false }))),
   PageDrawingCommand::Up(value) => Some(Self::Up(std::mem::replace(*value, canvas_pointer_up::CanvasPointerUp { pointer_id: None, surface_id: None, x: 0.0, y: 0.0, width: 0.0, height: 0.0, shift: false, alt: false, ctrl: false, meta: false, cancelled: false, world_x: None, world_y: None }))),
   _ => None,
  }
 }
}
#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
pub struct PageDrawingOwners{pub pointer:Option<RetainedCloneSource<OriginalPagePointer>>,pub pointer_staged:Option<StagedSourceAdmission<OriginalPagePointer,OriginalPagePointer>>,pub shape:Option<ShapeCommandAdmission>,pub output:Option<Emit<LayoutMutation,LayoutConfigMutation>>,pub preparation:Option<ChildEmitPreparation>,pub mutation:Option<DrawingMutation>,pub authority:Option<OriginalChildEditorCommandAuthority>,pub qualifier:Option<OriginalChildEditorCommandCursor>,pub lookup:Option<OriginalChildMemberLookup>,pub drawing:Option<OriginalPageDrawingSource>}
pub struct PageDrawingGesture<'a> { pub owner: &'a semio_plugin::ArtifactInstanceOperationOwnerHandle, pub utility: &'static str }
fn abort_demand() -> RetirementDemand {
 RetirementDemand { copy_bytes: 2 * size_of::<Emit<LayoutMutation,LayoutConfigMutation>>() + LAYOUT_PLAY_BODY_BLUEPRINT.len(), capacity_bytes: size_of::<String>() + LAYOUT_PLAY_BODY_BLUEPRINT.len(), depth: 1, ..Default::default() }
}
fn abort_page_drawing_gesture(shape: &PageDrawingGesture<'_>, context: PageDrawingContext<'_>, pointer: &OriginalPagePointer, cx: &mut StepContext<'_>) -> Result<Option<Emit<LayoutMutation,LayoutConfigMutation>>, semio_framework_job::OriginalTurnFailure> {
 let minimal = RetirementDemand { copy_bytes: 2 * size_of::<Emit<LayoutMutation,LayoutConfigMutation>>(), depth: 1, ..Default::default() };
 if cx.should_yield() || cx.is_cancelled() || !cx.retained_work_can_enter(minimal) { return Ok(None) }
 let window_id = context.window_id.ok_or_else(||invalid_page("Original Drawing gesture window disappeared"))?;
 let surface_id = pointer.surface().filter(|surface| admits_surface(Some(surface))).ok_or_else(||invalid_page("Original Drawing gesture surface disappeared"))?;
 let pointer_id = pointer.pointer_id().ok_or_else(||invalid_page("Original Drawing pointer disappeared"))?;
 let turn = shape.owner.with_original_mut::<semio_s_artifact_draw_drawing_editor::DrawingInstanceOperationOwner, _>(|owner| {
  let mut output = Emit::default();
  if !owner.has_child_shape_for_pointer(window_id, surface_id, pointer_id) {
   cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: minimal.copy_bytes, ..Default::default() })?;
   cx.consume_fuel(1);
   output.ui_scope = semio_framework::kernel::UiDirtyScope::None;
   return Ok(Some(output))
  }
  let demand = abort_demand();
  if !cx.retained_work_can_enter(demand) { return Ok(None) }
  let mut bodies = Vec::new();
  bodies.try_reserve_exact(1).map_err(|_| invalid_page("Drawing abort invalidation queue allocation failed"))?;
  let mut body = String::new();
  body.try_reserve_exact(LAYOUT_PLAY_BODY_BLUEPRINT.len()).map_err(|_| invalid_page("Drawing abort invalidation id allocation failed"))?;
  body.push_str(LAYOUT_PLAY_BODY_BLUEPRINT);
  let capacity = bodies.capacity() * size_of::<String>() + body.capacity();
  bodies.push(body);
  cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: capacity, ..Default::default() })?;
  cx.consume_fuel(1);
  owner.cancel_child_shape_for_pointer(window_id, surface_id, pointer_id);
  output.ui_scope = semio_framework::kernel::UiDirtyScope::Partial { window_bodies: bodies, panel_bodies: Vec::new(), utilities: false, tools: false, engagements: false, measures: false, labels: false };
  Ok(Some(output))
 })?;
 Ok(turn.flatten())
}
pub struct PageDrawingWork{pub owners:ControlledRetirement<PageDrawingOwners>,pub closing:bool,pub qualified:bool}
impl PageDrawingWork{
 pub fn new()->Self{Self{owners:ControlledRetirement::retain(PageDrawingOwners{pointer:None,pointer_staged:None,shape:None,output:None,preparation:None,mutation:None,authority:None,qualifier:None,lookup:None,drawing:None}),closing:false,qualified:false}}
 pub fn active(&self)->bool{self.owners.original().is_some_and(|owners|owners.pointer.is_some())}
 pub fn receive(&mut self,command:&mut PageDrawingCommand<'_>,shape_active:bool,cx:&mut StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
  if !shape_active && self.owners.original().is_some_and(|owners|owners.pointer_staged.is_some() || owners.pointer.is_some()) { return Err(invalid_page("Original Drawing gesture selection changed").into()) }
  if shape_active && matches!(command, PageDrawingCommand::Down(_) | PageDrawingCommand::Move(_) | PageDrawingCommand::Up(_)) {
   let owners = self.owners.original_mut().ok_or_else(|| invalid_page("Drawing pointer is closing"))?;
   if owners.pointer.is_some() && owners.pointer_staged.is_none() { return Ok(true) }
   if cx.should_yield() || cx.is_cancelled() { return Ok(false) }
   if owners.pointer_staged.is_none() {
    let demand = RetirementDemand { copy_bytes: size_of::<OriginalPagePointer>() + size_of::<Option<StagedSourceAdmission<OriginalPagePointer,OriginalPagePointer>>>(), depth: 1, ..Default::default() };
    if !cx.retained_work_can_enter(demand) { return Ok(false) }
    let Some((paid, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| -> Result<bool, ValueError> {
     if !effect.performed(1)? { return Ok(false) }
     owners.pointer_staged = Some(StagedSourceAdmission::owned(OriginalPagePointer::take(command).ok_or_else(|| invalid_page("Original Drawing pointer changed"))?));
     Ok(true)
    })? else { return Ok(false) };
    cx.consume_fuel(u64::try_from(work).unwrap_or(u64::MAX));
    if paid? { cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })? }
    return Ok(false)
   }
   let staged = owners.pointer_staged.as_mut().unwrap();
   let demand = staged.next_owned_demand()?;
   if !cx.retained_work_can_enter(demand) || cx.fuel_remaining() < staged.next_owned_work_demand()? { return Ok(false) }
   let Some((turn, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| staged.advance_owned(&mut owners.pointer, effect))? else { return Ok(false) };
   cx.consume_fuel(u64::try_from(work).unwrap_or(u64::MAX));
   let progress = match turn.result { Ok(step) => step.progress(), Err(error) => { cx.consume_retained(error.retained_progress())?; return Err(error.into()) } };
   cx.consume_retained(progress)?;
   if staged.terminal_is_empty() { owners.pointer_staged = None }
   return Ok(owners.pointer.is_some() && owners.pointer_staged.is_none())
  }
  Ok(true)
 }
 fn uses_qualification_read(owners:&PageDrawingOwners)->bool{
  owners.pointer.is_some() || owners.qualifier.is_some()&&owners.authority.is_none()&&owners.mutation.is_none()&&owners.preparation.is_none()&&owners.output.is_none()
 }
 pub fn read_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{
  let owners=self.owners.original().ok_or_else(||invalid_page("Drawing command is closing"))?;
  let Some(source)=owners.drawing.as_ref()else{return Ok(RetirementDemand{copy_bytes:(std::mem::size_of::<Self>()*2).max(2*size_of::<Emit<LayoutMutation,LayoutConfigMutation>>()),depth:1,..Default::default()})};
  if source.ready(){return if Self::uses_qualification_read(owners){Ok(RetirementDemand::default())}else{Ok(owners.lookup.as_ref().ok_or_else(||invalid_page("Original Drawing lookup absent"))?.borrow_ready_demand::<DrawingSnapshot>())}}
  if source.needs_member_read(){let Some(lookup)=owners.lookup.as_ref()else{return Ok(OriginalChildMemberLookup::birth_demand())};let loan=lookup.demand::<DrawingSnapshot>();return add_demand(loan,source.demand(body.saturating_sub(loan.copy_bytes))?)}source.demand(body)
 }
 fn stage_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{
  let owners=self.owners.original().ok_or_else(||invalid_page("Drawing command is closing"))?;
  let Some(source)=owners.drawing.as_ref().filter(|source|source.ready())else{return self.read_demand(body)};
  if owners.output.is_some(){return Ok(RetirementDemand{copy_bytes:2*std::mem::size_of::<Emit<LayoutMutation,LayoutConfigMutation>>(),depth:1,..Default::default()})}
  if owners.pointer.is_some() && owners.shape.as_ref().is_none_or(|shape|shape.source.is_none()) {
   let mut demand = owners.shape.as_ref().map_or_else(|| Ok(RetirementDemand { copy_bytes: size_of::<ShapeCommandAdmission>(), depth: 1, ..Default::default() }), |shape| shape.next_demand())?;
   demand.copy_bytes = demand.copy_bytes.max(size_of::<Emit<LayoutMutation,LayoutConfigMutation>>());
   return add_demand(owners.lookup.as_ref().unwrap().borrow_ready_demand::<DrawingSnapshot>(), demand)
  }
  if owners.preparation.is_some(){return Ok(RetirementDemand{copy_bytes:2*std::mem::size_of::<Emit<LayoutMutation,LayoutConfigMutation>>()+std::mem::size_of::<ChildEmitPreparation>(),capacity_bytes:std::mem::size_of::<ChildEmitPreparation>(),depth:1,..Default::default()})}
  if owners.mutation.is_some(){let parent=source.original_parent()?;let member=semio_s_artifact_layout_layout_model::drawing_member_at(parent.get(),source.source())?.ok_or_else(||invalid_page("Original page member disappeared"))?;return ChildEmitPreparation::owned_qualified_birth_demand::<DrawingMutation>("pages".len(),member.handle.child_id.len())}
  if owners.authority.is_some(){return add_demand(owners.lookup.as_ref().unwrap().borrow_ready_demand::<DrawingSnapshot>(),RetirementDemand{copy_bytes:2*size_of::<DrawingMutation>()+size_of::<Emit<LayoutMutation,LayoutConfigMutation>>()+LAYOUT_PLAY_BODY_BLUEPRINT.len(),capacity_bytes:size_of::<String>()+LAYOUT_PLAY_BODY_BLUEPRINT.len(),depth:1,..Default::default()})}
  let Some(qualifier)=owners.qualifier.as_ref()else{return Ok(OriginalChildEditorCommandCursor::birth_demand())};let quote=if self.qualified{qualifier.take_authority_demand()?}else{qualifier.next_demand()?};add_demand(owners.lookup.as_ref().unwrap().demand::<DrawingSnapshot>(),quote)
 }

 pub fn demand(&self,body:usize)->Result<RetirementDemand,ValueError>{
  let stage=self.stage_demand(body)?;
  let demand = if self.owners.original().and_then(|owners|owners.drawing.as_ref()).is_some_and(|source|source.ready()){add_demand(self.read_demand(body)?,stage)?}else{stage};
  add_demand(demand, abort_demand())
 }

 pub fn prepare(&mut self,input:&PageDrawingInput<'_, '_>,cx:&mut StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
  if cx.should_yield()||cx.is_cancelled()||!cx.retained_work_can_enter(self.read_demand(cx.retained_grant().maximum_copy_bytes)?){return Ok(false)}
  let owners=self.owners.original_mut().ok_or_else(||invalid_page("Drawing command is closing"))?;
  if owners.drawing.is_none(){
   if cx.retained_grant().maximum_items<2{return Ok(false)}
   let configured=input.context.and_then(|context|context.window_config);
   let page_id=semio_s_artifact_layout_layout_editor_commands::canvas::window_page_id(configured);
   let index=input.snapshot.pages.iter().position(|page|page.id==page_id).ok_or_else(||invalid_page("Original page Drawing target is absent"))?;
   if input.snapshot.pages[index].background_drawing.is_none(){return Err(invalid_page("Original page has no Drawing member").into())}
   cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<Self>()*2,..Default::default()})?;
   let Some(original)=input.snapshot_read.take_current(input.operation.generation,input.operation.canonical_base_revision,cx)?else{return Ok(false)};
   owners.drawing=Some(OriginalPageDrawingSource::from_original(semio_s_artifact_layout_layout_model::DrawingSourceAddress::Page(index),original));return Ok(false)
  }
  let uses_qualification_read=Self::uses_qualification_read(owners);
  let source=owners.drawing.as_mut().unwrap();
  if source.ready(){
   source.verify_original_parent(input.snapshot)?;
   let configured=input.context.and_then(|context|context.window_config);
   let page_id=semio_s_artifact_layout_layout_editor_commands::canvas::window_page_id(configured);
   let selected=source.source();
   let semio_s_artifact_layout_layout_model::DrawingSourceAddress::Page(index)=selected else{return Err(invalid_page("Original page Drawing target is not a page").into())};
   if input.snapshot.pages.get(index).is_none_or(|page|page.id!=page_id){return Err(invalid_page("Original page Drawing selection changed").into())}
   if uses_qualification_read{return Ok(true)}
   let context=input.context.ok_or_else(||invalid_page("Original Drawing command context is absent"))?;
   let parent=source.original_parent()?;
   let member=semio_s_artifact_layout_layout_model::drawing_member_at(parent.get(),selected)?.ok_or_else(||invalid_page("Original Drawing member reference disappeared"))?;
   let lookup=owners.lookup.as_ref().ok_or_else(||invalid_page("Original Drawing lookup absent"))?;
   let turn=lookup.borrow_ready::<DrawingSnapshot,_>(parent,context.children,MemberKeyRef::root("pages",&member.handle.child_id),input.operation,cx.retained_grant());
   cx.consume_fuel(u64::try_from(turn.work).unwrap_or(u64::MAX));
   let read=match turn.result{Ok(read)=>read,Err(error)=>{cx.consume_retained(error.retained_progress())?;return Err(error.into())}};
   cx.consume_retained(read.progress)?;
   let Some(read)=read.read else{return Ok(false)};
   source.verify_original_read(input.snapshot,selected,&read)?;
   return Ok(true)
  }
  if !source.needs_member_read(){return advance_source(source,input.snapshot,None,cx)}
  if owners.lookup.is_none(){let(lookup,progress)=OriginalChildMemberLookup::admit(cx.retained_grant())?;owners.lookup=Some(lookup);cx.consume_retained(progress)?;cx.consume_fuel(1);return Ok(false)}
  if cx.retained_grant().maximum_items<4{return Ok(false)}
  let context=input.context.ok_or_else(||invalid_page("Original Drawing command context is absent"))?;let parent=source.original_parent()?;
  let member=semio_s_artifact_layout_layout_model::drawing_member_at(parent.get(),source.source())?.ok_or_else(||invalid_page("Original Drawing member reference disappeared"))?;
  let read=DRAWING_CHILD_VECTOR_READ.native.read_original(parent,context.children,MemberKeyRef::root("pages",&member.handle.child_id),input.operation,owners.lookup.as_mut().unwrap(),cx.retained_grant());
  let read=match read{Ok(read)=>read,Err(error)=>{cx.consume_retained(error.retained_progress())?;return Err(error.into())}};cx.consume_retained(read.progress)?;cx.consume_fuel(1);
  let Some(read)=read.read else{return Ok(false)};
  advance_source(source,input.snapshot,Some(&read),cx)
 }


 pub fn step(&mut self,input:&PageDrawingInput<'_, '_>,cx:&mut StepContext<'_>,shape:Option<PageDrawingGesture<'_>>)->Result<Option<Emit<LayoutMutation,LayoutConfigMutation>>,semio_framework_job::OriginalTurnFailure>{
  if let Some(pointer) = self.owners.original().filter(|owners| owners.drawing.is_none()).and_then(|owners| owners.pointer.as_ref()) {
   let pointer = pointer.try_borrow()?;
   let foreign = !admits_surface(pointer.get().surface()) || pointer.get().pointer_id().is_none();
   let release = match pointer.get() { OriginalPagePointer::Up(value) => Some(value), _ => None };
   let invalid = release.is_some_and(|value| !value.cancelled && value.sample().is_none());
   let context = input.context.ok_or_else(||invalid_page("Original Drawing gesture context disappeared"))?;
   let page_id = semio_s_artifact_layout_layout_editor_commands::canvas::window_page_id(context.window_config);
   let missing = input.snapshot.pages.iter().find(|page|page.id == page_id).is_none_or(|page|page.background_drawing.is_none());
   if foreign || invalid || missing {
    let demand = RetirementDemand { copy_bytes: 2*size_of::<Emit<LayoutMutation,LayoutConfigMutation>>(), depth: 1, ..Default::default() };
    if cx.should_yield() || cx.is_cancelled() || !cx.retained_work_can_enter(demand) { return Ok(None) }
    if !foreign && (release.is_some() || matches!(pointer.get(), OriginalPagePointer::Move(_))) {
     return abort_page_drawing_gesture(shape.as_ref().ok_or_else(||invalid_page("Original Drawing gesture owner disappeared"))?, context, pointer.get(), cx)
    }
    cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
    cx.consume_fuel(1);
    let mut output = Emit::default();
    output.ui_scope = semio_framework::kernel::UiDirtyScope::None;
    return Ok(Some(output))
   }
  }
  if !self.prepare(input,cx)?{return Ok(None)}let demand=self.stage_demand(cx.retained_grant().maximum_copy_bytes)?;if cx.should_yield()||cx.is_cancelled()||!cx.retained_work_can_enter(demand){return Ok(None)}
  let owners=self.owners.original_mut().ok_or_else(||invalid_page("Original page Drawing work is closing"))?;
  if owners.output.is_some(){cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})?;cx.consume_fuel(1);return Ok(owners.output.take())}
  if owners.pointer.is_some() && owners.shape.as_ref().is_none_or(|shape|shape.source.is_none()) {
   if owners.shape.is_none() {
    owners.shape = Some(ShapeCommandAdmission::empty());
    cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<ShapeCommandAdmission>(), ..Default::default() })?;
    cx.consume_fuel(1);
    return Ok(None)
   }
   if owners.shape.as_ref().unwrap().staged.is_some() {
    owners.shape.as_mut().unwrap().advance(cx)?;
    return Ok(None)
   }
   let source = owners.drawing.as_ref().unwrap();
   let parent = source.original_parent()?;
   let member = semio_s_artifact_layout_layout_model::drawing_member_at(parent.get(), source.source())?.ok_or_else(|| invalid_page("Original Drawing pointer member disappeared"))?;
   let context = input.context.ok_or_else(|| invalid_page("Original Drawing pointer context disappeared"))?;
   let turn = owners.lookup.as_ref().unwrap().borrow_ready::<DrawingSnapshot,_>(parent, context.children, MemberKeyRef::root("pages", &member.handle.child_id), input.operation, cx.retained_grant());
   cx.consume_fuel(u64::try_from(turn.work).unwrap_or(u64::MAX));
   let read = match turn.result { Ok(read) => read, Err(error) => { cx.consume_retained(error.retained_progress())?; return Err(error.into()) } };
   cx.consume_retained(read.progress)?;
   let Some(read) = read.read else { return Ok(None) };
   source.verify_original_read(input.snapshot, source.source(), &read)?;
   let config = blueprint::config::from_snapshot(context.window_config);
   let page_id = semio_s_artifact_layout_layout_editor_commands::canvas::window_page_id(context.window_config);
   let pointer = owners.pointer.as_ref().unwrap().try_borrow()?;
   let project = |sample, world| project_page_drawing_pointer(source, input.snapshot, &read, page_id, &config, sample, world);
   let admitted_surface = match pointer.get() {
    OriginalPagePointer::Down(value) => admits_surface(value.surface_id.as_deref()) && value.button == 0,
    OriginalPagePointer::Move(value) => admits_surface(value.surface_id.as_deref()),
    OriginalPagePointer::Up(value) => admits_surface(value.surface_id.as_deref()),
   };
   if !admitted_surface { owners.output = Some(Emit::default()); cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Emit<LayoutMutation,LayoutConfigMutation>>(), ..Default::default() })?; cx.consume_fuel(1); return Ok(None) }
   let command = match pointer.get() {
    OriginalPagePointer::Down(value) => {
     let world = project([value.x, value.y, value.width, value.height], [value.world_x, value.world_y])?;
     let canvas = source.canvas().ok_or_else(||invalid_page("Original Drawing canvas disappeared"))?;
     if world[0] < 0.0 || world[1] < 0.0 || world[0] > canvas.width || world[1] > canvas.height {
      return abort_page_drawing_gesture(shape.as_ref().ok_or_else(||invalid_page("Original Drawing gesture owner disappeared"))?, context, pointer.get(), cx)
     }
     DrawingChildShapeCommand::Press { world, shift: value.shift, alt: value.alt, ctrl: value.ctrl, meta: value.meta }
    },
    OriginalPagePointer::Move(value) => { let [x,y] = value.last_sample(); let world = match project([x, y, value.width, value.height], [value.world_x, value.world_y]) { Ok(world) => world, Err(_) => return abort_page_drawing_gesture(shape.as_ref().ok_or_else(||invalid_page("Original Drawing gesture owner disappeared"))?, context, pointer.get(), cx) }; DrawingChildShapeCommand::Move { world, shift: value.shift, alt: value.alt } },
    OriginalPagePointer::Up(value) => DrawingChildShapeCommand::Release { world: if value.cancelled { None } else {
     let Some(sample) = value.sample() else { return abort_page_drawing_gesture(shape.as_ref().ok_or_else(||invalid_page("Original Drawing gesture owner disappeared"))?, context, pointer.get(), cx) };
     match project(sample, [value.world_x, value.world_y]) {
      Ok(world) => Some(world),
      Err(_) => return abort_page_drawing_gesture(shape.as_ref().ok_or_else(||invalid_page("Original Drawing gesture owner disappeared"))?, context, pointer.get(), cx),
     }
    } },
   };
   owners.shape.as_mut().unwrap().begin(command, cx)?;
   return Ok(None)
  }
  if owners.preparation.is_some(){let mut output=Emit::default();output.child_preparations.try_reserve_exact(1).map_err(|_|invalid_page("Original child preparation queue birth failed"))?;let capacity=output.child_preparations.capacity()*std::mem::size_of::<ChildEmitPreparation>();output.child_preparations.push_back(owners.preparation.take().unwrap());owners.output=Some(output);cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,retained_capacity_bytes:capacity,..Default::default()})?;cx.consume_fuel(1);return Ok(None)}
  let source=owners.drawing.as_ref().unwrap();
  if owners.mutation.is_some(){let parent=source.original_parent()?;let member=semio_s_artifact_layout_layout_model::drawing_member_at(parent.get(),source.source())?.ok_or_else(||invalid_page("Original page member disappeared"))?;let result=ChildEmitPreparation::admit_owned_qualified::<DrawingSnapshot,DrawingMutation>("pages",&member.handle.child_id,&mut owners.mutation,&mut owners.authority,cx.retained_grant());match result{Ok(Some((preparation,p)))=>{owners.preparation=Some(preparation);cx.consume_retained(p)?},Ok(None)=>{},Err(error)=>{cx.consume_retained(error.retained_progress())?;return Err(error.into())}}cx.consume_fuel(1);return Ok(None)}
  if owners.authority.is_some() && owners.pointer.is_some() {
   let source = owners.drawing.as_ref().unwrap();
   let parent = source.original_parent()?;
   let member = semio_s_artifact_layout_layout_model::drawing_member_at(parent.get(), source.source())?.ok_or_else(||invalid_page("Original Drawing gesture member disappeared"))?;
   let context = input.context.ok_or_else(||invalid_page("Original Drawing gesture context disappeared"))?;
   let window_id = context.window_id.ok_or_else(||invalid_page("Original Drawing gesture window disappeared"))?;
   let turn = owners.lookup.as_ref().unwrap().borrow_ready::<DrawingSnapshot,_>(parent,context.children,MemberKeyRef::root("pages",&member.handle.child_id),input.operation,cx.retained_grant());
   cx.consume_fuel(u64::try_from(turn.work).unwrap_or(u64::MAX));
   let read = match turn.result { Ok(read)=>read, Err(error)=>{cx.consume_retained(error.retained_progress())?;return Err(error.into())} };
   cx.consume_retained(read.progress)?;
   let Some(read)=read.read else { return Ok(None) };
   source.verify_original_read(input.snapshot,source.source(),&read)?;
   let command = owners.shape.as_ref().unwrap().source.as_ref().unwrap().try_borrow()?;
   let pointer = owners.pointer.as_ref().unwrap().try_borrow()?;
   let surface_id = pointer.get().surface().filter(|surface| admits_surface(Some(surface))).ok_or_else(||invalid_page("Original Drawing gesture surface changed"))?;
   let pointer_id = pointer.get().pointer_id().ok_or_else(||invalid_page("Original Drawing pointer changed"))?;
   let shape = shape.ok_or_else(||invalid_page("Original Drawing gesture owner disappeared"))?;
   cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: 2*size_of::<DrawingMutation>()+size_of::<Emit<LayoutMutation,LayoutConfigMutation>>(), ..Default::default() })?;
   match super::drawing_gesture_dispatch::dispatch_page_drawing_gesture(shape,window_id,surface_id,pointer_id,&read,command,owners.authority.as_ref().unwrap(),input.operation,cx)? {
    super::drawing_gesture_dispatch::PageDrawingGestureAdvance::Pending => {},
    super::drawing_gesture_dispatch::PageDrawingGestureAdvance::Complete { mutation: Some(mutation), .. } => { owners.mutation = Some(mutation); },
    super::drawing_gesture_dispatch::PageDrawingGestureAdvance::Complete { mutation: None, preview_changed } => {
     let mut output = Emit::default();
     output.ui_scope = if preview_changed {
      let mut bodies = Vec::new();
      bodies.try_reserve_exact(1).map_err(|_|invalid_page("Drawing preview invalidation queue allocation failed"))?;
      let mut body = String::new();
      body.try_reserve_exact(LAYOUT_PLAY_BODY_BLUEPRINT.len()).map_err(|_|invalid_page("Drawing preview invalidation id allocation failed"))?;
      body.push_str(LAYOUT_PLAY_BODY_BLUEPRINT);
      let capacity = bodies.capacity()*size_of::<String>() + body.capacity();
      bodies.push(body);
      cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: LAYOUT_PLAY_BODY_BLUEPRINT.len(), retained_capacity_bytes: capacity, ..Default::default() })?;
      semio_framework::kernel::UiDirtyScope::Partial { window_bodies: bodies, panel_bodies: Vec::new(), utilities: false, tools: false, engagements: false, measures: false, labels: false }
     } else { semio_framework::kernel::UiDirtyScope::None };
     owners.output = Some(output);
    },
   }
   return Ok(None)
  }
  if owners.qualifier.is_none(){let(qualifier,p)=OriginalChildEditorCommandCursor::admit(cx.retained_grant())?;owners.qualifier=Some(qualifier);cx.consume_retained(p)?;cx.consume_fuel(1);return Ok(None)}
  if cx.retained_grant().maximum_items<2{return Ok(None)}let context=input.context.ok_or_else(||invalid_page("Original child command context disappeared"))?;let parent=source.original_parent()?;let member=semio_s_artifact_layout_layout_model::drawing_member_at(parent.get(),source.source())?.ok_or_else(||invalid_page("Original member reference disappeared"))?;
  let read=DRAWING_CHILD_VECTOR_READ.native.read_original(parent,context.children,MemberKeyRef::root("pages",&member.handle.child_id),input.operation,owners.lookup.as_mut().unwrap(),cx.retained_grant());let read=match read{Ok(read)=>read,Err(error)=>{cx.consume_retained(error.retained_progress())?;return Err(error.into())}};cx.consume_retained(read.progress)?;cx.consume_fuel(1);let Some(read)=read.read else{return Ok(None)};
  source.verify_original_read(input.snapshot,source.source(),&read)?;
  let qualifier=owners.qualifier.as_mut().unwrap();
  if self.qualified{
   let Some((result,performed))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|source.take_command_authority(qualifier,&read,effect))?else{return Ok(None)};
   cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));
   match result{Ok(step)=>{if let Some(authority)=step.authority{owners.authority=Some(authority)}cx.consume_retained(step.progress)?},Err(error)=>return Err(semio_framework_job::OriginalTurnFailure::debit_original(error,cx))}
  }else{
   let qualified=source.read_qualification()?;
   let qualified_parent=source.qualified_parent()?;
   let command = owners.shape.as_ref().unwrap().source.as_ref().unwrap().try_borrow()?;
   let registration = command.get().registration();
   let turn = cx.with_original_source_effect(cx.retained_grant(),|_,effect|registration.qualify_original(qualified_parent,command,qualified,&read,qualifier,effect))?;
   let Some((result,performed))=turn else{return Ok(None)};
   cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));
   match result{Ok(step)=>{cx.consume_retained(step.progress)?;self.qualified=step.stamp.is_some()},Err(error)=>return Err(semio_framework_job::OriginalTurnFailure::debit_original(error,cx))}
  }Ok(None)
 }

 pub fn terminal_is_empty(&self)->bool{self.owners.terminal_is_empty()}
 pub fn begin_close(&mut self){self.closing=true}
 pub fn close_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{self.owners.next_demand(body)}
 pub fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<semio_framework_job::InteractiveJobCloseStep,semio_framework_job::OriginalTurnFailure>{
  let body=cx.retained_grant().maximum_copy_bytes;
  let d=self.close_demand(body)?;
  let birth=self.owners.requires_original_birth();
  let controlled=semio_framework_value::ErasedSnapshotRetirement::requires_original_control(&self.owners);
  if !birth&&!controlled{return semio_framework_job::close_original_effect_step(cx,d,|effect|self.owners.step(body,effect))}
  let pending=||semio_framework_job::InteractiveJobCloseStep::Pending{progress:Default::default()};
  if cx.retirement_should_yield()||!cx.retained_work_can_enter(d){return Ok(pending())}
  let grant=cx.retained_grant();
  let Some((polled,_))=cx.with_original_source_effect(grant,|cx,effect|cx.with_native_retirement(|native|native.with_original_close(|original|Ok::<_,ValueError>(
   if birth{self.owners.step_original_birth(original,grant)}
   else{semio_framework_value::ErasedSnapshotRetirement::close_original_step(&mut self.owners,original,body,effect)}
  ))))?else{return Ok(pending())};
  let turn=match polled?{
   semio_framework_value::RetainedWorkPoll::Pending{work}=>semio_framework_value::RetainedWorkOutcome{result:Ok(semio_framework_value::RetainedCloneStep::Progress(Default::default())),work},
   semio_framework_value::RetainedWorkPoll::Complete(turn)=>turn,
  };
  let progress=semio_framework_job::receive_original_retained_work(cx,turn)?.progress();
  if self.owners.terminal_is_empty(){Ok(semio_framework_job::InteractiveJobCloseStep::Complete{progress})}
  else{Ok(semio_framework_job::InteractiveJobCloseStep::Pending{progress})}
 }
}

#[cfg(test)]
#[path="../🖼️page-drawing/🧪️.rs"]
mod gesture_admission_tests;

#[cfg(test)]
#[path="../🖼️page-drawing/projection-test.rs"]
mod gesture_projection_tests;

#[cfg(test)]
#[test]
fn admits_exact_blueprint_surface() {
    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("surfaces.json")).unwrap();
    for row in rows {
        assert_eq!(admits_surface(row["id"].as_str()), row["accepted"].as_bool().unwrap(), "{row}");
    }
}
