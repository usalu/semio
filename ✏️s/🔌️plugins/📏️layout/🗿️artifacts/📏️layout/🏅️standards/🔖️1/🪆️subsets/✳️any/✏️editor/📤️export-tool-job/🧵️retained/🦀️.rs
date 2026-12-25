//! 🧵️ Layout export receives its original output roots and runs under the same retained command owner.
use super::*;
use semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::blueprint::{self,transient::LayoutExportReport,LAYOUT_PLAY_WINDOW_BLUEPRINT};
use super::metadata::{LayoutExportMetadataCursor,LayoutExportMetadataInput,PreparedLayoutExportMetadata};
use semio_plugin::retained_command::{ArtifactCommandWork,ArtifactCommandInputs,ArtifactCommandWorkStep};
use semio_framework_value::{ValueError,ValueRefusalKind,RetirementDemand,RetainedCloneProgress};
use semio_framework_value::retirement::controlled::ControlledRetirement;
use semio_framework_job::OriginalTurnFailure;
use semio_s_artifact_layout_layout_export_sources::{drawing, invalid, paid, sum};
use drawing::{MAX_DRAWING_SOURCES, OriginalExportDrawingRead, ParentSource, ordinal};
#[path="🔗️asset.rs"]mod asset;
#[path="🖼️original-image.rs"]mod original_image;
#[path="📦️paged-package.rs"]mod paged_package;
use original_image::OriginalImage;
use paged_package::OriginalPackage;
/// 📮️ Replaces the export report of every Blueprint window the export was run from or beside; a clean export clears it.
fn report_publications(input:&ArtifactCommandInputs<'_,EditorApp<LayoutPlayApp>>,report:Option<LayoutExportReport>)->Result<Vec<semio_plugin::WindowTransientMutation>,semio_plugin::Fault>{
 let Some(context)=input.context else{return Ok(Vec::new())};let Some(view)=context.view_state.as_deref()else{return Ok(Vec::new())};
 view.window_instances.iter().filter(|window|window.window_kind_id==LAYOUT_PLAY_WINDOW_BLUEPRINT).filter_map(|window|view.for_window_instance(&window.id)).map(|window|{
  let addressed=window.window_id==view.window_id;
  let mut state=blueprint::transient::from_snapshot(context.window_transient.as_ref().filter(|_|addressed));
  state.export_report=report.clone().map(Box::new);
  blueprint::transient::addressed(&window,state)
 }).collect()
}
type WorkInput<'a>=ArtifactCommandInputs<'a,EditorApp<LayoutPlayApp>>;
type WorkStep=ArtifactCommandWorkStep<EditorApp<LayoutPlayApp>>;
#[derive(semio_framework_value::RetireOwned)]struct ExportOwners{drawings:Vec<OriginalExportDrawingRead>,parent:Option<ParentSource>,original:Option<store::os_store::snapshot_read::SnapshotRead<LayoutSnapshot>>,sealing:store::os_store::snapshot_read::SnapshotReadSourceStaging<LayoutSnapshot>,metadata:Option<PreparedLayoutExportMetadata>,chunks:Option<ArtifactOutputChunks>}
pub(crate) struct LayoutOriginalExportWork{kind:LayoutExportKind,operation:Operation,page:ExportPage,owners:ControlledRetirement<ExportOwners>,metadata:Option<LayoutExportMetadataCursor>,inner:Option<LayoutExportJob>,image:Option<OriginalImage>,package:Option<OriginalPackage>,sources:[usize;MAX_DRAWING_SOURCES],output_received:bool,snapshot_transfer_paid:bool,closing:bool,completed:bool,choice:Option<ExportChoice>,idle_turns:u32}
/// 🎛️ The pages and raster the command asked for, resolved and admitted before any work starts.
#[derive(Clone, Copy)]
struct ExportChoice {
    pages: semio_s_artifact_layout_layout_engine_export::PageSet,
    scale: f64,
    chosen: bool,
}

#[derive(Clone, Copy)]
enum ExportPage {
    Scan(usize),
    Explicit,
    Visible(usize),
    Several,
}

impl ExportPage {
    fn advance(
        self,
        kind: LayoutExportKind,
        explicit: Option<&str>,
        configured: Option<&str>,
        pages: &[semio_s_artifact_layout_layout_model::Page],
    ) -> Self {
        let Self::Scan(index) = self else { return self };
        if explicit.is_some()
            || !matches!(kind, LayoutExportKind::Png | LayoutExportKind::Svg | LayoutExportKind::Step)
            || pages.len() > semio_s_artifact_layout_layout_engine_export::MAX_LAYOUT_EXPORT_PAGES
        {
            return Self::Explicit;
        }
        let Some(configured) = configured.filter(|id| semio_s_artifact_layout_layout_engine_export::bounded_id(id)) else {
            return Self::Visible(0);
        };
        match pages.get(index) {
            Some(page) if page.id == configured => Self::Visible(index),
            Some(_) => Self::Scan(index + 1),
            None => Self::Visible(0),
        }
    }

    fn resolved<'a>(self, explicit: Option<&'a str>, pages: &'a [semio_s_artifact_layout_layout_model::Page]) -> Result<Option<&'a str>, ValueError> {
        match self {
            Self::Explicit => Ok(explicit),
            Self::Visible(index) => Ok(pages.get(index).map(|page| page.id.as_str())),
            Self::Several => Ok(None),
            Self::Scan(_) => Err(invalid("export page is still resolving")),
        }
    }
}

pub(super) fn explicit_page_id(command: &LayoutCommand) -> Result<Option<&str>, ValueError> {
    Ok(match command {
        LayoutCommand::ExportPng(payload) => payload.page_id.as_deref(),
        LayoutCommand::ExportSvg(payload) => payload.page_id.as_deref(),
        LayoutCommand::ExportPdf(payload) => payload.page_id.as_deref(),
        LayoutCommand::ExportStep(payload) => payload.page_id.as_deref(),
        LayoutCommand::ExportIdml(_) | LayoutCommand::ExportDxf(_) | LayoutCommand::ExportDwg(_) | LayoutCommand::ExportPackage(_) | LayoutCommand::ExportJson(_) => None,
        _ => return Err(invalid("export original command does not name an export")),
    })
}

/// 📄️ The page choice, scale and dpi of the export command.
fn export_choices(command: &LayoutCommand) -> (Option<&str>, Option<f64>, Option<u32>) {
    match command {
        LayoutCommand::ExportPng(payload) => (payload.pages.as_deref(), payload.scale, payload.dpi),
        LayoutCommand::ExportSvg(payload) => (payload.pages.as_deref(), None, None),
        LayoutCommand::ExportPdf(payload) => (payload.pages.as_deref(), None, None),
        _ => (None, None, None),
    }
}

/// 🚦️ Reads the choices of the command against the document and refuses what cannot be exported, naming why.
fn resolve_choice(kind: LayoutExportKind, visible: ExportPage, configured: Option<&str>, command: &LayoutCommand, document: &LayoutSnapshot) -> Result<(ExportChoice, ExportPage), OriginalTurnFailure> {
    use semio_s_artifact_layout_layout_engine_export::{check_raster, page_selection, pages_fault, raster_scale, resolution_fault, PageSet, MAX_LAYOUT_EXPORT_PAGES};
    let explicit = explicit_page_id(command)?;
    let (choice, scale, dpi) = export_choices(command);
    let implied = if kind == LayoutExportKind::Pdf { "all" } else { "active" };
    let choice = choice.map(str::trim).filter(|choice| !choice.is_empty() && !(explicit.is_some() && *choice == implied));
    let scale = raster_scale(scale, dpi).ok_or_else(resolution_fault)?;
    let count = document.pages.len();
    let (pages, page) = match choice {
        Some(choice) => {
            let active = configured.and_then(|id| document.pages.iter().take(MAX_LAYOUT_EXPORT_PAGES).position(|page| page.id == id)).unwrap_or(0);
            let pages = page_selection(choice, active, count).filter(|_| explicit.is_none()).ok_or_else(|| pages_fault(choice, count))?;
            let page = match (pages.count(), pages.nth(0)) {
                (1, Some(index)) => ExportPage::Visible(index),
                _ => ExportPage::Several,
            };
            (pages, page)
        }
        None => (PageSet::default(), visible),
    };
    if kind == LayoutExportKind::Png {
        let single = page.resolved(explicit, &document.pages)?;
        let selected = |index: usize, id: &str| if pages.is_empty() { single == Some(id) } else { pages.contains(index) };
        check_raster(document.pages.iter().enumerate().filter(|(index, page)| selected(*index, &page.id)).map(|(_, page)| (page.width, page.height)), scale)?;
    }
    Ok((ExportChoice { pages, scale, chosen: choice.is_some() || explicit.is_some() }, page))
}

fn configured_page_id<'a>(input: &'a WorkInput<'_>) -> Option<&'a str> {
    semio_s_artifact_layout_layout_editor_commands::canvas::window_active_page_id(input.context?.window_config.as_ref()?)
}

fn metadata_input<'a>(kind: LayoutExportKind, page: ExportPage, input: &'a WorkInput<'_>) -> Result<LayoutExportMetadataInput<'a>, ValueError> {
    Ok(LayoutExportMetadataInput {
        kind,
        name: &input.snapshot.name,
        page_id: page.resolved(explicit_page_id(input.command)?, &input.snapshot.pages)?,
        archive: matches!(page, ExportPage::Several) && matches!(kind, LayoutExportKind::Png | LayoutExportKind::Svg),
        document_id: &input.operation.parent_document_id,
        revision: &input.operation.canonical_base_revision,
    })
}
impl LayoutOriginalExportWork{
 pub fn new(kind:LayoutExportKind,operation:Operation)->Self{Self{kind,operation,page:ExportPage::Scan(0),owners:ControlledRetirement::retain(ExportOwners{drawings:Vec::new(),parent:None,original:None,sealing:Default::default(),metadata:None,chunks:None}),metadata:None,inner:None,image:None,package:None,sources:[0;MAX_DRAWING_SOURCES],output_received:false,snapshot_transfer_paid:false,closing:false,completed:false,choice:None,idle_turns:0}}
 fn pending()->WorkStep{WorkStep::Pending{stage:"layout.export.original",preview:b""}}
 fn transition<T>()->RetirementDemand{RetirementDemand{copy_bytes:2*std::mem::size_of::<Option<T>>(),depth:1,..Default::default()}}
 fn inner_birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:2*std::mem::size_of::<LayoutExportJob>()+2*std::mem::size_of::<LayoutExportRequest>()+2*std::mem::size_of::<Arc<LayoutSnapshot>>(),depth:1,..Default::default()}}
 fn download_demand()->RetirementDemand{RetirementDemand{copy_bytes:2*std::mem::size_of::<ArtifactDownloadOutput>()+2*std::mem::size_of::<WorkStep>()+std::mem::size_of::<bool>(),depth:1,..Default::default()}}
 fn enter(cx:&StepContext<'_>,demand:RetirementDemand,items:usize)->bool{!cx.should_yield()&&!cx.is_cancelled()&&cx.retained_grant().maximum_items>=items&&cx.retained_work_can_enter(demand)}
 fn consume(cx:&mut StepContext<'_>,demand:RetirementDemand,capacity:usize)->Result<(),OriginalTurnFailure>{cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,retained_capacity_bytes:capacity,released_bytes:demand.release_bytes})?;cx.consume_fuel(1);Ok(())}
 fn admit_metadata(&mut self,cx:&mut StepContext<'_>)->Result<(),OriginalTurnFailure>{
  Self::consume(cx,Self::transition::<LayoutExportMetadataCursor>(),0)?;
  let(metadata,progress)=LayoutExportMetadataCursor::admit(cx.retained_grant())?;
  self.metadata=Some(metadata);
  cx.consume_retained(progress)?;
  Ok(())
 }
 fn parent_demand(&self)->Result<RetirementDemand,ValueError>{
  let owners=self.owners.original().ok_or_else(||invalid("export original sources are closing"))?;
  if owners.parent.is_none()||!owners.sealing.terminal_is_empty(){
   if owners.original.is_none()&&owners.sealing.terminal_is_empty(){return if self.snapshot_transfer_paid{Ok(RetirementDemand{depth:1,..Default::default()})}else{Ok(Self::transition::<store::os_store::snapshot_read::SnapshotRead<LayoutSnapshot>>())}}
   if owners.sealing.is_staged(){return owners.sealing.next_demand()}
   return Ok(Self::transition::<store::os_store::snapshot_read::SnapshotRead<LayoutSnapshot>>())
  }
  Ok(Default::default())
 }
 fn prepare_parent(&mut self,input:&WorkInput<'_>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  let demand=self.parent_demand()?;if !Self::enter(cx,demand,1){return Ok(false)}
  if !self.inner.as_ref().is_some_and(|inner|inner.is_stepped_by(cx.operation(),cx.generation())){return Err(invalid("export original operation changed").into())}
  let owners=self.owners.original_mut().ok_or_else(||invalid("export original sources are closing"))?;
  if owners.parent.is_none()||!owners.sealing.terminal_is_empty(){
   if owners.original.is_none()&&owners.sealing.terminal_is_empty(){
    if !self.snapshot_transfer_paid{Self::consume(cx,demand,0)?;self.snapshot_transfer_paid=true;return Ok(false)}
    let Some(original)=input.snapshot_read.take_current(input.operation.generation,input.operation.canonical_base_revision,cx)?else{return Ok(false)};owners.original=Some(original);self.snapshot_transfer_paid=false;return Ok(false)
   }
   if let Some(original)=owners.original.take(){if let Err((error,original))=owners.sealing.begin(original){owners.original=Some(original);cx.consume_retained(error.retained_progress())?;return Err(error.into())}Self::consume(cx,demand,0)?;return Ok(false)}
   let grant=cx.retained_grant();let Some((turn,work))=cx.with_original_source_effect(grant,|_,effect|owners.sealing.step(&mut owners.parent,effect))?else{return Ok(false)};cx.consume_work(work);paid(cx,turn.result,|step|step.progress())?;return Ok(false)
  }
  Ok(true)
 }
 fn package_work_demand(&self,input:&WorkInput<'_>,inner:&LayoutExportJob,body:usize)->Result<RetirementDemand,ValueError>{
  let owners=self.owners.original().ok_or_else(||invalid("package original roots are closing"))?;
  if owners.parent.is_none()||!owners.sealing.terminal_is_empty(){return self.parent_demand()}
  match self.package.as_ref(){Some(package)=>package.demand(owners.parent.as_ref().ok_or_else(||invalid("package original parent absent"))?,input,inner,body),None=>Ok(OriginalPackage::birth_demand())}
 }
 fn advance_package(&mut self,input:&WorkInput<'_>,cx:&mut StepContext<'_>)->Result<semio_s_artifact_layout_layout_engine_export::LayoutExportWorkTurn,OriginalTurnFailure>{
  use semio_s_artifact_layout_layout_engine_export::LayoutExportWorkTurn;
  if self.owners.original().is_none_or(|owners|owners.parent.is_none()||!owners.sealing.terminal_is_empty()){
   self.prepare_parent(input,cx)?;
   return Ok(LayoutExportWorkTurn::Pending)
  }
  let parent=self.owners.original().and_then(|owners|owners.parent.as_ref()).ok_or_else(||invalid("package original parent absent"))?;
  if let Some(package)=self.package.as_mut(){return package.advance(parent,input,self.inner.as_mut().ok_or_else(||invalid("export inner absent"))?,cx)}
  self.package=OriginalPackage::new(parent,input,cx)?;
  Ok(LayoutExportWorkTurn::Pending)
 }
 fn drawing_demand(&self,address:semio_s_artifact_layout_layout_model::DrawingSourceAddress,input:&WorkInput<'_>)->Result<RetirementDemand,ValueError>{let owners=self.owners.original().ok_or_else(||invalid("export original sources are closing"))?;if owners.parent.is_none()||!owners.sealing.terminal_is_empty(){if owners.original.is_none()&&owners.sealing.terminal_is_empty(){return if self.snapshot_transfer_paid{Ok(RetirementDemand{depth:1,..Default::default()})}else{Ok(Self::transition::<store::os_store::snapshot_read::SnapshotRead<LayoutSnapshot>>())}}if owners.sealing.is_staged(){return owners.sealing.next_demand()}return Ok(Self::transition::<store::os_store::snapshot_read::SnapshotRead<LayoutSnapshot>>())}let index=self.sources[ordinal(address)?];if index==0{return Ok(RetirementDemand{copy_bytes:2*std::mem::size_of::<OriginalExportDrawingRead>()+3*std::mem::size_of::<usize>(),capacity_bytes:if owners.drawings.capacity()==0{MAX_DRAWING_SOURCES*std::mem::size_of::<OriginalExportDrawingRead>()}else{0},depth:1,..Default::default()})}let read=&owners.drawings[index-1];if read.ready(){sum(OriginalExportDrawingRead::provider_demand()?,self.inner.as_ref().ok_or_else(||ValueError::invariant("inner absent"))?.original_work_demand()?)}else{read.demand(owners.parent.as_ref().ok_or_else(||invalid("export parent absent"))?,address,&drawing::OriginalExportDrawingContext{snapshot:input.snapshot,children:&input.context.ok_or_else(||invalid("export original child context is absent"))?.children,operation:input.operation})}}
 fn prepare_drawing(&mut self,address:semio_s_artifact_layout_layout_model::DrawingSourceAddress,input:&WorkInput<'_>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  let demand=self.drawing_demand(address,input)?;if !Self::enter(cx,demand,2){return Ok(false)}
  if self.owners.original().is_none_or(|owners|owners.parent.is_none()||!owners.sealing.terminal_is_empty()){return self.prepare_parent(input,cx)}
  let owners=self.owners.original_mut().ok_or_else(||invalid("export original sources are closing"))?;
  let source=ordinal(address)?;let index=self.sources[source];if index==0{if owners.drawings.len()==MAX_DRAWING_SOURCES{return Err(invalid("export original Drawing source count exceeds its bound").into())}let capacity=if owners.drawings.capacity()==0{owners.drawings.try_reserve_exact(MAX_DRAWING_SOURCES).map_err(|_|invalid("export original Drawing source backing birth failed"))?;owners.drawings.capacity()*std::mem::size_of::<OriginalExportDrawingRead>()}else{0};owners.drawings.push(OriginalExportDrawingRead::new());self.sources[source]=owners.drawings.len();Self::consume(cx,demand,capacity)?;return Ok(false)}
  owners.drawings[index-1].advance(owners.parent.as_ref().ok_or_else(||invalid("export parent absent"))?,address,drawing::OriginalExportDrawingContext{snapshot:input.snapshot,children:&input.context.ok_or_else(||invalid("export original child context is absent"))?.children,operation:input.operation},cx)
 }
 fn image_demand(&self,index:usize,input:&WorkInput<'_>,inner:&LayoutExportJob,body:usize)->Result<RetirementDemand,ValueError>{
  let owners=self.owners.original().ok_or_else(||invalid("export Original sources are closing"))?;
  if owners.parent.is_none()||!owners.sealing.terminal_is_empty(){return self.parent_demand()}
  match self.image.as_ref(){Some(image)=>image.demand(index,self.kind,owners.parent.as_ref().ok_or_else(||invalid("export Original parent absent"))?,input,inner,body),None=>OriginalImage::birth_demand()}
 }
 fn prepare_image(&mut self,index:usize,input:&WorkInput<'_>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if self.owners.original().is_none_or(|owners|owners.parent.is_none()||!owners.sealing.terminal_is_empty()){
   self.prepare_parent(input,cx)?;
   return Ok(false)
  }
  let parent=self.owners.original().and_then(|owners|owners.parent.as_ref()).ok_or_else(||invalid("export Original parent absent"))?;
  let inner=self.inner.as_mut().ok_or_else(||invalid("export inner absent"))?;
  let card=inner.wants_card_original(index);
  let turn=match self.image.as_mut(){
   Some(image)=>image.advance(self.kind,parent,input,inner,cx),
   None=>OriginalImage::begin(index,card,parent,input,cx).map(|image|self.image=image),
  };
  match turn{
   Err(_) if card&&!cx.is_cancelled()=>{
    inner.reject_original_card_asset(index);
    if let Some(image)=self.image.as_mut(){image.release()}
    Ok(true)
   }
   turn=>turn.map(|()|false),
  }
 }
 fn close_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{if let Some(package)=self.package.as_ref(){return if package.terminal_is_empty(){Ok(Self::transition::<OriginalPackage>())}else{package.close_demand(body)}}if let Some(image)=self.image.as_ref(){return if image.terminal_is_empty(){Ok(Self::transition::<OriginalImage>())}else{image.close_demand(body)}}if let Some(inner)=self.inner.as_ref(){return if inner.terminal_is_empty(){Ok(Self::transition::<LayoutExportJob>())}else{inner.close_demand()}}if !self.owners.terminal_is_empty(){return self.owners.next_demand(body)}if let Some(metadata)=self.metadata.as_ref(){return if metadata.terminal_is_empty(){Ok(Self::transition::<LayoutExportMetadataCursor>())}else{Ok(metadata.close_demand())}}Ok(Default::default())}
}
impl ArtifactCommandWork<EditorApp<LayoutPlayApp>> for LayoutOriginalExportWork{
 fn tool_id(&self)->&'static str{self.kind.tool_id()}
 fn extent(&self,command:&LayoutCommand,_:&LayoutSnapshot,_:&protocol::InteractionState,_:Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<LayoutPlayApp>>>)->Option<usize>{(!self.completed&&command.command_id()==self.kind.tool_id()).then_some(1)}
 fn receive_original_output_chunks(&mut self,chunks:&mut Option<ArtifactOutputChunks>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{let owners=self.owners.original_mut().ok_or_else(||invalid("export original output receiver is closing"))?;if self.output_received{if chunks.is_some(){return Err(invalid("export original output queue was replaced after transfer").into())}return Ok(true)}let demand=Self::transition::<ArtifactOutputChunks>();if !Self::enter(cx,demand,1){return Ok(false)}if chunks.is_none(){return Err(invalid("export actual supplied output queue is absent").into())}owners.chunks=chunks.take();self.output_received=true;Self::consume(cx,demand,0)?;Ok(true)}
 fn work_demands(&self,input:&WorkInput<'_>,body:usize)->Result<RetirementDemand,ValueError>{if self.closing||self.completed{return Err(invalid("export original work is terminal"))}if matches!(self.page,ExportPage::Scan(_)){return Ok(Self::transition::<ExportPage>())}if self.choice.is_none(){return Ok(Self::transition::<ExportChoice>())}if self.inner.is_none(){if self.owners.original().ok_or_else(||invalid("export original sources are closing"))?.metadata.is_some(){return Ok(Self::inner_birth_demand())}return match self.metadata.as_ref(){None=>sum(LayoutExportMetadataCursor::birth_demand(),Self::transition::<LayoutExportMetadataCursor>()),Some(metadata)if metadata.ready()=>sum(metadata.take_ready_demand(),Self::transition::<PreparedLayoutExportMetadata>()),Some(metadata)=>metadata.next_demand(metadata_input(self.kind,self.page,input)?)}}if let Some(image)=self.image.as_ref().filter(|image|image.is_releasing()){return image.close_demand(body)}let inner=self.inner.as_ref().ok_or_else(||invalid("export inner absent"))?;if self.image.as_ref().is_some_and(OriginalImage::terminal_is_empty){return Ok(Self::transition::<OriginalImage>())}if inner.commit_ready(){return Ok(Self::download_demand())}if let Some(index)=inner.required_original_image(){return self.image_demand(index,input,inner,body)}match inner.required_drawing_source(){Some(address)=>self.drawing_demand(address,input),None if self.kind==LayoutExportKind::Package=>self.package_work_demand(input,inner,body),None=>inner.original_work_demand()}}
 fn step(&mut self,input:&WorkInput<'_>,cx:&mut StepContext<'_>)->Result<WorkStep,OriginalTurnFailure>{
  let before=cx.retained_progress();
  let step=self.advance_export(input,cx)?;
  if !matches!(step,WorkStep::Pending{..})||cx.retained_progress()!=before{self.idle_turns=0;return Ok(step)}
  self.idle_turns+=1;
  if self.idle_turns>=IDLE_EXPORT_TURNS{return Err(ValueError::new(ValueRefusalKind::WorkLimit,format!("layout export made no progress for {IDLE_EXPORT_TURNS} turns at {}: needs {:?}, granted {:?}",self.inner.as_ref().map_or("its start",LayoutExportJob::stage_name),self.work_demands(input,cx.retained_grant().maximum_copy_bytes)?,cx.retained_grant())).into())}
  cx.consume_fuel(cx.fuel_remaining());
  Ok(step)
 }
 fn reports_progress(&self)->bool{true}
 fn begin_close(&mut self){self.closing=true;if let Some(inner)=self.inner.as_mut(){inner.begin_close()}if let Some(metadata)=self.metadata.as_mut(){metadata.begin_close()}}
 fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<InteractiveJobCloseStep,OriginalTurnFailure>{
  self.begin_close();
  if let Some(package)=self.package.as_mut(){
   if !package.terminal_is_empty(){return Self::close_child(cx,|cx|package.close_step(cx))}
   let demand=Self::transition::<OriginalPackage>();if !Self::enter_close(cx,demand){return Ok(InteractiveJobCloseStep::Pending{progress:Default::default()})}
   self.package.take();Self::consume(cx,demand,0)?;
   return Ok(InteractiveJobCloseStep::Pending{progress:RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}})
  }
  if let Some(image)=self.image.as_mut(){
   if !image.terminal_is_empty(){return Self::close_child(cx,|cx|image.close_step(cx))}
   let demand=Self::transition::<OriginalImage>();if !Self::enter_close(cx,demand){return Ok(InteractiveJobCloseStep::Pending{progress:Default::default()})}
   self.image.take();Self::consume(cx,demand,0)?;
   return Ok(InteractiveJobCloseStep::Pending{progress:RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}})
  }
  if let Some(inner)=self.inner.as_mut(){if !inner.terminal_is_empty(){return inner.close_step(cx).map(|step|InteractiveJobCloseStep::Pending{progress:step.progress()})}}
  let demand=self.close_demand(cx.retained_grant().maximum_copy_bytes)?;if !Self::enter_close(cx,demand){return Ok(InteractiveJobCloseStep::Pending{progress:Default::default()})}
  if self.inner.is_some(){if !self.inner.as_ref().ok_or_else(||invalid("export inner absent"))?.drawing_consumers_terminal_is_empty(){return Err(invalid("export original Drawing consumers remain live before their source return").into())}self.inner.take();Self::consume(cx,demand,0)?;return Ok(InteractiveJobCloseStep::Pending{progress:RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}})}
  if !self.owners.terminal_is_empty(){let body=cx.retained_grant().maximum_copy_bytes;let demand=self.owners.next_demand(body)?;return semio_framework_job::close_original_effect_step(cx,demand,|effect|self.owners.step(body,effect))}
  if let Some(metadata)=self.metadata.as_mut(){let progress=if metadata.terminal_is_empty(){self.metadata=None;RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}}else{metadata.close_step(cx.retained_grant())?};cx.consume_retained(progress)?;if progress.copied_items>0{cx.consume_fuel(1)}return Ok(InteractiveJobCloseStep::Pending{progress})}
  Ok(InteractiveJobCloseStep::Complete{progress:Default::default()})
 }
 fn next_close_copy_byte_demand(&self)->Result<usize,ValueError>{Ok(self.close_demand(0)?.copy_bytes)}
 fn next_close_capacity_byte_demand(&self,body:usize)->Result<usize,ValueError>{Ok(self.close_demand(body)?.capacity_bytes)}
 fn next_close_release_byte_demand(&self)->Result<usize,ValueError>{Ok(self.close_demand(0)?.release_bytes)}
 fn next_close_depth_demand(&self)->Result<usize,ValueError>{Ok(self.close_demand(0)?.depth)}
 fn terminal_is_empty(&self)->bool{self.closing&&self.package.is_none()&&self.image.is_none()&&self.inner.is_none()&&self.metadata.is_none()&&self.owners.terminal_is_empty()}
 fn terminal_frame_release_bytes(&self)->Option<usize>{self.terminal_is_empty().then_some(std::mem::size_of::<Self>())}
}
/// ⏳️ Consecutive turns an export may stand still before it ends with its stage and figures instead of waiting on.
const IDLE_EXPORT_TURNS:u32=256;

impl LayoutOriginalExportWork {
 fn advance_export(&mut self,input:&WorkInput<'_>,cx:&mut StepContext<'_>)->Result<WorkStep,OriginalTurnFailure>{
  if self.closing||self.completed||input.command.command_id()!=self.kind.tool_id(){return Err(invalid("export original work command or phase changed").into())}let demand=self.work_demands(input,cx.retained_grant().maximum_copy_bytes)?;
  if matches!(self.page,ExportPage::Scan(_)) {
   if !Self::enter(cx,demand,1){return Ok(Self::pending())}
   let next=self.page.advance(self.kind,explicit_page_id(input.command)?,configured_page_id(input),&input.snapshot.pages);
   Self::consume(cx,demand,0)?;
   self.page=next;
   return Ok(Self::pending());
  }
  if self.choice.is_none() {
   if !Self::enter(cx,demand,1){return Ok(Self::pending())}
   let (choice, page) = resolve_choice(self.kind, self.page, configured_page_id(input), input.command, input.snapshot)?;
   Self::consume(cx,demand,0)?;
   (self.choice, self.page) = (Some(choice), page);
   return Ok(Self::pending());
  }
  if let Some(image)=self.image.as_mut().filter(|image|image.is_releasing()){image.close_step(cx)?;return Ok(Self::pending())}
  if !Self::enter(cx,demand,2){return Ok(Self::pending())}
  if self.inner.is_none(){if self.metadata.is_none()&&self.owners.original().ok_or_else(||invalid("export original roots are closing"))?.metadata.is_none(){self.admit_metadata(cx)?;return Ok(Self::pending())}let owners=self.owners.original_mut().ok_or_else(||invalid("export original roots are closing"))?;if owners.metadata.is_none(){let metadata=self.metadata.as_mut().ok_or_else(||invalid("export metadata absent"))?;if metadata.ready(){Self::consume(cx,Self::transition::<PreparedLayoutExportMetadata>(),0)?;let result=metadata.take_ready(cx.retained_grant());if let Some((prepared,_))=paid(cx,result,|step|step.as_ref().map_or(Default::default(),|step|step.1))?{owners.metadata=Some(prepared)}return Ok(Self::pending())}let result=metadata.advance(metadata_input(self.kind,self.page,input)?,cx.retained_grant());paid(cx,result,|step|step.progress)?;cx.consume_fuel(1);return Ok(Self::pending())}
   let supplier=input.snapshot_owner.ok_or_else(||invalid("export original snapshot supplier is absent"))?;if !std::ptr::eq(supplier.as_ref(),input.snapshot){return Err(invalid("export original snapshot supplier differs from actual input").into())}let metadata=owners.metadata.as_mut().ok_or_else(||invalid("export metadata absent"))?;let chunks=owners.chunks.take().ok_or_else(||invalid("export original output roots disappeared before core birth"))?;let request=LayoutExportRequest{kind:self.kind,page_id:metadata.page_id.take(),snapshot:Arc::clone(supplier),preflight_json:None,parent_document_id:std::mem::take(&mut metadata.parent_document_id),canonical_base_revision_hex:std::mem::take(&mut metadata.canonical_base_revision_hex)};let choice=self.choice.ok_or_else(||invalid("export choice is unresolved"))?;self.inner=Some(LayoutExportJob::from_admitted(self.operation,(cx.operation(),cx.generation()),request,chunks).with_original_images().with_pages(choice.pages).with_raster_scale(choice.scale));Self::consume(cx,demand,0)?;return Ok(Self::pending())
  }
  if self.image.as_ref().is_some_and(OriginalImage::terminal_is_empty){self.image.take();Self::consume(cx,demand,0)?;return Ok(Self::pending())}
  if let Some(index)=self.inner.as_ref().ok_or_else(||invalid("export inner absent"))?.required_original_image(){self.prepare_image(index,input,cx)?;return Ok(Self::pending())}
  if self.inner.as_ref().ok_or_else(||invalid("export inner absent"))?.commit_ready(){let owners=self.owners.original_mut().ok_or_else(||invalid("export original output metadata is closing"))?;let metadata=owners.metadata.as_mut().ok_or_else(||invalid("export original output metadata disappeared"))?;let chunks=self.inner.as_mut().ok_or_else(||invalid("export inner absent"))?.output_chunks.take().ok_or_else(||invalid("export sealed output lost its actual supplied queue"))?;let download=ArtifactDownloadOutput{filename:std::mem::take(&mut metadata.filename),mime_type:std::mem::take(&mut metadata.mime_type),encoding:metadata.encoding.take(),chunks,media_export_handle:None,media_export_metadata:None,notices:Vec::new()};let inner=self.inner.as_ref().ok_or_else(||invalid("export inner absent"))?;let chosen=self.choice.is_some_and(|choice|choice.chosen);let report=LayoutExportReport::of(inner.losses().into_iter().filter(|(code,_)|!(chosen&&code=="layout.export.other-pages-omitted"))).map(|report|report.explained(|card|inner.card_issue(card)));let ephemeral=EphemeralEmit{window_transient:report_publications(input,report).map_err(|_|invalid("export report window is not a mounted Blueprint window"))?,..Default::default()};self.completed=true;Self::consume(cx,demand,0)?;return Ok(WorkStep::CompleteDownload{download,ephemeral})}
  let required=self.inner.as_ref().ok_or_else(||invalid("export inner absent"))?.required_drawing_source();let turn=if required.is_none()&&self.kind==LayoutExportKind::Package{self.advance_package(input,cx)?}else if let Some(address)=required{if !self.prepare_drawing(address,input,cx)?{return Ok(Self::pending())}let owners=self.owners.original().ok_or_else(||invalid("export original sources are closing"))?;let index=self.sources[ordinal(address)?]-1;owners.drawings[index].advance_core(owners.parent.as_ref().ok_or_else(||invalid("export parent absent"))?,address,self.inner.as_mut().ok_or_else(||invalid("export inner absent"))?,cx)?}else{let inner=self.inner.as_mut().ok_or_else(||invalid("export inner absent"))?;loop{let turn=inner.advance_original_work(cx,None)?;if turn!=semio_s_artifact_layout_layout_engine_export::LayoutExportWorkTurn::Progress||cx.fuel_remaining()==0||cx.should_yield()||cx.is_cancelled()||inner.required_drawing_source().is_some()||inner.required_original_image().is_some()||inner.commit_ready(){break turn}}};
  Ok(match turn{semio_s_artifact_layout_layout_engine_export::LayoutExportWorkTurn::Pending=>Self::pending(),semio_s_artifact_layout_layout_engine_export::LayoutExportWorkTurn::Progress|semio_s_artifact_layout_layout_engine_export::LayoutExportWorkTurn::Ready=>WorkStep::Progress{stage:"layout.export.original",preview:self.inner.as_ref().and_then(LayoutExportJob::page_progress).map_or(&b""[..],|(page,total)|semio_s_artifact_layout_layout_engine_export::page_progress_preview(page,total))}})
 }

 fn enter_close(cx:&StepContext<'_>,demand:RetirementDemand)->bool {
  !cx.retirement_should_yield()&&cx.retained_grant().maximum_items>0&&cx.retained_work_can_enter(demand)
 }

 fn close_child(cx:&mut StepContext<'_>,close:impl FnOnce(&mut StepContext<'_>)->Result<(),OriginalTurnFailure>)->Result<InteractiveJobCloseStep,OriginalTurnFailure> {
  use semio_plugin::app::{original_lifecycle_delta,original_lifecycle_net_after};
  let before=cx.retained_progress();
  let reserved_before=cx.reserved_return_progress();
  close(cx)?;
  let after=original_lifecycle_net_after(cx.retained_progress(),reserved_before,cx.reserved_return_progress());
  Ok(InteractiveJobCloseStep::Pending{progress:original_lifecycle_delta(before,after)?})
 }
}

#[cfg(test)]#[path="🧪️tests.rs"]mod tests;

