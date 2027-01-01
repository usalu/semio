//! 📖️ Genuine scene owners emit paged PDF objects, transparency resources and exact xref entries.
#[cfg(test)] use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_scene::picture::{PageFilter,PageImage,ScenePicture};
use semio_s_artifact_draw_drawing_scene::preparation::{advance_original_scene, SceneUnit, DocumentScenePlan, DocumentSceneNode, DocumentSceneContent, DocumentSceneError};
use semio_s_artifact_draw_drawing_scene::raster::{RasterSceneAsset, RasterSceneContent, RasterSceneInput, RasterSceneJob, RasterSceneNode, RasterSceneRetirement};
use semio_framework_pixels::compositing::effect::{CompositeEffect, CompositeShadow};
use semio_s_artifact_draw_drawing_geometry::{ArcGeometry, arc_geometry};
use semio_s_artifact_draw_drawing_model::{DrawingSceneEffect, DrawingSceneShadow, FillStyle, GradientStop, StrokeStyle, PathSegment};
use semio_s_artifact_draw_drawing_io::byte_writer::{Fragment, PAGE};
use semio_s_artifact_draw_drawing_write_support::Storage;
use semio_s_artifact_draw_drawing_write_support::scope_geometry::{ConicPathReach, PaintPathCursor, add_effect_insets, effect_raster_extent, extend_point, place, spread, union_expanded};
use semio_framework_job::{OriginalWorkFailure, StepContext};
use semio_framework_value::{RetirementDemand, ValueError, retirement::RetireOwned, work::RetainedWorkLedger};
use semio_framework_value_persistent::list::PagedList;
use std::fmt::Write;

type WriteResult<T> = Result<T, &'static str>;
type Pages=PagedList<Vec<u8>,{usize::MAX}>;
#[derive(Clone,Copy)]
pub struct PdfWriteLimits{pub view_box:[f64;4],pub max_output_bytes:usize,pub max_work:u64}
#[derive(Clone,Copy,Debug)]
pub struct PdfWriteProgress{pub phase:&'static str,pub nodes:usize,pub bytes:usize,pub work:u64,pub done:bool}
#[derive(semio_framework_value::RetireOwned)]
struct Body{pages:Pages,dict:Option<StreamDictionary>,length:usize,category:u8}
impl Body{fn new(dict:Option<StreamDictionary>,category:u8)->Self{Self{pages:Pages::new(),dict,length:0,category}}}
/// 🗂️ Resource dictionary an object is listed under; `0` objects are only referenced by number.
const PRIVATE: u8 = 0;
const XOBJECT: u8 = 1;
const STATE: u8 = 2;
const SHADING: u8 = 3;
const PATTERN: u8 = 4;
#[derive(Clone, Copy)]
enum StreamDictionary {
    Content,
    Form([f64; 4]),
    AlphaForm([f64; 4]),
    Image { width: u32, height: u32, mask: Option<usize> },
    File { asset: usize },
    Tiling { width: f64, height: f64, matrix: [f64; 6] },
    Mesh { bounds: [f64; 4], gray: bool },
}
impl StreamDictionary {
    fn write(self, out: &mut Fragment) -> std::fmt::Result {
        match self {
            Self::Content => Ok(()),
            Self::Form([x0, y0, x1, y1]) => write!(out, "/Type /XObject /Subtype /Form /FormType 1 /BBox [{x0} {y0} {x1} {y1}] /Resources 5 0 R /Group << /S /Transparency /CS /DeviceRGB /I true >>"),
            Self::AlphaForm([x0, y0, x1, y1]) => write!(out, "/Type /XObject /Subtype /Form /BBox [{x0} {y0} {x1} {y1}] /Resources 5 0 R /Group << /S /Transparency /CS /DeviceGray >>"),
            Self::Image { width, height, mask } => {
                let color = if mask.is_some() { "RGB" } else { "Gray" };
                write!(out, "/Type /XObject /Subtype /Image /Width {width} /Height {height} /ColorSpace /Device{color} /BitsPerComponent 8")?;
                if let Some(mask) = mask { write!(out, " /SMask {mask} 0 R")?; }
                Ok(())
            }
            Self::File { .. } => Err(std::fmt::Error),
            Self::Tiling { width, height, matrix: [a, b, c, d, e, f] } => write!(out, "/Type /Pattern /PatternType 1 /PaintType 1 /TilingType 1 /BBox [0 0 {width} {height}] /XStep {width} /YStep {height} /Resources 5 0 R /Matrix [{a} {b} {c} {d} {e} {f}]"),
            Self::Mesh { bounds: [x0, y0, x1, y1], gray } => write!(out, "/ShadingType 4 /ColorSpace /Device{} /BitsPerCoordinate 32 /BitsPerComponent 8 /BitsPerFlag 8 /Decode [{x0} {x1} {y0} {y1}{}]", if gray { "Gray" } else { "RGB" }, if gray { " 0 1" } else { " 0 1 0 1 0 1" }),
        }
    }
}

#[derive(Clone,Copy,Default)]
struct Span{from:f64,to:f64,left:usize,right:usize}
/// 🖌️ One resolved fill or stroke: nothing, one colour or one pattern object, with the graphics state that carries its alpha.
#[derive(Clone,Copy,Default)]
struct Ink{kind:u8,color:[f64;4],pattern:usize,state:usize}
/// 🗃️ One open transparency scope: the group it stands for and the forms its members append to.
#[derive(Clone,Copy,Default)]
struct Scope{node:usize,level:usize,form:usize,mask:usize,hard:bool,luma:bool}
/// 🏗️ The objects one opening scope owns while it is assembled.
#[derive(Clone,Copy,Default)]
struct Opening{step:u8,scan:usize,masked:bool,hard:bool,mask_luma:bool,segment:usize,bounds:[f64;4],form:usize,mask:usize,mask_state:usize,top:usize,shadow_state:usize,state:usize}
/// ✂️ The hard outlines of one clipping mask: disjoint under one winding rule, so their paths add up to the mask.
#[derive(Clone,Copy)]
struct Clip{count:usize,at:usize,even_odd:bool,nodes:[usize;MAX_OUTLINES],boxes:[[f64;4];MAX_OUTLINES]}
/// ✨️ One blurred scope on its way to pixels: its node range, painted extent, raster region and placement.
#[derive(Clone,Copy)]
struct Filtered{depth:usize,first:usize,end:usize,at:usize,member_bounds:[f64;4],reach:[f64;4],depth_with_effects:usize,sample_halo:f64,matte_present:bool,matte_painted:bool,bounds:[f64;4],origin:[f64;2],width:u32,height:u32,scale:f64,opacity:f64,mode:&'static str,parent:usize,luma:bool,state:usize}
/// 📷️ The image object pair one asset is being copied into and where the writer continues afterwards.
#[derive(Clone,Copy,Default)]
struct Picture{asset:usize,object:usize,back:u8,luma:bool}
semio_framework_value::artifact_retire_leaf!(StreamDictionary);
#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
#[doc(hidden)]
pub struct Owners{plan:DocumentScenePlan,objects:PagedList<Option<Body>,{usize::MAX}>,offsets:PagedList<usize,{usize::MAX}>,output:Body,spare:Vec<u8>,raster_nodes:Vec<RasterSceneNode>,raster_assets:Vec<RasterSceneAsset>,raster:Option<RasterSceneJob>,raster_close:Option<RasterSceneRetirement>}
pub struct PdfWriteJob{owners:Owners,failure:Option<&'static str>,limits:PdfWriteLimits,pending:Fragment,destination:usize,phase:u8,xref_record_at:usize,node:usize,part:usize,search:usize,work:u64,bytes:usize,object:usize,object_page:usize,xref:usize,next_free:usize,cancelled:bool,pen:[f64;2],start:[f64;2],open:bool,arc:Option<ArcGeometry>,arc_piece:usize,arc_pieces:usize,arc_to:[f64;2],stroke_pass:bool,function_alpha:bool,resource_part:u8,source_at:usize,next_object:usize,scopes:[Scope;MAX_DEPTH],depth:usize,common:usize,opening:Opening,path_node:usize,path_back:u8,pass:usize,inks:[Ink;2],stops:[usize;64],stop_count:usize,spans:[Span;65],span_count:usize,translucent:bool,shading:usize,function:usize,soft:usize,reach:f64,conic_path:ConicPathReach,bounds_path:PaintPathCursor,picture:Option<Picture>,leaf:usize,luma:bool,clip:Clip,path_map:Option<[f64;6]>,images:[[usize;2];MAX_ASSETS],filtered:Option<Filtered>}
impl RetireOwned for PdfWriteJob{type RetirementCursor = <Owners as RetireOwned>::RetirementCursor;
    fn retirement_seed(self) -> Self::RetirementCursor { self.owners.retirement_seed() }
    fn retirement_ready(&self) -> bool { self.owners.retirement_ready() }fn retirement_birth_bytes(&self)->Option<usize>{self.owners.retirement_birth_bytes()}fn controlled_retirement_supported()->bool{true}}
semio_framework_2d::physical_work_retirement!(PdfWriteRetirement,PdfWriteJob);
const DEFAULT_STATE: usize = 4;
const RESOURCES: usize = 5;
const CONTENT: usize = 6;
const XREF_RECORD_BYTES: usize = 20;
const MAX_DEPTH: usize = 32;
const MAX_ASSETS: usize = 1024;
const MAX_OUTLINES: usize = 64;
/// 📷️ Pixels per PDF unit of a blurred scope, the one place this format needs a raster.
pub const PDF_EFFECT_RESOLUTION: f64 = 2.0;
/// 🧮️ Largest raster of one blurred scope; larger regions are sampled coarser. Filtering holds about 72 bytes per pixel, the file 4.
const MAX_EFFECT_PIXELS: f64 = 4_194_304.0;
/// 🥧️ Stream bytes of one conic mesh: 360 triangles of three 12-byte colour or 10-byte alpha vertices.
const MESH_BYTES: usize = CONIC_WEDGES * 36;
const ALPHA_MESH_BYTES: usize = CONIC_WEDGES * 30;
const RASTER_ASSET: usize = usize::MAX;
const MESH_LIMIT: &str = "drawing.export.pdf-conic-mesh-limit-exceeded";
const IMAGE_LIMIT: &str = "drawing.export.pdf-embedded-image-limit-exceeded";
const EFFECT_LIMIT: &str = "drawing.export.pdf-blurred-layer-limit-exceeded";
/// 🧱️ Object slots held ready ahead of the next step, more than any one step creates.
const OBJECT_RESERVE: usize = 8;
/// 🥧️ Flat wedges one conic gradient is written as: one degree each, as the SVG writer does.
const CONIC_WEDGES: usize = 360;
const SCALAR: &str = "PDF scalar fragment or embedded font authority refused";
fn paint(node:&DocumentSceneNode)->(Option<&FillStyle>,Option<&StrokeStyle>,&str){match &node.content{DocumentSceneContent::Path{fill,stroke,fill_rule,..}|DocumentSceneContent::Glyphs{fill,stroke,fill_rule,..}=>(fill.as_ref(),stroke.as_ref(),fill_rule.as_str()),_=>(None,None,"nonzero")}}
fn paint_of(node:&DocumentSceneNode,pass:usize)->Option<&FillStyle>{let(fill,stroke,_)=paint(node);if pass==0{fill}else{stroke.and_then(|stroke|stroke.paint.as_ref())}}
fn stops(fill:&FillStyle)->&PagedList<GradientStop,{usize::MAX}>{match fill{FillStyle::LinearGradient{stops,..}|FillStyle::RadialGradient{stops,..}|FillStyle::ConicGradient{stops,..}=>stops,_=>unreachable!()}}
/// 🌗️ The grey a luminance mask reads from a colour, so the soft mask sees the canvas coefficients instead of the PDF ones.
fn gray(c:[f64;4],luma:bool)->[f64;4]{if !luma{return c;}let l=0.2126*c[0]+0.7152*c[1]+0.0722*c[2];[l,l,l,c[3]]}
fn color(out:&mut Fragment,c:[f64;4],alpha:bool)->std::fmt::Result{if alpha{write!(out,"{}",c[3])}else{write!(out,"{} {} {}",c[0],c[1],c[2])}}
fn blend(value:&str)->&'static str{match value{"normal"=>"Normal","multiply"=>"Multiply","screen"=>"Screen","overlay"=>"Overlay","darken"=>"Darken","lighten"=>"Lighten","colorDodge"=>"ColorDodge","colorBurn"=>"ColorBurn","hardLight"=>"HardLight","softLight"=>"SoftLight","difference"=>"Difference","exclusion"=>"Exclusion","hue"=>"Hue","saturation"=>"Saturation","color"=>"Color","luminosity"=>"Luminosity",_=>"Normal"}}
fn multiply(a:[f64;6],b:[f64;6])->[f64;6]{[a[0]*b[0]+a[2]*b[1],a[1]*b[0]+a[3]*b[1],a[0]*b[2]+a[2]*b[3],a[1]*b[2]+a[3]*b[3],a[0]*b[4]+a[2]*b[5]+a[4],a[1]*b[4]+a[3]*b[5]+a[5]]}
/// ✂️ Whether one mask member is a hard outline: an opaque unstroked shape that nothing fades, filters or blends.
fn hard_outline(node:&DocumentSceneNode,depth:usize)->bool{
 node.opacity==1.0&&node.blend_mode=="normal"&&node.groups[depth+1].blend_mode=="maskAlpha"&&node.groups[depth+1].opacity==1.0&&node.groups[depth+1].effect.is_none()&&node.groups[depth+2..].iter().all(|group|group.opacity==1.0&&group.blend_mode=="normal"&&group.effect.is_none())&&matches!(paint(node),(Some(FillStyle::Solid{color}),stroke,_) if color[3]==1.0&&stroke.is_none_or(|stroke|stroke.width<=0.0))
}
fn blurred(effect:Option<DrawingSceneEffect>)->bool{effect.is_some_and(|effect|effect.blur>0.0||effect.shadow.is_some_and(|shadow|shadow.blur>0.0))}
fn scaled(effect:DrawingSceneEffect,k:f64)->DrawingSceneEffect{DrawingSceneEffect{blur:effect.blur*k,shadow:effect.shadow.map(|shadow|DrawingSceneShadow{dx:shadow.dx*k,dy:shadow.dy*k,blur:shadow.blur*k,color:shadow.color})}}
const UNPAINTED:[f64;4]=[f64::INFINITY,f64::INFINITY,f64::NEG_INFINITY,f64::NEG_INFINITY];
fn apart(a:[f64;4],b:[f64;4])->bool{a[2]<=b[0]||b[2]<=a[0]||a[3]<=b[1]||b[3]<=a[1]}
fn source(owners:&Owners,asset:usize)->WriteResult<(u32,u32)>{if asset==RASTER_ASSET{let image=owners.raster.as_ref().ok_or("Missing PDF effect raster")?.result().map_err(|_|"Missing PDF effect raster")?;return Ok((image.width,image.height));}let image=&owners.plan.assets.get(asset).ok_or("Missing authoritative PDF image")?.image;Ok((image.width,image.height))}
/// 📷️ The imported stream of an asset when the page can take it as it is; a luminance mask is computed from pixels instead.
fn passed(owners:&Owners,asset:usize,luma:bool)->Option<(&ScenePicture,&PageImage)>{if asset==RASTER_ASSET||luma{return None;}let picture=owners.plan.assets.get(asset)?.picture.as_deref()?;Some((picture,picture.file.as_ref()?.page.as_ref()?))}
/// 📑️ The image dictionary of a passed-on stream: a JPEG whole, or a PNG's compressed rows with their predictor and palette.
fn file_dictionary(owners:&Owners,asset:usize,out:&mut Fragment)->std::fmt::Result{
    let(_,page)=passed(owners,asset,false).ok_or(std::fmt::Error)?;
    write!(out,"/Type /XObject /Subtype /Image /Width {} /Height {} /BitsPerComponent 8 /ColorSpace ",page.width,page.height)?;
    if page.palette.is_empty(){out.write_str(if page.colors==1{"/DeviceGray"}else{"/DeviceRGB"})?;}else{write!(out,"[/Indexed /DeviceRGB {} <",page.palette.len()/3-1)?;for byte in &page.palette{write!(out,"{byte:02x}")?;}out.write_str(">]")?;}
    match page.filter{PageFilter::Dct=>out.write_str(" /Filter /DCTDecode"),PageFilter::PngRows=>write!(out," /Filter /FlateDecode /DecodeParms << /Predictor 15 /Colors {} /BitsPerComponent 8 /Columns {} >>",page.colors,page.width)}
}
/// 🧭️ The operator that stands a stored JPEG upright inside the unit image square, whose rows run upwards in a page.
fn upright(picture:Option<(&ScenePicture,&PageImage)>)->String{picture.and_then(|(picture,_)|picture.upright()).map_or_else(String::new,|[a,b,c,d,e,f]|format!("{a} {} {} {d} {} {} cm ",-b,-c,c+e,1.0-d-f))}
fn create(objects:&mut PagedList<Option<Body>,{usize::MAX}>,destination:&mut usize,id:usize,dict:Option<StreamDictionary>,category:u8){let slot=objects.get_mut(id).unwrap();assert!(slot.is_none());*slot=Some(Body::new(dict,category));*destination=id;}
impl PdfWriteJob{
 pub fn new(plan:DocumentScenePlan,limits:PdfWriteLimits)->Self{let failure=(!limits.view_box.iter().all(|n|n.is_finite())||limits.view_box[2]<=0.0||limits.view_box[3]<=0.0||!(64..=67108864).contains(&limits.max_output_bytes)||!(1..=1000000000).contains(&limits.max_work)||plan.nodes.len()>1024||plan.assets.len()>MAX_ASSETS).then_some("Invalid PDF writer limits");Self{owners:Owners{plan,objects:PagedList::new(),offsets:PagedList::new(),output:Body::new(None,PRIVATE),spare:Vec::new(),raster_nodes:Vec::new(),raster_assets:Vec::new(),raster:None,raster_close:None},failure,limits,pending:Fragment::default(),destination:0,phase:0,xref_record_at:0,node:0,part:0,search:0,work:0,bytes:0,object:0,object_page:0,xref:0,next_free:0,cancelled:false,pen:[0.0;2],start:[0.0;2],open:false,arc:None,arc_piece:0,arc_pieces:0,arc_to:[0.0;2],stroke_pass:false,function_alpha:false,resource_part:0,source_at:0,next_object:CONTENT+1,scopes:[Scope::default();MAX_DEPTH],depth:0,common:0,opening:Opening::default(),path_node:0,path_back:0,pass:0,inks:[Ink::default();2],stops:[0;64],stop_count:0,spans:[Span::default();65],span_count:0,translucent:false,shading:0,function:0,soft:0,reach:0.0,conic_path:ConicPathReach::default(),bounds_path:PaintPathCursor::default(),picture:None,leaf:0,luma:false,clip:Clip{count:0,at:0,even_odd:false,nodes:[0;MAX_OUTLINES],boxes:[[0.0;4];MAX_OUTLINES]},path_map:None,images:[[0;2];MAX_ASSETS],filtered:None}}
 fn stage(&self)->&'static str{match self.phase{0=>"init",1=>"node",2=>"parent",3=>"scan",4=>"group",5=>"clip",7=>"call",8=>"layerState",9=>"preparePaint",10=>"spans",11=>"shade",12=>"functionStart",13=>"functionPieces",14=>"functionBounds",15=>"functionEncode",16=>"pattern",17=>"maskForm",18=>"maskState",19=>"reach",20=>"wedges",21=>"tile",22=>"paintState",23=>"bodyStart",24=>"fill",25=>"path",26=>"pathPaint",27=>"stroke",28=>"dash",30=>"asset",31=>"leafEnd",32=>"imageRgb",33=>"imageData",34=>"imageAlpha",39=>"next",40=>"catalog",41=>"pages",42=>"page",43=>"defaultState",44=>"resources",45=>"resourceEntries",46=>"fileHeader",47=>"objectHeader",48=>"objectData",50=>"freeChain",51=>"xref",52=>"effectBounds",53=>"effectReserve",54=>"effectNodes",55=>"effectRaster",56=>"effectState",57=>"effectPlace",58=>"effectClose",60=>"complete",_=>"refused"}}
 fn done(&self)->bool{self.phase==60&&self.pending.at==self.pending.len}
 fn xref_record_pending(&self) -> bool {
     self.pending.at == self.pending.len && self.phase == 51 && self.object < self.owners.objects.len()
 }
 fn reservation_pending(&self) -> bool {
     (self.phase < 40 || (52..60).contains(&self.phase)) && self.owners.objects.len() < self.next_object + OBJECT_RESERVE
 }
 fn reset_path(&mut self){self.part=0;self.pen=[0.0;2];self.start=[0.0;2];self.open=false;self.arc=None;}
 fn allocate(&mut self)->usize{let id=self.next_object;self.next_object+=1;id}
 fn create(&mut self,id:usize,dict:Option<StreamDictionary>,category:u8){create(&mut self.owners.objects,&mut self.destination,id,dict,category);}
 fn view_form(&self)->StreamDictionary{let[x,y,width,height]=self.limits.view_box;StreamDictionary::Form([x,y,x+width,y+height])}
 fn parent_stream(&self)->usize{if self.depth>0{self.scopes[self.depth-1].form}else{CONTENT}}
 fn finish_pass(&mut self){if self.pass==0{self.pass=1;self.part=0;self.stop_count=0;self.phase=9;}else{self.phase=23;}}
 /// 📋️ Quotes the next retained PDF operation for scheduling and diagnostics.
 pub(crate) fn next_demand(&self) -> Result<RetirementDemand, ValueError> {
    let slot_error = ValueError::invariant;
    let direct_xref = self.xref_record_pending();
    if direct_xref || self.pending.at < self.pending.len {
        let target = if self.destination == 0 { &self.owners.output } else { self.owners.objects[self.destination].as_ref().unwrap() };
        if let Some(page) = target.pages.last().filter(|page| page.len() < PAGE) {
            let remaining = if direct_xref { XREF_RECORD_BYTES - self.xref_record_at } else { self.pending.len - self.pending.at };
            let copy_bytes = remaining.min(PAGE - page.len());
            return Ok(RetirementDemand { copy_bytes, depth: 1, ..Default::default() });
        }
        let mut demand = RetainedWorkLedger::slot_demand(&target.pages).map_err(slot_error)?;
        if demand.capacity_bytes == 0 && self.owners.spare.capacity() == 0 { demand.capacity_bytes = PAGE; }
        return Ok(demand);
    }
    if self.phase == 55 && !self.reservation_pending() {
        if let Some(raster) = self.owners.raster.as_ref() { return Ok(raster.next_work_demand()); }
    }
    if self.phase == 58 && !self.reservation_pending() {
        if let Some(close) = self.owners.raster_close.as_ref() { return close.next_demand(PAGE); }
    }
    if self.phase == 53 && !self.reservation_pending() {
        if let Some(filtered) = self.filtered {
            let nodes = filtered.end - filtered.first;
            let assets = self.owners.plan.assets.len();
            let capacity_bytes = if self.owners.raster_nodes.capacity() < nodes { nodes * std::mem::size_of::<RasterSceneNode>() } else if self.owners.raster_assets.capacity() < assets { assets * std::mem::size_of::<RasterSceneAsset>() } else { 0 };
            return Ok(RetirementDemand { capacity_bytes, depth: 1, ..Default::default() });
        }
    }
    if self.reservation_pending() {
        let mut demand = RetainedWorkLedger::slot_demand(&self.owners.objects).map_err(slot_error)?;
        if demand.capacity_bytes == 0 {
            let offset = RetainedWorkLedger::slot_demand(&self.owners.offsets).map_err(slot_error)?;
            demand.copy_bytes += offset.copy_bytes;
            demand.capacity_bytes = offset.capacity_bytes;
            demand.depth = demand.depth.max(offset.depth);
        }
        return Ok(demand);
    }
    Ok(RetirementDemand { depth: 1, ..Default::default() })
 }
 fn step(&mut self, storage: &mut Storage<'_, '_>) -> WriteResult<bool> {
    let direct_xref = self.xref_record_pending();
    if direct_xref || self.pending.at < self.pending.len {
        let xref = direct_xref.then(|| (self.owners.offsets[self.object], self.owners.objects[self.object].is_some()));
        let target = if self.destination == 0 { &mut self.owners.output } else { self.owners.objects[self.destination].as_mut().unwrap() };
        if target.pages.last().is_none_or(|page| page.len() == PAGE) {
            if !storage.slot(&mut target.pages, "PDF paged list allocation refused")? { return Ok(true); }
            if !storage.page(&mut self.owners.spare, PAGE, "PDF page allocation refused")? { return Ok(false); }
            if let Err(page) = storage.push(&mut target.pages, std::mem::take(&mut self.owners.spare)) {
                self.owners.spare = page;
                return Err("PDF page reservation lost");
            }
            return Ok(true);
        }
        let page = target.pages.last_mut().unwrap();
        let remaining = if direct_xref { XREF_RECORD_BYTES - self.xref_record_at } else { self.pending.len - self.pending.at };
        let count = remaining.min(PAGE - page.len());
        if (if self.destination == 0 { target.length } else { self.bytes }) + count > self.limits.max_output_bytes {
            return Err("drawing.export.pdf-output-or-private-body-byte-limit-exceeded");
        }
        if !storage.copy(count) { return Ok(false); }
        if let Some((mut offset, in_use)) = xref {
            let mut record = *b"0000000000 00000 f \n";
            for digit in record[..10].iter_mut().rev() {
                if offset == 0 { break; }
                *digit += (offset % 10) as u8;
                offset /= 10;
            }
            if in_use { record[17] = b'n'; }
            let end = self.xref_record_at + count;
            page.extend_from_slice(&record[self.xref_record_at..end]);
            if end == XREF_RECORD_BYTES {
                self.object += 1;
                self.xref_record_at = 0;
            } else {
                self.xref_record_at = end;
            }
        } else {
            page.extend_from_slice(&self.pending.bytes[self.pending.at..self.pending.at + count]);
            self.pending.at += count;
        }
        target.length += count;
        if self.destination != 0 { self.bytes += count; }
        return Ok(true);
    }
  self.pending.reset();
  if self.reservation_pending(){if !storage.slot(&mut self.owners.objects, "PDF paged list allocation refused")?||!storage.slot(&mut self.owners.offsets, "PDF paged list allocation refused")?{return Ok(true);}storage.push(&mut self.owners.objects,None).unwrap_or_else(|_|unreachable!());storage.push(&mut self.owners.offsets,0).unwrap_or_else(|_|unreachable!());return Ok(true);}
  match self.phase{
   0..=8=>self.scope_step()?,
   9..=22=>self.paint_step()?,
   23..=39=>self.leaf_step()?,
   52..=58=>return self.effect_step(storage),
   _=>self.file_step()?,
  }
  Ok(true)
 }
 /// 🗃️ Matches a node's ancestry against the open scopes and opens transparency groups, clips and soft masks.
 fn scope_step(&mut self)->WriteResult<()>{
  let[x,y,_,height]=self.limits.view_box;
  match self.phase{
   0=>{self.create(CONTENT,Some(StreamDictionary::Content),PRIVATE);write!(&mut self.pending,"q 1 0 0 -1 {} {} cm\n",-x,y+height).map_err(|_|SCALAR)?;self.phase=1;}
   1=>{let Some(node)=self.owners.plan.nodes.get(self.node)else{self.destination=CONTENT;self.pending.write_str("Q\n").map_err(|_|SCALAR)?;self.depth=0;self.phase=40;return Ok(());};if matches!(node.content,DocumentSceneContent::Boolean{..}|DocumentSceneContent::Trace{..}|DocumentSceneContent::Text{..}){return Err("PDF requires resolved authored geometry");}if node.groups.len()>MAX_DEPTH{return Err("drawing.export.pdf-scope-depth-exceeded");}if !node.visible||node.opacity<=0.0||matches!(node.content,DocumentSceneContent::Group{..}){self.node+=1;}else{self.common=0;self.phase=2;}}
   2=>{let node=&self.owners.plan.nodes[self.node];if self.common<self.depth&&self.common<node.groups.len(){let scope=self.scopes[self.common];if self.owners.plan.nodes[scope.node].groups[scope.level].id==node.groups[self.common].id{self.common+=1;return Ok(());}}self.depth=self.common;if self.depth==node.groups.len(){self.phase=7;}else if node.groups[self.depth].blend_mode.starts_with("mask")&&self.depth>0&&self.scopes[self.depth-1].hard{self.node+=1;self.phase=1;}else if blurred(node.groups[self.depth].effect){let group=&node.groups[self.depth];let(opacity,mode,luminance)=(group.opacity,blend(&group.blend_mode),group.blend_mode=="maskLuminance");let parent=self.parent_stream();let luma=luminance||self.depth>0&&self.scopes[self.depth-1].luma;self.filtered=Some(Filtered{depth:self.depth,first:self.node,end:self.node,at:self.node,member_bounds:UNPAINTED,reach:[0.0;4],depth_with_effects:1,sample_halo:0.0,matte_present:false,matte_painted:false,bounds:UNPAINTED,origin:[0.0;2],width:0,height:0,scale:PDF_EFFECT_RESOLUTION,opacity,mode,parent,luma,state:0});self.part=0;self.phase=52;}else{self.opening=Opening{scan:self.node,hard:true,bounds:UNPAINTED,..Opening::default()};self.clip.count=0;self.phase=3;}}
   3=>self.scan_step(),
   4=>self.group_step()?,
   5=>{self.destination=self.scopes[self.depth-1].form;if self.clip.at<self.clip.count{let clip=self.clip.nodes[self.clip.at];self.clip.at+=1;self.reset_path();self.path_node=clip;self.path_map=Some(self.owners.plan.nodes[clip].transform);self.path_back=5;self.phase=25;}else{let star=if self.clip.even_odd{"*"}else{""};write!(&mut self.pending,"0 0 0 0 re W{star} n\n").map_err(|_|SCALAR)?;self.common=self.depth;self.phase=2;}}
   7=>{let parent=self.parent_stream();let node=&self.owners.plan.nodes[self.node];let plain=node.opacity==1.0&&blend(&node.blend_mode)=="Normal";self.leaf=self.allocate();self.opening.state=if plain{DEFAULT_STATE}else{self.allocate()};self.destination=parent;write!(&mut self.pending,"q /G{} gs /X{} Do Q\n",self.opening.state,self.leaf).map_err(|_|SCALAR)?;self.phase=8;}
   8=>{let(leaf,state,form)=(self.leaf,self.opening.state,self.view_form());self.create(leaf,Some(form),XOBJECT);if state!=DEFAULT_STATE{self.create(state,None,STATE);let node=&self.owners.plan.nodes[self.node];let mode=blend(&node.blend_mode);write!(&mut self.pending,"<< /Type /ExtGState /ca {} /CA {} /BM /{mode} >>",node.opacity,node.opacity).map_err(|_|SCALAR)?;}self.luma=self.depth>0&&self.scopes[self.depth-1].luma;self.inks=[Ink::default();2];self.pass=0;self.part=0;self.stop_count=0;self.phase=9;}
   _=>{}
  }
  Ok(())
 }
 /// 🔭️ Looks ahead through one group for its mask, one member or outline segment per turn, and decides whether it clips hard.
 fn scan_step(&mut self){
  let depth=self.depth;
  let id=&self.owners.plan.nodes[self.node].groups[depth].id;
  let Some(other)=self.owners.plan.nodes.get(self.opening.scan).filter(|other|other.groups.get(depth).is_some_and(|group|&group.id==id))else{
   self.opening.hard&=self.opening.masked;
   if self.opening.hard&&self.clip.count==0{self.node=self.opening.scan;self.phase=1;}
   else{self.phase=4;}
   return;
  };
  if let Some(group)=other.groups.get(depth+1).filter(|group|group.blend_mode.starts_with("mask")&&group.id.strip_suffix("#mask")==Some(id.as_str())){
   self.opening.masked=true;
   self.opening.mask_luma=group.blend_mode=="maskLuminance";
   if !other.visible||other.opacity<=0.0||matches!(other.content,DocumentSceneContent::Group{..}){
    self.opening.scan+=1;
    return;
   }
   if self.opening.hard&&!hard_outline(other,depth){self.opening.hard=false;}
   if self.opening.hard{
    let(DocumentSceneContent::Path{segments,fill_rule,..}|DocumentSceneContent::Glyphs{segments,fill_rule,..})=&other.content else{return;};
    if let Some(segment)=segments.get(self.opening.segment){if self.opening.segment==0{self.bounds_path=PaintPathCursor::default();}self.bounds_path.extend(&mut self.opening.bounds,other.transform,segment,0.0);self.opening.segment+=1;return;}
    let(bounds,even_odd,count)=(self.opening.bounds,fill_rule.as_str()=="evenodd",self.clip.count);
    if count==MAX_OUTLINES||count>0&&self.clip.even_odd!=even_odd||!self.clip.boxes[..count].iter().all(|other|apart(*other,bounds)){self.opening.hard=false;}else{self.clip.nodes[count]=self.opening.scan;self.clip.boxes[count]=bounds;self.clip.even_odd=even_odd;self.clip.count+=1;}
   }
   self.opening.segment=0;self.opening.bounds=UNPAINTED;
  }
  self.opening.scan+=1;
 }
 /// 🧩️ Assembles one scope object per turn: content form, soft mask, native drop shadow and the invocation in the parent.
 fn group_step(&mut self)->WriteResult<()>{
  let(depth,node)=(self.depth,self.node);
  let parent=self.parent_stream();
  let inherited=depth>0&&self.scopes[depth-1].luma;
  let group=&self.owners.plan.nodes[node].groups[depth];
  let luma=inherited||group.blend_mode=="maskLuminance";
  let mask_scope=group.blend_mode.starts_with("mask");
  let shadow=group.effect.as_ref().and_then(|effect|effect.shadow);
  let opacity=group.opacity;
  let mode=if mask_scope{"Normal"}else{blend(&group.blend_mode)};
  if mask_scope&&depth>0&&self.scopes[depth-1].mask!=0{let form=self.scopes[depth-1].mask;self.scopes[depth]=Scope{node,level:depth,form,mask:0,hard:false,luma};self.depth+=1;self.common=self.depth;self.phase=2;return Ok(());}
  let soft=self.opening.masked&&!self.opening.hard;
  let subtype=if self.opening.mask_luma{"Luminosity"}else{"Alpha"};
  let[x,y,width,height]=self.limits.view_box;
  let view=self.view_form();
  match self.opening.step{
   0=>{self.opening.form=self.allocate();self.opening.top=self.opening.form;self.create(self.opening.form,Some(view),XOBJECT);self.opening.step=1;}
   1=>{if soft{self.opening.mask=self.allocate();self.create(self.opening.mask,Some(view),XOBJECT);}self.opening.step=if soft&&shadow.is_some(){2}else if shadow.is_some(){4}else{6};}
   2=>{self.opening.mask_state=self.allocate();self.create(self.opening.mask_state,None,STATE);write!(&mut self.pending,"<< /Type /ExtGState /SMask << /S /{subtype} /G {} 0 R >> >>",self.opening.mask).map_err(|_|SCALAR)?;self.opening.step=3;}
   3=>{let inner=self.opening.top;self.opening.top=self.allocate();self.create(self.opening.top,Some(view),XOBJECT);write!(&mut self.pending,"q /G{} gs /X{inner} Do Q\n",self.opening.mask_state).map_err(|_|SCALAR)?;self.opening.step=4;}
   4=>{let shadow=shadow.ok_or("Missing PDF shadow")?;self.opening.shadow_state=self.allocate();self.create(self.opening.shadow_state,None,STATE);write!(&mut self.pending,"<< /Type /ExtGState /ca {} /CA {} /BM /Normal /SMask << /S /Alpha /G {} 0 R >> >>",shadow.color[3],shadow.color[3],self.opening.top).map_err(|_|SCALAR)?;self.opening.step=5;}
   5=>{let shadow=shadow.ok_or("Missing PDF shadow")?;let inner=self.opening.top;self.opening.top=self.allocate();self.create(self.opening.top,Some(view),XOBJECT);let[r,g,b,_]=gray(shadow.color,luma);write!(&mut self.pending,"q 1 0 0 1 {} {} cm /G{} gs {r} {g} {b} rg {} {} {width} {height} re f Q\n/X{inner} Do\n",shadow.dx,shadow.dy,self.opening.shadow_state,x-shadow.dx,y-shadow.dy).map_err(|_|SCALAR)?;self.opening.step=6;}
   6=>{let masked_here=soft&&shadow.is_none();if opacity==1.0&&mode=="Normal"&&!masked_here{self.opening.state=DEFAULT_STATE;}else{self.opening.state=self.allocate();self.create(self.opening.state,None,STATE);write!(&mut self.pending,"<< /Type /ExtGState /ca {opacity} /CA {opacity} /BM /{mode}").map_err(|_|SCALAR)?;if masked_here{write!(&mut self.pending," /SMask << /S /{subtype} /G {} 0 R >>",self.opening.mask).map_err(|_|SCALAR)?;}self.pending.write_str(" >>").map_err(|_|SCALAR)?;}self.opening.step=7;}
   _=>{self.destination=parent;write!(&mut self.pending,"q /G{} gs /X{} Do Q\n",self.opening.state,self.opening.top).map_err(|_|SCALAR)?;let hard=self.opening.masked&&self.opening.hard;self.scopes[depth]=Scope{node,level:depth,form:self.opening.form,mask:self.opening.mask,hard,luma};self.depth+=1;self.common=self.depth;self.clip.at=0;self.phase=if hard{5}else{2};}
  }
  Ok(())
 }
 /// 🖌️ Resolves the fill, then the stroke, into colours, shading patterns, conic meshes or image tiles.
 fn paint_step(&mut self)->WriteResult<()>{
  let[x,y,width,height]=self.limits.view_box;
  let(pass,alpha,luma)=(self.pass,self.function_alpha,self.luma);
  let node=&self.owners.plan.nodes[self.node];
  match self.phase{
   9=>{
     if matches!(node.content,DocumentSceneContent::Image{..}){self.phase=23;return Ok(());}
     let stroke=paint(node).1.filter(|stroke|stroke.width>0.0);
     let source=if pass==0{paint(node).0}else{stroke.and_then(|stroke|stroke.paint.as_ref())};
     let solid=|color:[f64;4]|if color[3]>0.0{Ink{kind:1,color:gray(color,luma),..Ink::default()}}else{Ink::default()};
     if pass==1&&stroke.is_none()||pass==0&&source.is_none(){self.finish_pass();return Ok(());}
     let Some(fill)=source else{self.inks[1]=solid(stroke.ok_or("Missing PDF stroke")?.color);self.phase=22;return Ok(());};
     if let FillStyle::Solid{color}=fill{self.inks[pass]=solid(*color);self.phase=22;return Ok(());}
     if matches!(fill,FillStyle::Pattern{..}){self.search=0;self.phase=21;return Ok(());}
     let stops=stops(fill);if stops.len()>64{return Err("PDF retained paint stop capacity exceeded");}
     if self.part==0{self.translucent=false;}
     if self.part<stops.len(){let index=self.part;self.part+=1;let mut at=self.stop_count;while at>0&&stops[self.stops[at-1]].offset>stops[index].offset{self.stops[at]=self.stops[at-1];at-=1;}self.stops[at]=index;self.stop_count+=1;self.translucent|=stops[index].color[3]!=1.0;return Ok(());}
     let degenerate=match fill{FillStyle::LinearGradient{x1,y1,x2,y2,..}=>x1==x2&&y1==y2,FillStyle::RadialGradient{r,..}=>*r==0.0,_=>false};
     if self.stop_count<=1||degenerate{let color=if self.stop_count==0{[0.0;4]}else{stops[self.stops[if degenerate{self.stop_count-1}else{0}]].color};self.inks[pass]=solid(color);self.phase=22;return Ok(());}
     self.part=0;self.span_count=0;self.function_alpha=false;
     if matches!(fill,FillStyle::ConicGradient{..}){self.reach=0.0;self.conic_path=ConicPathReach::default();self.shading=0;self.phase=19;}else{self.phase=10;}
   }
   10=>{let stops=stops(paint_of(node,pass).ok_or("Missing PDF gradient")?);let span=if self.part==0{self.part+=1;let first=self.stops[0];(stops[first].offset>0.0).then_some(Span{from:0.0,to:stops[first].offset,left:first,right:first})}else if self.part<self.stop_count{let a=self.stops[self.part-1];let b=self.stops[self.part];self.part+=1;(stops[b].offset>stops[a].offset).then_some(Span{from:stops[a].offset,to:stops[b].offset,left:a,right:b})}else{self.phase=11;let last=self.stops[self.stop_count-1];(stops[last].offset<1.0).then_some(Span{from:stops[last].offset,to:1.0,left:last,right:last})};if let Some(span)=span{self.spans[self.span_count]=span;self.span_count+=1;}}
   11=>{let fill=paint_of(node,pass).ok_or("Missing PDF gradient")?;self.shading=self.next_object;self.function=self.next_object+1;self.next_object+=2;create(&mut self.owners.objects,&mut self.destination,self.shading,None,SHADING);let out=&mut self.pending;(||->std::fmt::Result{write!(out,"<< /ShadingType {} /ColorSpace /Device{} /Coords [",if matches!(fill,FillStyle::LinearGradient{..}){2}else{3},if alpha{"Gray"}else{"RGB"})?;match fill{FillStyle::LinearGradient{x1,y1,x2,y2,..}=>write!(out,"{x1} {y1} {x2} {y2}")?,FillStyle::RadialGradient{cx,cy,r,..}=>write!(out,"{cx} {cy} 0 {cx} {cy} {r}")?,_=>return Err(std::fmt::Error)};write!(out,"] /Function {} 0 R /Extend [true true] >>",self.function)})().map_err(|_|SCALAR)?;self.phase=12;}
   12=>{let function=self.function;self.create(function,None,PRIVATE);self.pending.write_str("<< /FunctionType 3 /Domain [0 1] /Functions [").map_err(|_|SCALAR)?;self.part=0;self.phase=13;}
   13=>{let stops=stops(paint_of(node,pass).ok_or("Missing PDF gradient")?);let out=&mut self.pending;if self.part<self.span_count{let span=self.spans[self.part];self.part+=1;(||->std::fmt::Result{out.write_str("<< /FunctionType 2 /Domain [0 1] /C0 [")?;color(out,gray(stops[span.left].color,luma),alpha)?;out.write_str("] /C1 [")?;color(out,gray(stops[span.right].color,luma),alpha)?;out.write_str("] /N 1 >> ")})().map_err(|_|SCALAR)?;}else{out.write_str("] /Bounds [").map_err(|_|SCALAR)?;self.part=0;self.phase=14;}}
   14=>{if self.part+1<self.span_count{write!(&mut self.pending,"{} ",self.spans[self.part].to).map_err(|_|SCALAR)?;self.part+=1;}else{self.pending.write_str("] /Encode [").map_err(|_|SCALAR)?;self.part=0;self.phase=15;}}
   15=>{if self.part<self.span_count{self.part+=1;self.pending.write_str("0 1 ").map_err(|_|SCALAR)?;}else{self.pending.write_str("] >>").map_err(|_|SCALAR)?;self.phase=if alpha{17}else{16};}}
   16=>{let[a,b,c,d,e,f]=node.transform;let pattern=self.allocate();self.create(pattern,None,PATTERN);write!(&mut self.pending,"<< /Type /Pattern /PatternType 2 /Shading {} 0 R /Matrix [{a} {b} {c} {d} {e} {f}] >>",self.shading).map_err(|_|SCALAR)?;self.inks[pass]=Ink{kind:2,pattern,..Ink::default()};if self.translucent{self.function_alpha=true;self.part=0;self.phase=if matches!(paint_of(&self.owners.plan.nodes[self.node],pass),Some(FillStyle::ConicGradient{..})){self.shading=0;20}else{11};}else{self.phase=22;}}
   17=>{let[a,b,c,d,e,f]=node.transform;let det=a*d-b*c;let mut bounds=[f64::INFINITY,f64::INFINITY,f64::NEG_INFINITY,f64::NEG_INFINITY];for[px,py]in [[x,y],[x+width,y],[x,y+height],[x+width,y+height]]{let p=if det!=0.0{[(d*(px-e)-c*(py-f))/det,(-b*(px-e)+a*(py-f))/det]}else{[x,y]};bounds=[bounds[0].min(p[0]),bounds[1].min(p[1]),bounds[2].max(p[0]),bounds[3].max(p[1])];}self.soft=self.allocate();let(soft,shading)=(self.soft,self.shading);self.create(soft,Some(StreamDictionary::AlphaForm(bounds)),PRIVATE);write!(&mut self.pending,"/S{shading} sh\n").map_err(|_|SCALAR)?;self.phase=18;}
   18=>{let state=self.allocate();self.create(state,None,STATE);write!(&mut self.pending,"<< /Type /ExtGState /SMask << /S /Luminosity /G {} 0 R >> >>",self.soft).map_err(|_|SCALAR)?;self.inks[pass].state=state;self.phase=22;}
   19=>{let(segments,stroke)=match &node.content{DocumentSceneContent::Path{segments,stroke,..}|DocumentSceneContent::Glyphs{segments,stroke,..}=>(segments,stroke),_=>return Err("Missing PDF conic outline")};let Some(FillStyle::ConicGradient{cx,cy,..})=paint_of(node,pass)else{return Err("Missing PDF conic gradient");};if let Some(segment)=segments.get(self.part){self.reach=self.reach.max(self.conic_path.include(segment,*cx,*cy));self.part+=1;}else{let pad=stroke.as_ref().map_or(0.0,|stroke|stroke.width*stroke.miter_limit_or_default().max(1.0));self.reach=(self.reach+pad).max(1.0);let needed=MESH_BYTES+if self.translucent{ALPHA_MESH_BYTES}else{0};if self.bytes+needed>self.limits.max_output_bytes{return Err(MESH_LIMIT);}self.part=0;self.phase=20;}}
   20=>{let Some(FillStyle::ConicGradient{cx,cy,angle,stops})=paint_of(node,pass)else{return Err("Missing PDF conic gradient");};let(left,top,span)=(cx-2.0*self.reach,cy-2.0*self.reach,4.0*self.reach);
     if self.shading==0{self.shading=self.next_object;self.next_object+=1;create(&mut self.owners.objects,&mut self.destination,self.shading,Some(StreamDictionary::Mesh{bounds:[left,top,left+span,top+span],gray:alpha}),SHADING);}
     else if self.part<CONIC_WEDGES{
       let turn=|step:f64|angle+step/CONIC_WEDGES as f64*std::f64::consts::TAU;let(from,to,k)=(turn(self.part as f64),turn(self.part as f64+1.0),2.0*self.reach);let at=(self.part as f64+0.5)/CONIC_WEDGES as f64;let order=&self.stops[..self.stop_count];let right=order.partition_point(|&index|stops[index].offset<=at);
       let sample=if right==0{stops[order[0]].color}else if right==order.len(){stops[order[right-1]].color}else{let(a,b)=(&stops[order[right-1]],&stops[order[right]]);let t=(at-a.offset)/(b.offset-a.offset);std::array::from_fn(|channel|a.color[channel]+(b.color[channel]-a.color[channel])*t)};
       let sample=gray(sample,luma);let byte=|value:f64|(value*255.0).round().clamp(0.0,255.0)as u8;
       for[px,py]in [[*cx,*cy],[cx+k*from.cos(),cy+k*from.sin()],[cx+k*to.cos(),cy+k*to.sin()]]{let place=|value:f64,low:f64|(((value-low)/span*4294967295.0).round().clamp(0.0,4294967295.0)as u32).to_be_bytes();(||->std::fmt::Result{self.pending.write_bytes(&[0])?;self.pending.write_bytes(&place(px,left))?;self.pending.write_bytes(&place(py,top))?;if alpha{self.pending.write_bytes(&[byte(sample[3])])}else{self.pending.write_bytes(&[byte(sample[0]),byte(sample[1]),byte(sample[2])])}})().map_err(|_|SCALAR)?;}
       self.part+=1;
     }else{self.phase=if alpha{17}else{16};}
   }
   21=>{let Some(FillStyle::Pattern{asset,width:wide,height:high,transform,..})=paint_of(node,pass)else{return Err("Missing PDF pattern");};let Some(source)=self.owners.plan.assets.get(self.search)else{return Err("drawing.export.missing-authoritative-pdf-image");};if !asset.eq_str(&source.id){self.search+=1;return Ok(());}
     let(wide,high,matrix)=(*wide,*high,multiply(node.transform,*transform));let shared=self.images[self.search][usize::from(luma)];let file=passed(&self.owners,self.search,luma);if shared==0&&self.bytes+file.map_or(source.image.samples.len()*4,|(_,page)|page.length())>self.limits.max_output_bytes{return Err(IMAGE_LIMIT);}let turn=upright(file);let object=if shared==0{let object=self.next_object;self.next_object+=if file.is_some(){1}else{2};object}else{shared};let pattern=self.next_object;self.next_object+=1;create(&mut self.owners.objects,&mut self.destination,pattern,Some(StreamDictionary::Tiling{width:wide,height:high,matrix}),PATTERN);write!(&mut self.pending,"{wide} 0 0 {} 0 {high} cm {turn}/X{object} Do\n",-high).map_err(|_|SCALAR)?;self.inks[pass]=Ink{kind:2,pattern,..Ink::default()};if shared==0{self.images[self.search][usize::from(luma)]=object;self.picture=Some(Picture{asset:self.search,object,back:0,luma});self.phase=32;}else{self.phase=22;}}
   22=>{let ink=self.inks[pass];let alpha=if ink.kind==1{ink.color[3]}else{match paint_of(node,pass){Some(FillStyle::Pattern{opacity,..})=>opacity.unwrap_or(1.0),_=>1.0}};if alpha!=1.0{let state=self.allocate();self.create(state,None,STATE);let(fill_alpha,stroke_alpha)=if pass==0{(alpha,1.0)}else{(1.0,alpha)};write!(&mut self.pending,"<< /Type /ExtGState /ca {fill_alpha} /CA {stroke_alpha} /BM /Normal >>").map_err(|_|SCALAR)?;self.inks[pass].state=state;}self.finish_pass();}
   _=>{}
  }
  Ok(())
 }
 /// 🍃️ Writes one leaf's own content: fill and stroke operators or its image.
 fn leaf_step(&mut self)->WriteResult<()>{
  let id=self.leaf;
  match self.phase{
   23=>{let node=&self.owners.plan.nodes[self.node];self.destination=id;let[a,b,c,d,e,f]=node.transform;write!(&mut self.pending,"q {a} {b} {c} {d} {e} {f} cm\n").map_err(|_|SCALAR)?;self.part=0;self.search=0;self.stroke_pass=false;self.picture=None;self.phase=if matches!(node.content,DocumentSceneContent::Image{..}){30}else{24};}
   24=>{let ink=self.inks[0];if ink.kind==0{self.phase=27;return Ok(());}let out=&mut self.pending;(||->std::fmt::Result{out.write_str("q\n")?;if ink.state!=0{write!(out,"/G{} gs ",ink.state)?;}if ink.kind==1{color(out,ink.color,false)?;out.write_str(" rg\n")}else{write!(out,"/Pattern cs /P{} scn\n",ink.pattern)}})().map_err(|_|SCALAR)?;self.reset_path();self.path_node=self.node;self.path_map=None;self.path_back=26;self.phase=25;}
   25=>{let (DocumentSceneContent::Path{segments,..}|DocumentSceneContent::Glyphs{segments,..})=&self.owners.plan.nodes[self.path_node].content else{return Err("Missing PDF outline");};let out=&mut self.pending;let map=self.path_map;let at=|point:[f64;2]|map.map_or(point,|m|place(m,point));
     if let Some(arc)=self.arc{let step=arc.sweep/self.arc_pieces as f64;let a=arc.start+self.arc_piece as f64*step;let b=a+step;let k=4.0/3.0*(step/4.0).tan();let derivative=|angle:f64|[-arc.radii[0]*angle.sin()*arc.rotation.cos()-arc.radii[1]*angle.cos()*arc.rotation.sin(),-arc.radii[0]*angle.sin()*arc.rotation.sin()+arc.radii[1]*angle.cos()*arc.rotation.cos()];let d1=derivative(a);let d2=derivative(b);self.arc_piece+=1;let end=if self.arc_piece==self.arc_pieces{self.arc_to}else{arc.point(self.arc_piece as f64/self.arc_pieces as f64)};{let[first,second,to]=[at([self.pen[0]+k*d1[0],self.pen[1]+k*d1[1]]),at([end[0]-k*d2[0],end[1]-k*d2[1]]),at(end)];write!(out,"{} {} {} {} {} {} c\n",first[0],first[1],second[0],second[1],to[0],to[1])}.map_err(|_|SCALAR)?;self.pen=end;if self.arc_piece==self.arc_pieces{self.arc=None;}return Ok(());}
     let Some(segment)=segments.get(self.part)else{self.phase=self.path_back;return Ok(());};self.part+=1;
     if !matches!(segment,PathSegment::Move{..}|PathSegment::Close)&&!self.open{{let from=at(self.pen);write!(out,"{} {} m\n",from[0],from[1]).map_err(|_|SCALAR)?;}self.start=self.pen;self.open=true;}
     match segment{PathSegment::Move{to}=>{self.pen=*to;self.start=*to;self.open=true;let to=at(*to);write!(out,"{} {} m\n",to[0],to[1])},PathSegment::Line{to}=>{self.pen=*to;let to=at(*to);write!(out,"{} {} l\n",to[0],to[1])},PathSegment::Quad{ctrl,to}=>{let a=[self.pen[0]+(ctrl[0]-self.pen[0])*2.0/3.0,self.pen[1]+(ctrl[1]-self.pen[1])*2.0/3.0];let b=[to[0]+(ctrl[0]-to[0])*2.0/3.0,to[1]+(ctrl[1]-to[1])*2.0/3.0];self.pen=*to;let(a,b,to)=(at(a),at(b),at(*to));write!(out,"{} {} {} {} {} {} c\n",a[0],a[1],b[0],b[1],to[0],to[1])},PathSegment::Cubic{ctrl1,ctrl2,to}=>{self.pen=*to;let(ctrl1,ctrl2,to)=(at(*ctrl1),at(*ctrl2),at(*to));write!(out,"{} {} {} {} {} {} c\n",ctrl1[0],ctrl1[1],ctrl2[0],ctrl2[1],to[0],to[1])},PathSegment::Arc{rx,ry,rotation,large_arc,sweep,to}=>{self.arc=arc_geometry(self.pen,[rx.abs(),ry.abs()],*rotation,*large_arc,*sweep,*to);self.arc_to=*to;if let Some(arc)=self.arc{self.arc_piece=0;self.arc_pieces=(arc.sweep.abs()/std::f64::consts::FRAC_PI_2).ceil().max(1.0)as usize;Ok(())}else{self.pen=*to;let to=at(*to);write!(out,"{} {} l\n",to[0],to[1])}},PathSegment::Close=>{if self.open{self.pen=self.start;self.open=false;out.write_str("h\n")}else{Ok(())}}}.map_err(|_|SCALAR)?;
   }
   26=>{let star=if paint(&self.owners.plan.nodes[self.node]).2=="evenodd"{"*"}else{""};if self.stroke_pass{self.pending.write_str("S\nQ\n").map_err(|_|SCALAR)?;self.phase=31;}else{write!(&mut self.pending,"f{star}\nQ\n").map_err(|_|SCALAR)?;self.phase=27;}}
   27=>{let ink=self.inks[1];if ink.kind==0{self.phase=31;return Ok(());}let stroke=paint(&self.owners.plan.nodes[self.node]).1.ok_or("Missing PDF stroke")?;let out=&mut self.pending;(||->std::fmt::Result{out.write_str("q\n")?;if ink.state!=0{write!(out,"/G{} gs ",ink.state)?;}if ink.kind==1{color(out,ink.color,false)?;out.write_str(" RG")?;}else{write!(out,"/Pattern CS /P{} SCN",ink.pattern)?;}write!(out," {} w {} J {} j",stroke.width,match stroke.cap.as_str(){"round"=>1,"square"=>2,_=>0},match stroke.join.as_str(){"round"=>1,"bevel"=>2,_=>0})?;if stroke.join.as_str()=="miter"{write!(out," {} M",stroke.miter_limit_or_default())?;}out.write_str("\n[")})().map_err(|_|SCALAR)?;self.part=0;self.phase=28;}
   28=>{let stroke=paint(&self.owners.plan.nodes[self.node]).1.ok_or("Missing PDF stroke")?;if let Some(value)=stroke.dash.as_ref().and_then(|dash|dash.get(self.part)){write!(&mut self.pending,"{value} ").map_err(|_|SCALAR)?;self.part+=1;}else{let period=2.0*stroke.dash.as_ref().map_or(0.0,|dash|dash.iter().sum::<f64>());let offset=stroke.dash_offset.filter(|_|period>0.0).map_or(0.0,|offset|offset.rem_euclid(period));writeln!(&mut self.pending,"] {offset} d").map_err(|_|SCALAR)?;self.reset_path();self.path_node=self.node;self.path_map=None;self.path_back=26;self.stroke_pass=true;self.phase=25;}}
   30=>{let DocumentSceneContent::Image{asset,width,height,crop}=&self.owners.plan.nodes[self.node].content else{return Err("drawing.export.missing-authored-image-identity");};let Some(source)=self.owners.plan.assets.get(self.search)else{return Err("drawing.export.missing-authoritative-pdf-image");};if &source.id!=asset{self.search+=1;return Ok(());}let shared=self.images[self.search][usize::from(self.luma)];let file=passed(&self.owners,self.search,self.luma);if shared==0&&self.bytes+file.map_or(source.image.samples.len()*4,|(_,page)|page.length())>self.limits.max_output_bytes{return Err(IMAGE_LIMIT);}let turn=upright(file);let object=if shared==0{let object=self.next_object;self.next_object+=if file.is_some(){1}else{2};object}else{shared};match crop{None=>write!(&mut self.pending,"q {width} 0 0 {} 0 {height} cm {turn}/X{object} Do Q\n",-height),Some([x,y,across,down])=>{let[across_all,down_all]=source.extent();let(wide,high)=(f64::from(across_all),f64::from(down_all));let(sx,sy)=(width/across,height/down);write!(&mut self.pending,"q 0 0 {width} {height} re W n {} 0 0 {} {} {} cm {turn}/X{object} Do Q\n",wide*sx,-high*sy,-x*sx,(high-y)*sy)}}.map_err(|_|SCALAR)?;if shared==0{self.images[self.search][usize::from(self.luma)]=object;self.picture=Some(Picture{asset:self.search,object,back:39,luma:self.luma});}self.phase=31;}
   31=>{self.pending.write_str("Q\n").map_err(|_|SCALAR)?;self.phase=if self.picture.is_some_and(|picture|picture.back==39){32}else{39};}
   32|34=>{let picture=self.picture.ok_or("Missing authoritative PDF image")?;let(width,height)=source(&self.owners,picture.asset)?;let alpha=self.phase==34;let dictionary=match passed(&self.owners,picture.asset,picture.luma){Some(_)=>StreamDictionary::File{asset:picture.asset},None=>StreamDictionary::Image{width,height,mask:(!alpha).then_some(picture.object+1)}};create(&mut self.owners.objects,&mut self.destination,picture.object+usize::from(alpha),Some(dictionary),if alpha{PRIVATE}else{XOBJECT});self.source_at=0;self.function_alpha=alpha;self.phase=33;}
   33 if self.picture.is_some_and(|picture|passed(&self.owners,picture.asset,picture.luma).is_some())=>{let picture=self.picture.ok_or("Missing authoritative PDF image")?;let(file,page)=passed(&self.owners,picture.asset,picture.luma).ok_or("Missing authoritative PDF image")?;let bytes=&file.file.as_ref().ok_or("Missing authoritative PDF image file")?.bytes;let count=page.read(bytes,self.source_at,&mut self.pending.bytes[..PAGE]);if count>0{self.pending.len=count;self.source_at+=count;}else if picture.back==0{self.picture=None;self.phase=22;}else{self.phase=picture.back;}}
   33=>{let picture=self.picture.ok_or("Missing authoritative PDF image")?;let(width,height)=source(&self.owners,picture.asset)?;let channels=if self.function_alpha{1}else{3};let total=width as usize*height as usize*channels;if self.source_at<total{
     let raster=if picture.asset==RASTER_ASSET{Some(self.owners.raster.as_ref().and_then(|raster|raster.result().ok()).ok_or("Missing PDF effect raster")?)}else{None};
     let count=PAGE.min(total-self.source_at);for at in 0..count{let index=self.source_at+at;let pixel=if self.function_alpha{index}else{index/3};let channel=if self.function_alpha{3}else{index%3};let sample:[u8;4]=match raster{Some(image)=>image.pixels.get(pixel*4..pixel*4+4).and_then(|sample|sample.try_into().ok()),None=>self.owners.plan.assets[picture.asset].image.samples.get(pixel).copied()}.ok_or("Missing authoritative PDF image")?;self.pending.bytes[at]=if picture.luma&&!self.function_alpha{(0.2126*f64::from(sample[0])+0.7152*f64::from(sample[1])+0.0722*f64::from(sample[2])).round()as u8}else{sample[channel]};}self.pending.len=count;self.source_at+=count;
   }else if !self.function_alpha{self.phase=34;}else if picture.back==0{self.picture=None;self.phase=22;}else{self.phase=picture.back;}}
   39=>{self.node+=1;self.part=0;self.search=0;self.phase=1;}
   _=>{}
  }
  Ok(())
 }
 /// ✨️ Carries one blurred scope to pixels: extent, raster input, the raster child, its placement and its closure, one unit per turn.
 fn effect_step(&mut self,storage:&mut Storage<'_,'_>)->WriteResult<bool>{
  let mut filtered=self.filtered.ok_or("Missing PDF effect scope")?;
  let depth=filtered.depth;
  match self.phase{
   52=>{
    let id=&self.owners.plan.nodes[filtered.first].groups[depth].id;
    if let Some(member)=self.owners.plan.nodes.get(filtered.at).filter(|node|node.groups.get(depth).is_some_and(|group|&group.id==id)){
     let shown=member.visible&&member.opacity>0.0;
     if let Some(matte)=member.groups.get(depth+1).filter(|matte|matte.id.strip_suffix("#mask")==Some(id.as_str())&&matte.blend_mode.starts_with("mask")){
      filtered.matte_present=true;
      filtered.matte_painted|=shown&&matte.opacity>0.0&&!matches!(member.content,DocumentSceneContent::Group{..});
     }
     if shown&&self.part==0{
      self.bounds_path=PaintPathCursor::default();
      let m=member.transform;
      let stroke=match &member.content{
       DocumentSceneContent::Path{stroke,..}|DocumentSceneContent::Glyphs{stroke,..}=>stroke.as_ref(),
       _=>None,
      };
      filtered.member_bounds=UNPAINTED;
      filtered.reach.fill(stroke.map_or(0.0,|stroke|stroke.width*stroke.miter_limit_or_default().max(2.0)*(m[0]*m[0]+m[1]*m[1]+m[2]*m[2]+m[3]*m[3]).sqrt()));
      let(mut effects,mut halo)=(1,0.0);
      for effect in member.groups.iter().skip(depth+1).filter_map(|group|group.effect){
       add_effect_insets(&mut filtered.reach,effect);
       halo+=spread(effect);
       effects+=1;
      }
      filtered.depth_with_effects=filtered.depth_with_effects.max(effects);
      filtered.sample_halo=filtered.sample_halo.max(halo);
     }
     match &member.content{
      DocumentSceneContent::Path{segments,..}|DocumentSceneContent::Glyphs{segments,..} if shown=>{
       if let Some(segment)=segments.get(self.part){
        self.bounds_path.extend(&mut filtered.member_bounds,member.transform,segment,0.0);
        self.part+=1;
       }else{union_expanded(&mut filtered.bounds,filtered.member_bounds,filtered.reach);filtered.at+=1;self.part=0;}
      }
      DocumentSceneContent::Image{width,height,..} if shown=>{
       for point in[[0.0,0.0],[*width,0.0],[0.0,*height],[*width,*height]]{extend_point(&mut filtered.member_bounds,member.transform,point,0.0);}
       union_expanded(&mut filtered.bounds,filtered.member_bounds,filtered.reach);
       filtered.at+=1;
      }
      _=>filtered.at+=1,
     }
    }else{
     if filtered.matte_present&&!filtered.matte_painted{self.node=filtered.at;self.filtered=None;self.phase=1;return Ok(true);}
     let(mut reach,mut bounds)=([0.0;4],UNPAINTED);
     let effect=self.owners.plan.nodes[filtered.first].groups[depth].effect.ok_or("Missing PDF effect scope")?;
     add_effect_insets(&mut reach,effect);
     union_expanded(&mut bounds,filtered.bounds,reach);
     let Some((origin,scale,width,height))=effect_raster_extent(bounds,self.limits.view_box,PDF_EFFECT_RESOLUTION,MAX_EFFECT_PIXELS,filtered.depth_with_effects,filtered.sample_halo+spread(effect))else{
      self.node=filtered.at;self.filtered=None;self.phase=1;return Ok(true);
     };
     filtered.origin=origin;
     filtered.scale=scale;
     filtered.width=width;
     filtered.height=height;
     filtered.end=filtered.at;filtered.at=filtered.first;
     let next=self.owners.plan.nodes.get(filtered.end);
     let mut kept=0;
     while kept<self.depth&&next.and_then(|node|node.groups.get(kept)).is_some_and(|group|{let scope=self.scopes[kept];self.owners.plan.nodes[scope.node].groups[scope.level].id==group.id}){kept+=1;}
     self.depth=kept;
     for level in 0..kept{self.scopes[level].node=filtered.end;self.scopes[level].level=level;}
     self.part=0;self.phase=53;
    }
   }
   53=>{
    let nodes=filtered.end-filtered.first;let assets=self.owners.plan.assets.len();
    match storage{
     Storage::Standalone=>{self.owners.raster_nodes.try_reserve_exact(nodes).map_err(|_|"PDF effect raster allocation refused")?;self.owners.raster_assets.try_reserve_exact(assets).map_err(|_|"PDF effect raster allocation refused")?;}
     Storage::Original(work,effect)=>{if !work.reserve_vec(&mut self.owners.raster_nodes,nodes,effect.actual()).map_err(|_|"PDF effect raster allocation refused")?||!work.reserve_vec(&mut self.owners.raster_assets,assets,effect.actual()).map_err(|_|"PDF effect raster allocation refused")?{return Ok(true);}}
    }
    if let Some(asset)=self.owners.plan.assets.get(self.part){self.owners.raster_assets.push(asset.clone());self.part+=1;}else{self.phase=54;}
   }
   54=>{
    if filtered.at<filtered.end{
     let k=filtered.scale;let node=&mut self.owners.plan.nodes[filtered.at];filtered.at+=1;
     if !matches!(node.content,DocumentSceneContent::Group{..}){
      let content=match &mut node.content{
       DocumentSceneContent::Path{segments,fill_rule,fill,stroke}|DocumentSceneContent::Glyphs{segments,fill_rule,fill,stroke,..}=>RasterSceneContent::Path{segments:std::mem::take(segments),fill_rule:*fill_rule,fill:fill.take(),stroke:stroke.take()},
       DocumentSceneContent::Image{asset,width,height,crop}=>RasterSceneContent::Image{asset:std::mem::take(asset),width:*width,height:*height,crop:*crop},
       _=>return Err("PDF requires resolved authored geometry"),
      };
      let mut groups=std::mem::take(&mut node.groups);
      for(level,group)in groups.iter_mut().enumerate(){if level<=depth{group.opacity=1.0;group.blend_mode.clear();group.blend_mode.push_str("normal");}if level<depth{group.effect=None;}else{group.effect=group.effect.map(|effect|scaled(effect,k));}}
      let m=node.transform;
      self.owners.raster_nodes.push(RasterSceneNode{id:std::mem::take(&mut node.id),groups,transform:[m[0]*k,m[1]*k,m[2]*k,m[3]*k,m[4]*k,m[5]*k],opacity:node.opacity,blend_mode:std::mem::take(&mut node.blend_mode),visible:node.visible,content});
     }
    }else{
     self.owners.raster=Some(RasterSceneJob::new(RasterSceneInput{width:filtered.width,height:filtered.height,origin:filtered.origin,tolerance:0.05,max_pixels:67_108_864,max_source_bytes:268_439_552,assets:std::mem::take(&mut self.owners.raster_assets),nodes:std::mem::take(&mut self.owners.raster_nodes)}));
     self.phase=55;
    }
   }
   55=>{
    let raster=self.owners.raster.as_mut().ok_or("Missing PDF effect raster")?;
    let done=match storage{
     Storage::Original(work,effect)=>raster.advance(1,work,effect).map_err(|_|"PDF effect raster refused")?.done,
     Storage::Standalone=>{
      use semio_framework_pixels::{BlockingTurns,EffectTurns};
      let authority=semio_framework_value::RetainedCloneGrant{maximum_items:1<<20,maximum_copy_bytes:1<<24,maximum_capacity_bytes:1<<30,maximum_release_bytes:1<<30,maximum_depth:4096};
      BlockingTurns::new(1).turn(authority,|effect|{let before=effect.performed_work();let mut work=RetainedWorkLedger::new(authority);let result=raster.advance(1,&mut work,effect).map(|progress|progress.done);if effect.performed_work()==before{effect.performed(1).map_err(|_|"PDF effect raster work refused")?;}result.map_err(|_|"PDF effect raster refused")}).map_err(|_|"PDF effect raster turn refused")??
     }
    };
    if done{self.phase=56;}
   }
   56=>{
    let plain=filtered.opacity==1.0&&filtered.mode=="Normal";filtered.state=if plain{DEFAULT_STATE}else{self.allocate()};
    if !plain{self.create(filtered.state,None,STATE);write!(&mut self.pending,"<< /Type /ExtGState /ca {} /CA {} /BM /{} >>",filtered.opacity,filtered.opacity,filtered.mode).map_err(|_|SCALAR)?;}
    self.phase=57;
   }
   57=>{
    let object=self.next_object;self.next_object+=2;self.destination=filtered.parent;let k=filtered.scale;let(wide,high)=(f64::from(filtered.width),f64::from(filtered.height));
    write!(&mut self.pending,"q /G{} gs {} 0 0 {} {} {} cm /X{object} Do Q\n",filtered.state,wide/k,-high/k,filtered.origin[0]/k,(filtered.origin[1]+high)/k).map_err(|_|SCALAR)?;
    self.picture=Some(Picture{asset:RASTER_ASSET,object,back:58,luma:filtered.luma});self.phase=32;
   }
   _=>{
    if let Some(mut raster)=self.owners.raster.take(){raster.cancel();let(close,_)=raster.into_retirement();self.owners.raster_close=Some(close);}
    else if let Some(close)=self.owners.raster_close.as_mut(){
     match storage{
      Storage::Original(work,effect)=>{if let semio_framework_value::RetainedWorkPoll::Complete(turn)=close.close_step(PAGE,effect){let step=turn.result.map_err(|_|"PDF effect raster close refused")?;work.consume_child(step.progress())?;}}
      Storage::Standalone=>{
       use semio_framework_pixels::{BlockingTurns,EffectTurns};
       let authority=semio_framework_value::RetainedCloneGrant{maximum_items:1<<20,maximum_copy_bytes:1<<24,maximum_capacity_bytes:1<<30,maximum_release_bytes:1<<30,maximum_depth:4096};
       BlockingTurns::new(1).turn(authority,|effect|{let before=effect.performed_work();let refused=matches!(close.close_step(PAGE,effect),semio_framework_value::RetainedWorkPoll::Complete(turn) if turn.result.is_err());if effect.performed_work()==before{effect.performed(1).map_err(|_|"PDF effect raster close refused")?;}if refused{Err("PDF effect raster close refused")}else{Ok(())}}).map_err(|_|"PDF effect raster close refused")??;
      }
     }
     if close.terminal_is_empty(){self.owners.raster_close=None;}
    }else{self.node=filtered.end;self.picture=None;self.filtered=None;self.part=0;self.phase=1;return Ok(true);}
    return Ok(true);
   }
  }
  self.filtered=Some(filtered);
  Ok(true)
 }
 /// 📄️ Writes the page tree, the shared resource dictionary, the file body and the xref table.
 fn file_step(&mut self)->WriteResult<()>{
  let[_,_,width,height]=self.limits.view_box;
  match self.phase{
   40=>{self.create(1,None,PRIVATE);self.pending.write_str("<< /Type /Catalog /Pages 2 0 R >>").map_err(|_|SCALAR)?;self.phase=41;}
   41=>{self.create(2,None,PRIVATE);self.pending.write_str("<< /Type /Pages /Count 1 /Kids [3 0 R] >>").map_err(|_|SCALAR)?;self.phase=42;}
   42=>{self.create(3,None,PRIVATE);write!(&mut self.pending,"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {width} {height}] /Group << /S /Transparency /CS /DeviceRGB >> /Resources 5 0 R /Contents 6 0 R >>").map_err(|_|SCALAR)?;self.phase=43;}
   43=>{self.create(DEFAULT_STATE,None,STATE);self.pending.write_str("<< /Type /ExtGState /ca 1 /CA 1 /BM /Normal >>").map_err(|_|SCALAR)?;self.phase=44;}
   44=>{self.create(RESOURCES,None,PRIVATE);self.pending.write_str("<< /XObject << ").map_err(|_|SCALAR)?;self.object=DEFAULT_STATE;self.resource_part=XOBJECT;self.phase=45;}
   45=>{if let Some(body)=self.owners.objects.get(self.object){if body.as_ref().is_some_and(|body|body.category==self.resource_part){let letter=match self.resource_part{XOBJECT=>'X',STATE=>'G',SHADING=>'S',_=>'P'};write!(&mut self.pending,"/{letter}{} {} 0 R ",self.object,self.object).map_err(|_|SCALAR)?;}self.object+=1;}else{self.pending.write_str(match self.resource_part{XOBJECT=>">> /ExtGState << ",STATE=>">> /Shading << ",SHADING=>">> /Pattern << ",_=>">> >>"}).map_err(|_|SCALAR)?;self.object=DEFAULT_STATE;if self.resource_part==PATTERN{self.phase=46;}else{self.resource_part+=1;}}}
   46=>{self.destination=0;self.pending.write_str("%PDF-1.4\n%\u{e2}\u{e3}\u{cf}\u{d3}\n").map_err(|_|SCALAR)?;self.object=1;self.phase=47;}
   47=>{let objects=&self.owners.objects;if self.object==objects.len(){self.object=objects.len()-1;self.phase=50;return Ok(());}let Some(body)=objects.get(self.object).ok_or("Missing PDF object")?else{self.object+=1;return Ok(());};*self.owners.offsets.get_mut(self.object).unwrap()=self.owners.output.length;self.destination=0;let out=&mut self.pending;(||->std::fmt::Result{write!(out,"{} 0 obj\n",self.object)?;if let Some(dict)=body.dict{out.write_str("<< ")?;match dict{StreamDictionary::File{asset}=>file_dictionary(&self.owners,asset,out)?,_=>dict.write(out)?}write!(out," /Length {} >>\nstream\n",body.length)?;}Ok(())})().map_err(|_|SCALAR)?;self.object_page=0;self.phase=48;}
   48=>{let body=self.owners.objects.get(self.object).and_then(Option::as_ref).ok_or("Missing PDF object")?;if let Some(page)=body.pages.get(self.object_page){self.pending.write_bytes(page).map_err(|_|SCALAR)?;self.object_page+=1;}else{write!(&mut self.pending,"{}endobj\n",if body.dict.is_some(){"\nendstream\n"}else{"\n"}).map_err(|_|SCALAR)?;self.object+=1;self.phase=47;}}
   50=>{let objects=&self.owners.objects;if self.object>0{if objects.get(self.object).ok_or("Missing PDF object")?.is_none(){*self.owners.offsets.get_mut(self.object).unwrap()=self.next_free;self.next_free=self.object;}self.object-=1;}else{self.xref=self.owners.output.length;write!(&mut self.pending,"xref\n0 {}\n{:010} 65535 f \n",objects.len(),self.next_free).map_err(|_|SCALAR)?;self.object=1;self.phase=51;}}
   51=>{write!(&mut self.pending,"trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{}\n%%EOF\n",self.owners.objects.len(),self.xref).map_err(|_|SCALAR)?;self.phase=60;}
   _=>{}
  }
  Ok(())
 }
 fn progress(&self) -> PdfWriteProgress {
    PdfWriteProgress { phase: self.stage(), nodes: self.node, bytes: self.owners.output.length, work: self.work, done: self.done() }
 }
 fn check(&self) -> WriteResult<()> {
    if self.cancelled { return Err("PDF writer cancelled"); }
    self.failure.map_or(Ok(()), Err)
 }
 fn advance_step(&mut self, storage: &mut Storage<'_, '_>) -> WriteResult<()> {
    let result = if self.work >= self.limits.max_work { Err("drawing.export.pdf-work-limit-exceeded") } else { self.step(storage) };
    match result {
        Ok(completed) => { self.work += u64::from(completed); Ok(()) }
        Err(error) => { self.failure = Some(error); Err(error) }
    }
 }
 pub fn advance(&mut self, grant: usize) -> Result<PdfWriteProgress, String> {
    if grant == 0 { return Err("Invalid PDF work grant".into()); }
    self.check()?;
    for _ in 0..grant {
        if self.done() { break; }
        self.advance_step(&mut Storage::Standalone)?;
    }
    Ok(self.progress())
 }
 /// 🎟️ Writes PDF objects under the original caller’s work and allocation grant.
 pub fn advance_original(&mut self, cx: &mut StepContext<'_>) -> Result<PdfWriteProgress, OriginalWorkFailure<DocumentSceneError>> {
    OriginalWorkFailure::qualify(cx)?;
    if cx.is_cancelled() {
        OriginalWorkFailure::fold(cx, Some(DocumentSceneError::Cancelled), Default::default(), 0)?;
    }
    while !cx.should_yield() {
        let idle = self.progress();
        let status = self.check();
        if status.is_ok() && idle.done { return Ok(idle); }
        let demand = if status.is_err() || self.work >= self.limits.max_work {
            Ok(true)
        } else {
            self.next_demand().and_then(|demand| cx.admit_work_step(demand))
        };
        if matches!(demand, Ok(false)) { cx.note_silent_gate(idle.phase, None); return Ok(idle); }
        let before = cx.fuel_remaining();
        advance_original_scene(cx, idle, |work, effect| {
            if let Err(error) = &demand { return SceneUnit { result: Err(DocumentSceneError::Refused(error.clone())), cpu: 0, semantic: 0, stop: true }; }
            if let Err(error) = status { return SceneUnit { result: Err(DocumentSceneError::literal(error)), cpu: 0, semantic: 0, stop: true }; }
            let result = self.advance_step(&mut Storage::Original(work, effect)).map_err(DocumentSceneError::literal);
            work.note_source(true);
            SceneUnit { result: result.map(|()| self.progress()), cpu: 1, semantic: 0, stop: true }
        }).result?;
        if before == cx.fuel_remaining() { break; }
    }
    Ok(self.progress())
 }
 pub fn result(&self)->Result<&Pages,String>{if self.cancelled||self.failure.is_some()||!self.done(){return Err("PDF output incomplete or cancelled".into());}Ok(&self.owners.output.pages)}
 pub fn cancel(&mut self){self.cancelled=true;}
 pub fn into_retirement(mut self)->(PdfWriteRetirement,Option<Pages>){let output=(!self.cancelled&&self.failure.is_none()&&self.done()).then(||std::mem::replace(&mut self.owners.output.pages,Pages::new()));self.cancelled=true;(PdfWriteRetirement::new(self),output)}
}

#[cfg(test)] #[path="🧪️tests/🦀️.rs"] mod tests;
