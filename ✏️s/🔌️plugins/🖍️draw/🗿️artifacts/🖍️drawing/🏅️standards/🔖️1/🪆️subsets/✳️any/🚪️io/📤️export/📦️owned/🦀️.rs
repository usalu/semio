//! 📤️ One genuine captured document producer supplies original PNG, SVG, PDF, DXF, DWG, TXT and JSON bytes.
use semio_s_artifact_draw_drawing_model::DrawingLayerNode;
use semio_s_artifact_draw_drawing_scene::picture::PicturePixels;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_scene::preparation::{DocumentRasterJob, DocumentRasterRetirement, DocumentSceneViewport, DocumentVectorJob, DocumentVectorRetirement, DocumentScenePlan, DocumentSceneLimits, DocumentAlgorithmLimits, DocumentSceneNode, DocumentSceneContent, RasterSelection};
use semio_plugin::Fault;
use semio_framework::io_schema::{IoError,IoOutcome,IoPayload,IoResult};
use semio_os_kernel::io::io_mechanism::IoRunControl;
use semio_s_artifact_draw_drawing_io::losses::Losses;
use semio_framework_job::OriginalDomainFailure;
use semio_framework_pixels::{RasterImage, png_encoding::PngEncodeJob};
use semio_framework_value::RetirementDemand;
use semio_os_kernel::io::io_mechanism::OwnedSerializerOutput;
use semio_framework_value::{OriginalRetirementFailure, OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, retirement::controlled::ControlledRetirement,retained_clone::{RetainedCloneGrant,RetainedCloneProgress},ValueError};
use crate::serializers::artifacts::svg::v1_1::any::write::{SvgWriteJob, SvgWriteRetirement, SvgWriteLimits};
use crate::serializers::artifacts::pdf::v1_4::any::write::{PdfWriteJob, PdfWriteRetirement, PdfWriteLimits};
use semio_s_artifact_draw_drawing_scene_paint::scene::{ScenePaintJob, ScenePaintRetirement, PreparedScene, PaintedSceneLimits};
pub const RAW_OUTPUT_LIMIT:usize=25_165_824;
/// 📥️ Largest JSON a document import reads; a longer export could not be opened again.
pub const JSON_OUTPUT_LIMIT:usize=16_777_216;
/// 📤️ One export request; a non-empty `selection` restricts PNG, SVG and PDF to those layers, and `transparent: false` paints a white background.
#[derive(Clone)]
pub struct ExportOptions{pub format:&'static str,pub width:Option<u32>,pub height:Option<u32>,pub transparent:bool,pub scale:Option<f64>,pub selection:Vec<String>}
pub const SELECTION_LIMIT:usize=1024;
fn backdrop(plan:&mut DocumentScenePlan,[x,y,width,height]:[f64;4]){
 use semio_s_artifact_draw_drawing_model::{FillStyle,PathSegment,fill_rule::FillRule};
 let segments=vec![PathSegment::Move{to:[x,y]},PathSegment::Line{to:[x+width,y]},PathSegment::Line{to:[x+width,y+height]},PathSegment::Line{to:[x,y+height]},PathSegment::Close];
 plan.nodes.insert(0,DocumentSceneNode{source_path:Vec::new(),locked_ancestors:0,id:"export-background".into(),groups:Vec::new(),transform:[1.0,0.0,0.0,1.0,0.0,0.0],opacity:1.0,blend_mode:"normal".into(),visible:true,content:DocumentSceneContent::Path{segments,fill_rule:FillRule::Nonzero,fill:Some(FillStyle::Solid{color:[1.0;4]}),stroke:None}});
}
#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
struct OutputOwners{selection:Vec<String>,semio_layers:Vec<semio_s_artifact_stdio_semio_drawing::schema::snapshot::DrawLayer>,semio_styles:Vec<semio_s_artifact_stdio_semio_drawing::schema::snapshot::DrawStyle>,semio_drawing:Option<semio_s_artifact_stdio_semio_drawing::schema::snapshot::SemioDrawingSnapshot>,pdf:Option<PdfWriteJob>,pdf_close:Option<PdfWriteRetirement>,svg:Option<SvgWriteJob>,svg_close:Option<SvgWriteRetirement>,paint:Option<ScenePaintJob>,paint_close:Option<ScenePaintRetirement>,painted:Option<PreparedScene>,plan:Option<DocumentScenePlan>,image:Option<RasterImage>,encoder:Option<PngEncodeJob>,raw:Option<OwnedSerializerOutput>,failure:Option<String>}
pub struct ExportProducer<'a>{borrowed:Option<&'a DrawingSnapshot>,canvas:(u32,u32),project_at:usize,vector:Option<DocumentVectorJob<'a>>,vector_close:Option<DocumentVectorRetirement<'a>>,view_box:Option<[f64;4]>,bounds:Option<[f64;4]>,bound_at:usize,raster:Option<DocumentRasterJob<'a>>,raster_close:Option<DocumentRasterRetirement<'a>>,read:Option<store::os_store::snapshot_read::SnapshotRead<DrawingSnapshot>>,read_close:Option<Box<dyn semio_framework_value::ErasedSnapshotRetirement>>,output:ControlledRetirement<OutputOwners>,pub phase:&'static str,pixel:usize,options:ExportOptions,transparent:bool,complete:bool,closing:bool}
fn held()->Fault{Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.internal.invariant"), "Drawing export lost its working state")}
fn admit_png_encoder(cx: &mut StepContext<'_>, image: &mut Option<RasterImage>, encoder: &mut Option<PngEncodeJob>) -> Result<bool, Fault> {
    let demand = PngEncodeJob::<RasterImage>::birth_demand(image.as_ref().ok_or_else(held)?, RAW_OUTPUT_LIMIT)
        .map_err(|error| semio_s_artifact_draw_drawing_model::drawing_fault(error))?;
    if !cx.admit_work_step(demand).map_err(|error| semio_s_artifact_draw_drawing_model::drawing_fault(error))? {
        cx.note_silent_gate("draw:png-encoder-birth", None);
        return Ok(false);
    }
    let candidate = match PngEncodeJob::with_maximum_bytes(image.take().unwrap(), RAW_OUTPUT_LIMIT) {
        Ok(candidate) => candidate,
        Err((error, source)) => {
            *image = Some(source);
            return Err(semio_s_artifact_draw_drawing_model::drawing_fault(error));
        }
    };
    let progress = RetainedCloneProgress {
        copied_items: 1,
        copied_bytes: candidate.bytes.len(),
        retained_capacity_bytes: candidate.bytes.capacity(),
        ..Default::default()
    };
    *encoder = Some(candidate);
    cx.consume_fuel(1);
    cx.consume_retained(progress).map_err(|error| semio_s_artifact_draw_drawing_model::drawing_fault(error))?;
    Ok(true)
}
fn advance_png_encoder(cx: &mut StepContext<'_>, encoder: &mut PngEncodeJob) -> Result<Option<bool>, Fault> {
    let demand = RetirementDemand { copy_bytes: encoder.next_copy_byte_demand(), depth: 1, ..Default::default() };
    if !cx.admit_work_step(demand).map_err(|error| semio_s_artifact_draw_drawing_model::drawing_fault(error))? {
        cx.note_silent_gate("draw:png-encode-copy", None);
        return Ok(None);
    }
    let input_at = encoder.progress().completed;
    let output_at = encoder.bytes.len();
    let progress = encoder.advance().map_err(|error| semio_s_artifact_draw_drawing_model::drawing_fault(error))?;
    cx.consume_fuel(1);
    cx.consume_retained(RetainedCloneProgress {
        copied_items: 1,
        copied_bytes: progress.completed - input_at + encoder.bytes.len() - output_at,
        ..Default::default()
    }).map_err(|error| semio_s_artifact_draw_drawing_model::drawing_fault(error))?;
    Ok(Some(progress.done))
}
/// 🌍️ Grows the canvas of a drawing without an artboard to a resolved node's exact far corner.
fn grow_canvas(canvas:&mut(u32,u32),plan:&semio_s_artifact_draw_drawing_scene::preparation::DocumentScenePlan,node:&semio_s_artifact_draw_drawing_scene::preparation::DocumentSceneNode){if let Ok(Some(view))=semio_s_artifact_draw_drawing_scene::view::view(plan,node){if let Some([_,_,right,bottom])=view.bounds(){*canvas=(canvas.0.max(right.round().max(1.0) as u32),canvas.1.max(bottom.round().max(1.0) as u32));}}}
/// ✨️ Applies the same inner-to-outer scope extents used by selected export.
fn effect_bounds(bounds:[f64;4],groups:&[semio_s_artifact_draw_drawing_model::DrawingSceneGroup])->[f64;4]{
 groups.iter().rev().filter_map(|group|group.effect.as_ref()).fold(bounds,semio_s_artifact_draw_drawing_scene::view::effect_extent)
}
fn extent(document:&DrawingSnapshot,options:&ExportOptions)->Result<(u32,u32,f64,f64),Fault>{let world=document.artboard.as_ref().map_or([1024.0,1024.0],|board|[board.width,board.height]);RasterSelection::extent(world,options.width,options.height,options.scale.unwrap_or(1.0)).ok_or_else(||Fault::from("drawing.export.png-size"))}
impl<'a> ExportProducer<'a>{
 /// 🔗️ Produces from a borrowed document, for the synchronous io route that already holds it.
 pub fn borrowed(document:&'a DrawingSnapshot,options:ExportOptions)->Self{let mut producer=Self::from_source(None,options);producer.borrowed=Some(document);producer}
 pub fn new(read:store::os_store::snapshot_read::SnapshotRead<DrawingSnapshot>,options:ExportOptions)->Self{Self::from_source(Some(read),options)}
 fn document(&self)->Option<&DrawingSnapshot>{self.borrowed.or_else(||self.read.as_ref().map(|read|read.get()))}
 fn from_source(read:Option<store::os_store::snapshot_read::SnapshotRead<DrawingSnapshot>>,mut options:ExportOptions)->Self{let output=ControlledRetirement::new(OutputOwners{selection:std::mem::take(&mut options.selection),semio_layers:Vec::new(),semio_styles:Vec::new(),semio_drawing:None,pdf:None,pdf_close:None,svg:None,svg_close:None,paint:None,paint_close:None,painted:None,plan:None,image:None,encoder:None,raw:Some(OwnedSerializerOutput::empty()),failure:None}).unwrap_or_else(|_|unreachable!());Self{borrowed:None,canvas:(1,1),project_at:0,vector:None,vector_close:None,view_box:None,bounds:None,bound_at:0,raster:None,raster_close:None,read,read_close:None,output,phase:"prepare",pixel:0,transparent:options.transparent,options,complete:false,closing:false}}
 pub fn pending_source(&self)->Option<&store::os_store::snapshot_read::SnapshotRead<DrawingSnapshot>>{self.read.as_ref()}
 pub fn source_authority_matches(&self,generation:u64,revision:[u8;32])->bool{if self.borrowed.is_some(){true}else if let Some(job)=&self.vector{job.snapshot_authority_matches(generation,revision)}else if let Some(close)=&self.vector_close{close.snapshot_authority_matches(generation,revision)}else if let Some(job)=&self.raster{job.snapshot_authority_matches(generation,revision)}else if let Some(close)=&self.raster_close{close.snapshot_authority_matches(generation,revision)}else{self.read.as_ref().is_some_and(|read|read.commit_authority_matches(generation,revision))}}
 pub fn output(&self)->Option<&OwnedSerializerOutput>{self.complete.then(||self.output.original()?.raw.as_ref()).flatten()}
 pub fn take_output(&mut self)->Option<OwnedSerializerOutput>{if self.complete{self.output.original_mut()?.raw.take()}else{None}}
 /// 📨️ SVG, PDF and EPS pass imported files on; every other format paints whole pictures.
 fn scene_limits(&self)->DocumentSceneLimits{let pictures=match self.options.format{"svg"=>PicturePixels::SvgFiles,"pdf"|"eps"=>PicturePixels::PageFiles,_=>PicturePixels::Whole};DocumentSceneLimits{pictures,..DocumentSceneLimits::default()}}
 fn initialize(&mut self)->Result<(),Fault>{if self.options.format!="json"{if let Some(excess)=semio_s_artifact_draw_drawing_model::limits::DrawingSize::of(self.document().ok_or_else(held)?).beyond(){return Err(excess.export_fault());}}if matches!(self.options.format,"json"|"svg"){if let Some(name)=oversized_picture(self.document().ok_or_else(held)?){return Err(Fault::from("drawing.export.picture-size").with_param("name",name));}}let selected=!self.output.original().ok_or_else(held)?.selection.is_empty();if selected&&!["png","svg","pdf"].contains(&self.options.format){return Err(Fault::from("drawing.export.selection-formats"));}if !["png","svg","pdf","dxf","dwg","txt","json"].contains(&self.options.format){return Err(Fault::from("drawing.export.format"));}let canvas=self.document().ok_or_else(held)?.artboard.as_ref().map_or((1024,1024),|board|(board.width.max(1.0).round() as u32,board.height.max(1.0).round() as u32));self.canvas=canvas;let view_box=self.document().ok_or_else(held)?.artboard.as_ref().map(|board|[0.0,0.0,board.width,board.height]);self.view_box=view_box;if matches!(self.options.format,"dxf"|"dwg"){let layers=crate::semio_drawing_layers(self.document().ok_or_else(held)?.layers.iter().map(|layer|semio_s_artifact_draw_drawing_model::layer_base(layer).name.to_string_owner()));self.output.original_mut().ok_or_else(held)?.semio_layers=layers;}if self.options.format=="json"{let text=crate::serializers::artifacts::json::v_rfc8259::any::drawing_snapshot_json_text(self.document().ok_or_else(held)?);if text.len()>JSON_OUTPUT_LIMIT{return Err(Fault::from("drawing.export.json-export-exceeds-the-output-limit"));}self.output.original_mut().ok_or_else(held)?.raw.as_mut().ok_or_else(held)?.contiguous=text.into_bytes();self.phase="output";}else if self.options.format=="png"{let(width,height,x,y)=if selected{(1,1,1.0,1.0)}else{extent(self.document().ok_or_else(held)?,&self.options)?};let viewport=DocumentSceneViewport{width,height,origin:[0.0;2],tolerance:0.01,max_pixels:67108864,max_source_bytes:268439552};let mut producer=match self.borrowed{Some(document)=>DocumentRasterJob::new(document,self.scene_limits(),viewport,DocumentAlgorithmLimits::default()).map_err(semio_s_artifact_draw_drawing_model::drawing_fault)?,None=>DocumentRasterJob::from_snapshot_read(self.read.take().ok_or_else(held)?,self.scene_limits(),viewport,DocumentAlgorithmLimits::default())};if let Err(error)=producer.set_pixel_scale(x,y){self.raster=Some(producer);return Err(semio_s_artifact_draw_drawing_model::drawing_fault(error));}if selected{let ids=std::mem::take(&mut self.output.original_mut().ok_or_else(held)?.selection);producer.set_selection(RasterSelection{ids,width:self.options.width,height:self.options.height,scale:self.options.scale.unwrap_or(1.0)});}self.raster=Some(producer);self.phase="raster";}else{let producer=match self.borrowed{Some(document)=>DocumentVectorJob::new(document,self.scene_limits(),DocumentAlgorithmLimits::default()).map_err(semio_s_artifact_draw_drawing_model::drawing_fault)?,None=>DocumentVectorJob::from_snapshot_read(self.read.take().ok_or_else(held)?,self.scene_limits(),DocumentAlgorithmLimits::default())};self.vector=Some(producer);self.phase="vector-prepare";}Ok(())}
 pub fn close_demands(&self,body:usize)->Result<semio_framework_value::RetirementDemand,ValueError>{
  if !self.output.terminal_is_empty(){return Ok(semio_framework_value::RetirementDemand{copy_bytes:self.output.next_copy_byte_demand()?,capacity_bytes:self.output.next_capacity_byte_demand(body)?,release_bytes:self.output.next_release_byte_demand()?,depth:self.output.next_depth_demand()?});}
  if let Some(read)=&self.read_close{return store::os_store::snapshot_read::artifact_retirement_box_demands(read,body);}
  if self.read.is_some(){return store::os_store::snapshot_read::artifact_retirement_owned_birth_demands(&self.read);}
  if let Some(close)=&self.vector_close{return Ok(semio_framework_value::RetirementDemand{copy_bytes:close.next_copy_byte_demand()?,capacity_bytes:close.next_capacity_byte_demand(body)?,release_bytes:close.next_release_byte_demand()?,depth:close.next_depth_demand()?.max(1)});}
  if let Some(close)=&self.raster_close{return Ok(semio_framework_value::RetirementDemand{copy_bytes:close.next_copy_byte_demand()?,capacity_bytes:close.next_capacity_byte_demand(body)?,release_bytes:close.next_release_byte_demand()?,depth:close.next_depth_demand()?.max(1)});}
  Ok(Default::default())
 }
 pub fn advance(&mut self,generation:u64,revision:[u8;32],cx:&mut StepContext<'_>)->Result<bool,Fault>{
  if self.closing||cx.is_cancelled(){return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.internal.invariant"), "Drawing export cancelled or terminal"));}
  if !self.source_authority_matches(generation,revision){return Err(Fault::from("drawing.export.export-source-authority-changed"));}
  if self.complete{return Ok(true);}if cx.should_yield(){return Ok(false);}
  if self.phase=="prepare" {
   self.initialize()?;
   cx.consume_fuel(1);
   return Ok(false);
  }
  let owners=self.output.original_mut().ok_or_else(||Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.internal.invariant"), "Drawing export retirement started"))?;
  if let Some(error)=&owners.failure{return Err(Fault::from(error.as_str()));}
  while !cx.should_yield(){
   if cx.is_cancelled(){return Err(Fault::from("drawing.export.cancelled"));}cx.set_stage(self.phase);
   match self.phase {
    "vector-prepare"=>{let progress=self.vector.as_mut().ok_or_else(held)?.advance_original(cx).map_err(|error|semio_s_artifact_draw_drawing_model::drawing_fault(error.domain_message()))?;if !progress.done{return Ok(false);}let(close,plan)=self.vector.take().ok_or_else(held)?.into_retirement();self.vector_close=Some(close);let mut plan=plan.ok_or_else(held)?;if !owners.selection.is_empty(){let[x1,y1,x2,y2]=semio_s_artifact_draw_drawing_scene::view::isolate(&mut plan,&owners.selection).map_err(|error|semio_s_artifact_draw_drawing_model::drawing_fault(error.domain_message()))?.ok_or_else(||Fault::from("drawing.export.nothing-visible"))?;self.view_box=Some([x1,y1,(x2-x1).max(1.0),(y2-y1).max(1.0)]);}if self.options.format=="txt"{owners.plan=Some(plan);self.phase="txt-write";}else if matches!(self.options.format,"dxf"|"dwg"){owners.plan=Some(plan);self.phase="semio-project";}else if let Some(view_box)=self.view_box{if !self.transparent{backdrop(&mut plan,view_box);}if self.options.format=="pdf"{owners.pdf=Some(PdfWriteJob::new(plan,PdfWriteLimits{view_box,max_output_bytes:RAW_OUTPUT_LIMIT,max_work:1000000000}));self.phase="pdf-write";}else{owners.svg=Some(SvgWriteJob::new(plan,SvgWriteLimits{view_box,max_output_bytes:RAW_OUTPUT_LIMIT,max_work:1000000000}));self.phase="svg-write";}}else{owners.paint=Some(ScenePaintJob::new(plan,0.005,PaintedSceneLimits{max_nodes:1024,max_segments:65536,max_points:262144,max_contours:65536,max_work:1000000000}));self.phase="vector-paint";}},
    "vector-paint"=>{let progress=owners.paint.as_mut().ok_or_else(held)?.advance_original(cx).map_err(|error|semio_s_artifact_draw_drawing_model::drawing_fault(error.domain_message()))?;if !progress.done{return Ok(false);}if progress.done{let(close,painted)=owners.paint.take().ok_or_else(held)?.into_retirement();owners.paint_close=Some(close);owners.painted=painted;self.phase="vector-bounds";}},
    "vector-bounds"=>{let painted=owners.painted.as_mut().unwrap();if self.bound_at<painted.geometry.len(){if painted.plan.nodes[self.bound_at].visible{if let Some(b)=painted.geometry[self.bound_at].bounds.or(painted.geometry[self.bound_at].geometry_bounds){let b=effect_bounds(b,&painted.plan.nodes[self.bound_at].groups);self.bounds=Some(self.bounds.map_or(b,|a|[a[0].min(b[0]),a[1].min(b[1]),a[2].max(b[2]),a[3].max(b[3])]));}}self.bound_at+=1;cx.consume_fuel(1);continue;}let[x1,y1,x2,y2]=self.bounds.unwrap_or([0.0,0.0,1024.0,768.0]);let mut plan=std::mem::take(&mut painted.plan);let view_box=[x1,y1,(x2-x1).max(1.0),(y2-y1).max(1.0)];if !self.transparent{backdrop(&mut plan,view_box);}if self.options.format=="pdf"{owners.pdf=Some(PdfWriteJob::new(plan,PdfWriteLimits{view_box,max_output_bytes:RAW_OUTPUT_LIMIT,max_work:1000000000}));self.phase="pdf-write";}else{owners.svg=Some(SvgWriteJob::new(plan,SvgWriteLimits{view_box,max_output_bytes:RAW_OUTPUT_LIMIT,max_work:1000000000}));self.phase="svg-write";}cx.consume_fuel(1);},
    "txt-write"=>{let plan=owners.plan.as_ref().ok_or_else(held)?;if let Some(node)=plan.nodes.get(self.project_at){if node.visible{if let semio_s_artifact_draw_drawing_scene::preparation::DocumentSceneContent::Glyphs{content,..}=&node.content{let raw=&mut owners.raw.as_mut().ok_or_else(held)?.contiguous;for line in semio_framework_2d::text::drawing_text_lines(content).filter(|line|!line.is_empty()){raw.extend_from_slice(line.as_bytes());raw.push(b'\n');}if raw.len()>RAW_OUTPUT_LIMIT{return Err(Fault::from("drawing.export.txt-export-exceeds-the-output-limit"));}}}self.project_at+=1;cx.consume_fuel(1);continue;}let raw=&mut owners.raw.as_mut().ok_or_else(held)?.contiguous;if raw.is_empty(){raw.push(b'\n');}self.phase="output";cx.consume_fuel(1);},
    "semio-project"=>{let plan=owners.plan.as_ref().ok_or_else(held)?;if let Some(node)=plan.nodes.get(self.project_at){if let Some(child)=crate::semio_drawing_node_from_plan_node(node,&mut owners.semio_styles){crate::semio_drawing_place(&mut owners.semio_layers,node,child);}if self.view_box.is_none(){grow_canvas(&mut self.canvas,plan,node);}self.project_at+=1;cx.consume_fuel(1);continue;}owners.semio_drawing=Some(crate::semio_drawing_snapshot(self.canvas,std::mem::take(&mut owners.semio_styles),std::mem::take(&mut owners.semio_layers)));self.phase="semio-encode";cx.consume_fuel(1);},
    "semio-encode"=>{let drawing=owners.semio_drawing.as_ref().ok_or_else(held)?;let format=if self.options.format=="dxf"{semio_s_artifact_stdio_semio_drawing::io::SemioDrawingFormat::Dxf}else{semio_s_artifact_stdio_semio_drawing::io::SemioDrawingFormat::Dwg};owners.raw.as_mut().ok_or_else(held)?.contiguous=semio_s_artifact_stdio_semio_drawing_export::encode_drawing(drawing,format).map_err(Fault::from)?;cx.consume_fuel(1);self.phase="output";},
    "pdf-write"=>{let progress=owners.pdf.as_mut().unwrap().advance_original(cx).map_err(|error|semio_s_artifact_draw_drawing_model::drawing_fault(error.domain_message()))?;if !progress.done{return Ok(false);}let(close,pages)=owners.pdf.take().unwrap().into_retirement();owners.pdf_close=Some(close);owners.raw.as_mut().unwrap().pages=pages.unwrap();self.phase="output";},
    "svg-write"=>{let progress=owners.svg.as_mut().unwrap().advance_original(cx).map_err(|error|semio_s_artifact_draw_drawing_model::drawing_fault(error.domain_message()))?;if !progress.done{return Ok(false);}let(close,pages)=owners.svg.take().unwrap().into_retirement();owners.svg_close=Some(close);owners.raw.as_mut().unwrap().pages=pages.unwrap();self.phase="output";},
    "raster" => {
        let before = (cx.fuel_remaining(), cx.retained_progress());
        let progress = self.raster.as_mut().ok_or_else(held)?.advance_original(cx).map_err(|error| semio_s_artifact_draw_drawing_model::drawing_fault(error.domain_message()))?;
        if progress.done {
            let (close, image) = self.raster.take().ok_or_else(held)?.into_retirement();
            self.raster_close = Some(close);
            owners.image = image;
            self.phase = "background";
        } else if before == (cx.fuel_remaining(), cx.retained_progress()) {
            cx.note_silent_gate(progress.raster.as_ref().map_or(progress.phase, |render| render.phase), None);
            return Ok(false);
        }
    },
    "background"=>{if !self.transparent&&self.pixel<owners.image.as_ref().unwrap().pixels.len(){let image=owners.image.as_mut().unwrap();let end=image.pixels.len().min(self.pixel+4*semio_s_artifact_draw_drawing_scene::raster::RASTER_SPAN);for pixel in image.pixels[self.pixel..end].chunks_exact_mut(4){let alpha=f64::from(pixel[3]);for channel in &mut pixel[..3]{*channel=(f64::from(*channel)*alpha/255.0+255.0-alpha).round()as u8;}pixel[3]=255;}self.pixel=end;cx.consume_fuel(1);continue;}if !admit_png_encoder(cx,&mut owners.image,&mut owners.encoder)?{return Ok(false);}self.phase="encode";},
    "encode"=>{let encoder=owners.encoder.as_mut().unwrap();let Some(done)=advance_png_encoder(cx,encoder)? else{return Ok(false);};if done{owners.raw.as_mut().unwrap().contiguous=encoder.take_result().map_err(|error|semio_s_artifact_draw_drawing_model::drawing_fault(error))?.data;self.phase="output";}},
    "output"=>{self.complete=true;cx.consume_fuel(1);return Ok(true);},
    _=>return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.internal.invariant"), "Drawing export stage is invalid")),
   }
  }
  Ok(false)
 }
 pub fn begin_close(&mut self){self.closing=true;if let Some(job)=self.vector.take(){let(close,plan)=job.into_retirement();self.vector_close=Some(close);if let Some(plan)=plan{if let Some(output)=self.output.original_mut(){output.plan=Some(plan);}}}if let Some(job)=self.raster.take(){let(close,image)=job.into_retirement();self.raster_close=Some(close);if let Some(image)=image{if let Some(output)=self.output.original_mut(){output.image=Some(image);}}}}
 pub fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
  if !self.closing { return RetainedWorkPoll::Pending { work: 0 }; }
  let body = effect.grant().maximum_copy_bytes;
  if !self.output.terminal_is_empty() {
   return self.output.step(body, effect);
  }
  if self.read_close.is_some() {
   return store::os_store::snapshot_read::artifact_retirement_box_close_step(&mut self.read_close, body, effect);
  }
  if self.read.is_some() {
   let turn = store::os_store::snapshot_read::artifact_retirement_admit_owned(&mut self.read, &mut self.read_close, effect);
   return RetainedWorkPoll::Complete(RetainedWorkOutcome { result: turn.result.map_err(OriginalRetirementFailure::from_primary), work: turn.work });
  }
  if effect.grant().maximum_items == 0 || effect.grant().maximum_depth == 0 {
   return RetainedWorkPoll::Pending { work: 0 };
  }
  match effect.remaining_work_units() {
   Ok(0) => return RetainedWorkPoll::Pending { work: 0 },
   Ok(_) => {},
   Err(error) => return RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(OriginalRetirementFailure::from_primary(error)), work: 0 }),
  }
  let read = self.vector_close.as_mut().and_then(DocumentVectorRetirement::take_snapshot_read)
   .or_else(|| self.raster_close.as_mut().and_then(DocumentRasterRetirement::take_snapshot_read));
  if let Some(read) = read {
   self.read = Some(read);
   let result = effect.performed(1).and_then(|paid| {
    if !paid {
     return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "Drawing export source handback exceeds original work"));
    }
    Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, ..Default::default() }))
   });
   return RetainedWorkPoll::Complete(RetainedWorkOutcome { result: result.map_err(OriginalRetirementFailure::from_primary), work: effect.performed_work() });
  }
  if let Some(close) = &mut self.vector_close {
   let poll = close.close_step(body, effect);
   if close.terminal_is_empty() { self.vector_close = None; }
   return poll;
  }
  if let Some(close) = &mut self.raster_close {
   let poll = close.close_step(body, effect);
   if close.terminal_is_empty() { self.raster_close = None; }
   return poll;
  }
  RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Ok(RetainedCloneStep::Complete(Default::default())), work: 0 })
 }
 pub fn next_close_copy_byte_demand(&self)->Result<usize,ValueError>{Ok(self.close_demands(0)?.copy_bytes)}
 pub fn next_close_capacity_byte_demand(&self,body:usize)->Result<usize,ValueError>{Ok(self.close_demands(body)?.capacity_bytes)}
 pub fn next_close_release_byte_demand(&self)->Result<usize,ValueError>{Ok(self.close_demands(0)?.release_bytes)}
 pub fn next_close_depth_demand(&self)->Result<usize,ValueError>{Ok(self.close_demands(0)?.depth)}
 pub fn terminal_is_empty(&self)->bool{self.closing&&self.vector.is_none()&&self.vector_close.is_none()&&self.raster.is_none()&&self.raster_close.is_none()&&self.read.is_none()&&self.read_close.is_none()&&self.output.terminal_is_empty()}
}

const INLINE_GRANT:RetainedCloneGrant=RetainedCloneGrant{maximum_items:1<<20,maximum_copy_bytes:1<<28,maximum_capacity_bytes:1<<30,maximum_release_bytes:1<<30,maximum_depth:256};
const INLINE_FUEL:u64=4096;
const INLINE_STALL_LIMIT:u32=4096;
const INLINE_RETIREMENT_LIMIT:u64=1<<32;
const INLINE_RETIREMENT_BODY:usize=4096;

fn inline_refusal(kind:ValueRefusalKind,message:impl Into<String>)->IoError{IoError::from_value_error(ValueError::new(kind,message.into()))}

/// 🎟️ Lends one bounded step context to a drawing job driven on the calling thread.
pub(crate) fn inline_turn<R>(cancel:&semio_framework_job::CancelToken,run:impl FnOnce(&mut StepContext<'_>)->R)->R{
 let(mut sequence,mut spent)=(0,RetainedCloneProgress::default());
 let mut cx=StepContext::new(semio_framework_job::OperationId(1),semio_framework_job::Generation(1),semio_framework_job::StepBudget::new(INLINE_FUEL,u64::MAX,INLINE_GRANT),cancel.clone(),semio_framework_job::default_now_us,&mut sequence,&mut spent);
 run(&mut cx)
}

/// ♻️ Closes one retained owner under exactly the grant it quotes, until it reports terminal emptiness.
pub(crate) fn inline_close<T>(owner:&mut T,terminal:impl Fn(&T)->bool,demands:impl Fn(&T,usize)->Result<RetirementDemand,ValueError>,mut step:impl FnMut(&mut T,&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll)->Result<(),ValueError>{
 for _ in 0..INLINE_RETIREMENT_LIMIT{
  if terminal(owner){return Ok(());}
  let demand=demands(owner,0)?;
  let capacity=demands(owner,demand.copy_bytes.max(demand.release_bytes).max(INLINE_RETIREMENT_BODY))?.capacity_bytes;
  let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:capacity,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth.max(1)};
  let mut turn=semio_framework_job::OriginalRetirementPump::new().turn(1<<24,u64::MAX,semio_framework_job::default_now_us,grant)?;
  if let Some((RetainedWorkPoll::Complete(outcome),_))=turn.with_effect(|effect|step(owner,effect))?{
   outcome.result.map_err(|failure|ValueError::new(ValueRefusalKind::InvariantViolated,format!("drawing retirement failed: {failure:?}")))?;
  }
 }
 Err(ValueError::literal(ValueRefusalKind::WorkLimit,"drawing retirement did not reach terminal emptiness"))
}

/// 🧹️ Retires one returned owner; an owner that cannot be closed is leaked instead of aborting the caller.
pub(crate) fn inline_retire<T:semio_framework_value::retirement::RetireOwned>(value:T)->Result<(),ValueError>{
 let mut owner=ControlledRetirement::retain(value);
 let closed=inline_close(&mut owner,|owner|owner.terminal_is_empty(),|owner,body|owner.next_demand(body.max(INLINE_RETIREMENT_BODY)),|owner,effect|owner.step(effect.grant().maximum_copy_bytes,effect));
 if closed.is_err(){std::mem::forget(owner);}
 closed
}

fn drive_export(producer:&mut ExportProducer<'_>,control:&mut IoRunControl<'_,'_>)->Result<(),IoError>{
 let cancel=semio_framework_job::root_cancel_token();
 let mut stalled=0;
 loop{
  control.checkpoint().map_err(IoError::from_value_error)?;
  let(done,idle)=inline_turn(&cancel,|cx|{
   let done=producer.advance(0,[0;32],cx);
   (done,cx.fuel_remaining()==INLINE_FUEL&&cx.retained_progress()==RetainedCloneProgress::default())
  });
  if done.map_err(|fault|inline_refusal(ValueRefusalKind::InvalidValue,fault.message))?{return Ok(());}
  stalled=if idle{stalled+1}else{0};
  if stalled>=INLINE_STALL_LIMIT{return Err(inline_refusal(ValueRefusalKind::WorkLimit,format!("drawing export made no progress in stage {}",producer.phase)));}
 }
}

/// 📉️ What one file format cannot carry of this document, one kind per diagnostic.
fn file_export_losses(document:&DrawingSnapshot,format:&str)->Losses{
 use semio_s_artifact_draw_drawing_model::{layer_base,DrawingLayerNode,FillStyle};
 let mut losses=Losses::new("draw.export");
 let flat_cad=matches!(format,"dxf"|"dwg");
 if format=="png"{losses.add("vector-geometry-rasterized");}
 if matches!(format,"png"|"txt"|"dxf"|"dwg"){losses.add("document-identity");}
 let mut pending:Vec<&DrawingLayerNode>=document.layers.iter().collect();
 while let Some(node)=pending.pop(){
  let base=layer_base(node);
  if !base.visible{losses.add("hidden-layer");continue;}
  if base.locked{losses.add("lock-state");}
  if format!="svg"{losses.add("layer-structure");}
  let text=matches!(node,DrawingLayerNode::Text(_));
  if format=="txt"&&!text&&!matches!(node,DrawingLayerNode::Group(_)){losses.add("non-text-content");}
  if format=="txt"&&text{losses.add("text-styling");}
  if matches!(node,DrawingLayerNode::Shape(_)|DrawingLayerNode::Boolean(_)|DrawingLayerNode::Trace(_)){losses.add("parametric-geometry");}
  if flat_cad{
   if matches!(node,DrawingLayerNode::Image(_)){losses.add("image");}
   if matches!(base.attributes.fill,Some(FillStyle::LinearGradient{..}|FillStyle::RadialGradient{..}|FillStyle::ConicGradient{..}|FillStyle::Pattern{..})){losses.add("gradient-or-pattern-fill");}
   if base.attributes.stroke.is_some(){losses.add("stroke-detail");}
  }
  if let DrawingLayerNode::Group(group)=node{pending.extend(group.children.iter());}
 }
 losses
}

/// 🚚️ Runs the one export producer to completion for the synchronous io route, checkpointing the caller between bounded steps.
///
/// Canvas units, x right, y down; the artboard is the page.
pub fn export_inline(document:&DrawingSnapshot,format:&'static str,control:&mut IoRunControl<'_,'_>)->IoResult<IoPayload>{
 let mut producer=ExportProducer::borrowed(document,ExportOptions{format,width:None,height:None,transparent:true,scale:None,selection:Vec::new()});
 let driven=drive_export(&mut producer,control);
 let output=if driven.is_ok(){producer.take_output()}else{None};
 producer.begin_close();
 let closed=inline_close(&mut producer,|producer|producer.terminal_is_empty(),|producer,body|producer.close_demands(body),|producer,effect|producer.close_step(effect));
 if closed.is_err(){std::mem::forget(producer);}
 let bytes=output.as_ref().map(|output|(0..output.page_count()).filter_map(|index|output.page(index)).flat_map(|page|page.iter().copied()).collect::<Vec<u8>>());
 if let Some(output)=output{inline_retire(output).map_err(IoError::from_value_error)?;}
 driven?;
 closed.map_err(IoError::from_value_error)?;
 let bytes=bytes.ok_or_else(||inline_refusal(ValueRefusalKind::InvariantViolated,"drawing export completed without output"))?;
 let value=if matches!(format,"svg"|"dxf"|"txt"){match String::from_utf8(bytes){Ok(text)=>IoPayload::Text(text),Err(error)=>IoPayload::Binary(error.into_bytes())}}else{IoPayload::Binary(bytes)};
 Ok(IoOutcome{value,diagnostics:file_export_losses(document,format).diagnostics()})
}

use semio_os_kernel::io::io_mechanism::{OwnedSerializerRequest,OwnedSerializerRefusal,OwnedSerializerAdmission,OwnedSerializerFactory,OwnedSerializerJob,OwnedSerializerStep,OwnedSerializerOutputHandoff,OwnedSerializerFaultHandoff};
use semio_s_artifact_draw_drawing_host::outcome::DrawingJobTurn;
use semio_framework_artifact_reference::ArtifactDialect;
use semio_framework_value::{DslValue,ValueRefusalKind,retained_clone::RetainedCloneBirthDemand};
use semio_framework_job::{InteractiveJob,InteractiveJobCloseStep,JobOutcomeBorrow,JobOutcomeDescriptor,JobOutcomeView,StepContext};
use semio_s_artifact_draw_drawing_host::outcome::DrawingJobOutcomes;
#[derive(semio_framework_value::RetireOwned)]
struct SerializerMetadata{route:(ArtifactDialect,ArtifactDialect),options:DslValue,failure:Option<Fault>}
struct DrawingOwnedSerializerJob{producer:ExportProducer<'static>,metadata:ControlledRetirement<SerializerMetadata>,generation:u64,revision:[u8;32],finished:bool,closing:bool,cancelled:bool,failed:bool,outcomes:DrawingJobOutcomes}
impl DrawingOwnedSerializerJob{
 fn close_demands(&self,body:usize)->Result<semio_framework_value::RetirementDemand,ValueError>{if !self.outcomes.terminal_is_empty(){return self.outcomes.retirement_demands();}if !self.metadata.terminal_is_empty(){Ok(semio_framework_value::RetirementDemand{copy_bytes:self.metadata.next_copy_byte_demand()?,capacity_bytes:self.metadata.next_capacity_byte_demand(body)?,release_bytes:self.metadata.next_release_byte_demand()?,depth:self.metadata.next_depth_demand()?})}else{self.producer.close_demands(body)}}
}
impl DrawingOwnedSerializerJob{
 fn turn(&mut self,cx:&mut StepContext<'_>)->DrawingJobTurn{
  if self.cancelled||cx.is_cancelled(){self.cancelled=true;return DrawingJobTurn::Cancelled;}
  if self.failed{return DrawingJobTurn::Fault;}
  if self.finished{return DrawingJobTurn::Complete;}
  if self.closing||cx.should_yield(){return DrawingJobTurn::Yield;}
  match self.producer.advance(self.generation,self.revision,cx){
   Ok(false)=>DrawingJobTurn::Yield,
   Ok(true)=>{
    self.finished=true;
    if !self.producer.source_authority_matches(self.generation,self.revision){self.metadata.original_mut().unwrap().failure=Some(Fault::from("drawing.export.serializer-source-authority-changed-before-publication"));self.failed=true;return self.outcomes.fault("drawing.serializer-source-authority-changed");}
    DrawingJobTurn::Complete
   }
   Err(fault)=>{self.metadata.original_mut().unwrap().failure=Some(fault);self.finished=true;self.failed=true;self.outcomes.fault("drawing.serializer-fault")}
  }
 }
}
impl DrawingOwnedSerializerJob{
 /// 🪜️ The step body; its value refusals are lifted into the original failure at the trait boundary.
 fn step_value<'a>(&'a mut self,cx:&mut StepContext<'_>)->semio_framework_job::InteractiveJobStep<'a>{let turn=self.turn(cx);self.outcomes.lend(turn,cx)}
}

impl InteractiveJob for DrawingOwnedSerializerJob{
 fn step<'a>(&'a mut self,cx:&mut semio_framework_job::StepContext<'_>,_claim:&mut semio_framework_job::OriginalJobReturnClaim<'_>)->semio_framework_job::InteractiveJobStep<'a>{self.step_value(cx)}
 fn borrow_outcome<'a>(&'a self,descriptor:&'a JobOutcomeDescriptor)->Result<JobOutcomeView<'a>,ValueError>{self.outcomes.borrow_outcome(descriptor)}
 fn begin_close(&mut self){self.closing=true;self.producer.begin_close();}
 fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, semio_framework_job::OriginalTurnFailure> {
  if !self.closing { return Ok(InteractiveJobCloseStep::Blocked); }
  if self.terminal_is_empty() { return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }); }
  if !self.outcomes.terminal_is_empty() {
   return self.outcomes.close_step(cx);
  }
  let demand = self.close_demands(cx.retained_grant().maximum_copy_bytes)?;
  semio_framework_job::close_original_effect_step(cx, demand, |effect| {
   if !self.metadata.terminal_is_empty() {
    return self.metadata.step(effect.grant().maximum_copy_bytes, effect);
   }
   self.producer.close_step(effect)
  })
 }
 fn next_close_copy_byte_demand(&self)->Result<usize,ValueError>{Ok(self.close_demands(0)?.copy_bytes)}
 fn next_close_capacity_byte_demand(&self,body:usize)->Result<usize,ValueError>{Ok(self.close_demands(body)?.capacity_bytes)}
 fn next_close_release_byte_demand(&self)->Result<usize,ValueError>{Ok(self.close_demands(0)?.release_bytes)}
 fn next_close_depth_demand(&self)->Result<usize,ValueError>{Ok(self.close_demands(0)?.depth)}
 fn terminal_is_empty(&self)->bool{self.closing&&self.metadata.terminal_is_empty()&&self.producer.terminal_is_empty()&&self.outcomes.terminal_is_empty()}
}
impl OwnedSerializerJob for DrawingOwnedSerializerJob {
    fn advance_serialization(&mut self, cx: &mut StepContext<'_>) -> OwnedSerializerStep {
        match self.turn(cx) {
            DrawingJobTurn::Yield => OwnedSerializerStep::Pending,
            DrawingJobTurn::Complete => OwnedSerializerStep::Complete,
            DrawingJobTurn::Fault => OwnedSerializerStep::Fault,
            DrawingJobTurn::Cancelled => OwnedSerializerStep::Cancelled,
        }
    }
 fn source_authority_matches(&self,generation:u64,revision:[u8;32])->bool{generation==self.generation&&revision==self.revision&&self.producer.source_authority_matches(generation,revision)}
 fn output(&self)->Option<&OwnedSerializerOutput>{if self.finished&&!self.closing&&!self.cancelled&&!self.failed&&self.source_authority_matches(self.generation,self.revision){self.producer.output()}else{None}}
 fn take_output(&mut self,grant:RetainedCloneGrant)->Result<Option<OwnedSerializerOutputHandoff>,ValueError>{if !self.finished||self.closing||self.cancelled||self.failed||!self.source_authority_matches(self.generation,self.revision){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"captured serializer output has no current completion authority"));}if self.producer.output().is_none(){return Ok(None);}let progress=RetainedCloneBirthDemand{capacity_bytes:0,depth:1}.admit(grant)?;Ok(self.producer.take_output().map(|output|OwnedSerializerOutputHandoff{output,progress}))}
 fn fault(&self)->Option<&Fault>{self.metadata.original()?.failure.as_ref()}
 fn take_fault(&mut self,grant:RetainedCloneGrant)->Result<Option<OwnedSerializerFaultHandoff>,ValueError>{if !self.finished||self.closing||self.cancelled||!self.failed{return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"captured serializer has no completed diagnostic authority"));}if self.fault().is_none(){return Ok(None);}let progress=RetainedCloneBirthDemand{capacity_bytes:0,depth:1}.admit(grant)?;Ok(self.metadata.original_mut().unwrap().failure.take().map(|fault|OwnedSerializerFaultHandoff{fault,progress}))}
 fn terminal_frame_release_bytes(&self)->Option<usize>{self.terminal_is_empty().then_some(size_of::<Self>())}
}
fn serializer_options(request:&OwnedSerializerRequest,format:&'static str)->Result<ExportOptions,ValueError>{let invalid=||ValueError::literal(ValueRefusalKind::InvalidValue,"Drawing serializer options must be bounded width, height, transparency, scale and selection");let mut result=ExportOptions{format,width:None,height:None,transparent:true,scale:None,selection:Vec::new()};if matches!(request.options,DslValue::Null){return Ok(result);}let entries=request.options.as_object().filter(|entries|entries.len()<=5).ok_or_else(invalid)?;let mut seen=0u8;for(key,value)in entries{let mask=match key.as_str(){"width"=>1,"height"=>2,"transparent"=>4,"scale"=>8,"selection"=>16,_=>return Err(invalid())};if seen&mask!=0{return Err(invalid());}seen|=mask;match key.as_str(){"width"|"height"=>{let n=value.as_u64().filter(|n|(1..=16384).contains(n)).ok_or_else(invalid)?as u32;if mask==1{result.width=Some(n);}else{result.height=Some(n);}},"scale"=>result.scale=Some(value.as_f64().filter(|n|(0.01..=64.0).contains(n)).ok_or_else(invalid)?),"selection"=>{let DslValue::Array(ids)=value else{return Err(invalid())};if ids.is_empty()||ids.len()>SELECTION_LIMIT{return Err(invalid());}for id in ids{let DslValue::String(id)=id else{return Err(invalid())};result.selection.push(id.clone());}},_=>result.transparent=value.as_bool().ok_or_else(invalid)?}}Ok(result)}
fn serializer_demand(request:&OwnedSerializerRequest,format:&'static str)->Result<RetainedCloneBirthDemand,ValueError>{let expected=match format{"png"=>("s.stdio.png","1.2"),"svg"=>("s.stdio.svg","1.1"),"dxf"=>("s.stdio.dxf","r12"),"dwg"=>("s.stdio.dwg","ac1018"),"txt"=>("s.stdio.txt","utf-8"),"json"=>("s.stdio.json","rfc8259"),_=>("s.stdio.pdf","1.4")};let(from,into)=&request.route;if (from.artifact_kind.as_str(),from.standard.as_str(),from.subset.as_str())!=(semio_s_artifact_draw_drawing_model::DRAWING_DIALECT.artifact_kind,semio_s_artifact_draw_drawing_model::DRAWING_DIALECT.standard.0,semio_s_artifact_draw_drawing_model::DRAWING_DIALECT.subset.0)||(into.artifact_kind.as_str(),into.standard.as_str(),into.subset.as_str())!=(expected.0,expected.1,"*"){return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"Drawing serializer has different exact dialect coordinates"));}if request.children.is_some(){return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"Drawing serializer requires its original embedded asset authority"));}if request.source.get::<DrawingSnapshot>().is_none()||!request.source.commit_authority_matches(request.generation,request.revision){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"Drawing serializer requires its exact captured drawing read"));}serializer_options(request,format)?;Ok(RetainedCloneBirthDemand{capacity_bytes:size_of::<DrawingOwnedSerializerJob>(),depth:1})}
fn serializer_admit(request:OwnedSerializerRequest,grant:RetainedCloneGrant,format:&'static str)->Result<OwnedSerializerAdmission,OwnedSerializerRefusal>{let refusal=|error,request|OwnedSerializerRefusal{error,request,progress:Default::default()};let demand=match serializer_demand(&request,format){Ok(demand)=>demand,Err(error)=>return Err(refusal(error,request))};let progress=match demand.admit(grant){Ok(progress)=>progress,Err(error)=>return Err(refusal(error,request))};let options=serializer_options(&request,format).unwrap_or_else(|_|unreachable!());let OwnedSerializerRequest{source,route,generation,revision,options:original_options,children}=request;let read=match source.try_into_typed::<DrawingSnapshot>(){Ok(read)=>read,Err(source)=>return Err(refusal(ValueError::literal(ValueRefusalKind::InvariantViolated,"Drawing serializer read type changed"),OwnedSerializerRequest{source,route,generation,revision,options:original_options,children}))};let layout=std::alloc::Layout::new::<DrawingOwnedSerializerJob>();let pointer=unsafe{std::alloc::alloc(layout)}.cast::<DrawingOwnedSerializerJob>();if pointer.is_null(){return Err(refusal(ValueError::literal(ValueRefusalKind::OwnershipLimit,"Drawing serializer frame allocation refused"),OwnedSerializerRequest{source:read.into_erased(),route,generation,revision,options:original_options,children}));}let metadata=ControlledRetirement::new(SerializerMetadata{route,options:original_options,failure:None}).unwrap_or_else(|_|unreachable!());let job=DrawingOwnedSerializerJob{producer:ExportProducer::new(read,options),metadata,generation,revision,finished:false,closing:false,cancelled:false,failed:false,outcomes:DrawingJobOutcomes::new()};unsafe{pointer.write(job);}Ok(OwnedSerializerAdmission{job:unsafe{Box::from_raw(pointer)},progress})}
fn png_demand(request:&OwnedSerializerRequest)->Result<RetainedCloneBirthDemand,ValueError>{serializer_demand(request,"png")}
fn svg_demand(request:&OwnedSerializerRequest)->Result<RetainedCloneBirthDemand,ValueError>{serializer_demand(request,"svg")}
fn dxf_demand(request:&OwnedSerializerRequest)->Result<RetainedCloneBirthDemand,ValueError>{serializer_demand(request,"dxf")}
fn dwg_demand(request:&OwnedSerializerRequest)->Result<RetainedCloneBirthDemand,ValueError>{serializer_demand(request,"dwg")}
fn txt_demand(request:&OwnedSerializerRequest)->Result<RetainedCloneBirthDemand,ValueError>{serializer_demand(request,"txt")}
fn json_demand(request:&OwnedSerializerRequest)->Result<RetainedCloneBirthDemand,ValueError>{serializer_demand(request,"json")}
fn pdf_demand(request:&OwnedSerializerRequest)->Result<RetainedCloneBirthDemand,ValueError>{serializer_demand(request,"pdf")}
fn png_admit(request:OwnedSerializerRequest,grant:RetainedCloneGrant)->Result<OwnedSerializerAdmission,OwnedSerializerRefusal>{serializer_admit(request,grant,"png")}
fn svg_admit(request:OwnedSerializerRequest,grant:RetainedCloneGrant)->Result<OwnedSerializerAdmission,OwnedSerializerRefusal>{serializer_admit(request,grant,"svg")}
fn dxf_admit(request:OwnedSerializerRequest,grant:RetainedCloneGrant)->Result<OwnedSerializerAdmission,OwnedSerializerRefusal>{serializer_admit(request,grant,"dxf")}
fn dwg_admit(request:OwnedSerializerRequest,grant:RetainedCloneGrant)->Result<OwnedSerializerAdmission,OwnedSerializerRefusal>{serializer_admit(request,grant,"dwg")}
fn txt_admit(request:OwnedSerializerRequest,grant:RetainedCloneGrant)->Result<OwnedSerializerAdmission,OwnedSerializerRefusal>{serializer_admit(request,grant,"txt")}
fn json_admit(request:OwnedSerializerRequest,grant:RetainedCloneGrant)->Result<OwnedSerializerAdmission,OwnedSerializerRefusal>{serializer_admit(request,grant,"json")}
fn pdf_admit(request:OwnedSerializerRequest,grant:RetainedCloneGrant)->Result<OwnedSerializerAdmission,OwnedSerializerRefusal>{serializer_admit(request,grant,"pdf")}
pub const PNG_FACTORY:OwnedSerializerFactory=OwnedSerializerFactory{demand:png_demand,admit:png_admit};
pub const SVG_FACTORY:OwnedSerializerFactory=OwnedSerializerFactory{demand:svg_demand,admit:svg_admit};
pub const DXF_FACTORY:OwnedSerializerFactory=OwnedSerializerFactory{demand:dxf_demand,admit:dxf_admit};
pub const DWG_FACTORY:OwnedSerializerFactory=OwnedSerializerFactory{demand:dwg_demand,admit:dwg_admit};
pub const TXT_FACTORY:OwnedSerializerFactory=OwnedSerializerFactory{demand:txt_demand,admit:txt_admit};
pub const JSON_FACTORY:OwnedSerializerFactory=OwnedSerializerFactory{demand:json_demand,admit:json_admit};
pub const PDF_FACTORY:OwnedSerializerFactory=OwnedSerializerFactory{demand:pdf_demand,admit:pdf_admit};
/// 🐘️ The name of the layer with the largest picture, when the pictures alone, written as base64, pass what one download carries.
fn oversized_picture(document:&DrawingSnapshot)->Option<String>{
    let sizes=||document.assets.retained_entries().iter().map(|(key,asset)|{let semio_s_artifact_draw_drawing_model::DrawingImageSource::Inline{data,..}=&asset.source;(key,data.len().div_ceil(3)*4)});
    if sizes().map(|(_,size)|size).sum::<usize>()<=RAW_OUTPUT_LIMIT{return None;}
    let(largest,_)=sizes().max_by_key(|(_,size)|*size)?;
    let mut layers:Vec<&DrawingLayerNode>=document.layers.iter().collect();
    while let Some(layer)=layers.pop(){match layer{
        DrawingLayerNode::Group(group)=>layers.extend(group.children.iter()),
        DrawingLayerNode::Image(image) if image.image_key==*largest=>return Some(semio_s_artifact_draw_drawing_model::layer_base(layer).name.to_string_owner()),
        _=>{}
    }}
    Some(largest.to_string_owner())
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
