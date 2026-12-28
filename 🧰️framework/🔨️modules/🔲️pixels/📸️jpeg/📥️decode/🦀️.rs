//! 📸️ Caller-funded JPEG reconstruction owns source, coefficients, samples and private output.
use semio_framework_pixels_raster::{PagedRaster,RasterImage};
use semio_framework_value::retained_clone::RetainedCloneProgress;
#[path="🎟️entropy.rs"] mod entropy;
#[path="🌱️birth.rs"] mod birth;
#[path="🖼️reservation.rs"] mod raster_reservation;
#[path="📖️window.rs"] mod window;
#[path="🏃️batch/🦀️.rs"] mod batch;
#[path="📐️idct/🦀️.rs"] mod idct;
/// 📐️ Most pixels one JPEG may hold: 256 MiB of decoded RGBA.
pub const MAXIMUM_JPEG_PIXELS:usize=64*1024*1024;
/// 🧠️ Most coefficient, sample and raster bytes one decode may hold; 64 MP without chroma subsampling needs 1.14 GiB.
pub const MAXIMUM_JPEG_WORKING_BYTES:usize=1536*1024*1024;
use semio_framework_value::{ByteReadSource,RetainedAllocationEffect,RetirementDemand,paged::PagedBytes,retirement::controlled::ControlledRetirement,retained_clone::{RetainedCloneGrant,retained_clone_grant_admits}};

/// 📏️ Bounds a JPEG decoder admitted from its original paged source.
#[derive(Clone,Copy,Debug)]
pub struct JpegPagedLimits{pub max_pixels:usize,pub max_bytes:usize,pub max_segments:usize,pub max_working_bytes:usize}
type OriginalPages=PagedBytes<{64*1024*1024}>;
#[derive(Debug,semio_framework_value::RetireOwned)]
pub struct JpegDecodeInput {pub data:Vec<u8>,pub max_pixels:usize,pub max_bytes:usize,pub max_segments:usize,pub max_working_bytes:usize}
#[derive(Clone,Copy,Debug,PartialEq,Eq,semio_framework_value::RetireOwned)]
pub enum JpegDecodeError {Invalid(&'static str),Unsupported(&'static str),Incomplete,Cancelled,WorkLimit}
impl std::fmt::Display for JpegDecodeError {fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{match self{Self::Invalid(message)|Self::Unsupported(message)=>f.write_str(message),Self::Incomplete=>f.write_str("JPEG decode incomplete"),Self::Cancelled=>f.write_str("JPEG decode cancelled"),Self::WorkLimit=>f.write_str("JPEG decode exceeds its original work authority")}}}
impl std::error::Error for JpegDecodeError {}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct JpegDecodeProgress {pub phase:&'static str,pub bytes:usize,pub total_bytes:usize,pub blocks:usize,pub pixels:usize,pub total_pixels:usize,pub work:u64,pub done:bool}
const ZIGZAG:[usize;64]=[0,1,8,16,9,2,3,10,17,24,32,25,18,11,4,5,12,19,26,33,40,48,41,34,27,20,13,6,7,14,21,28,35,42,49,56,57,50,43,36,29,22,15,23,30,37,44,51,58,59,52,45,38,31,39,46,53,60,61,54,47,55,62,63];
fn invalid(message:&'static str)->JpegDecodeError{JpegDecodeError::Invalid(message)}
#[derive(semio_framework_value::RetireOwned)]
struct Component {pub id:u8,pub h:usize,v:usize,quant:usize,cols:usize,rows:usize,actual_cols:usize,actual_rows:usize,coefficients:Vec<[i32;64]>,samples:Vec<u8>,predictor:i32,bands:[i8;64],window:usize,held:usize,base:usize}
impl Default for Component {fn default()->Self{Self{id:0,h:0,v:0,quant:0,cols:0,rows:0,actual_cols:0,actual_rows:0,coefficients:Vec::new(),samples:Vec::new(),predictor:0,bands:[-1;64],window:0,held:0,base:0}}}
#[derive(semio_framework_value::RetireOwned)]
struct Huffman {symbols:Vec<u8>,minimum:[i32;17],maximum:[i32;17],offset:[usize;17],valid:bool}
impl Default for Huffman {fn default()->Self{Self{symbols:Vec::new(),minimum:[0;17],maximum:[-1;17],offset:[0;17],valid:false}}}
/// 🧾️ Every work transition quotes independent copy/capacity/depth before changing original custody.
#[derive(semio_framework_value::RetireOwned)]
pub struct JpegDecodeJob {
 #[doc(hidden)] pub input:JpegDecodeInput,paged_source:Option<OriginalPages>,source_depth:usize,source_work:u64,signature_at:usize,cache:[u8;32],cache_start:usize,cache_len:usize,paged_output:Option<PagedRaster>,raster_selection:Option<semio_framework_value::PagedListReservationSelection>,#[doc(hidden)] pub phase:&'static str,#[doc(hidden)] pub at:usize,consumed:usize,#[doc(hidden)] pub work:u64,blocks:usize,#[doc(hidden)] pub pixels:usize,segments:usize,#[doc(hidden)] pub width:usize,#[doc(hidden)] pub height:usize,progressive:bool,framed:bool,scanned:bool,cancelled:bool,failure:Option<JpegDecodeError>,
 last_items:usize,last_copy:usize,last_capacity:usize,entropy_cursor:Option<entropy::EntropyCursor>,entropy_turn_work:u64,marker:u8,end:usize,table:Option<usize>,table_at:usize,table_count:usize,table_symbols:usize,table_code:i32,precision:u8,quant:Vec<[u16;64]>,quant_valid:[bool;4],huffman:Vec<Huffman>,components:Vec<Component>,birth_at:u8,birth_index:usize,component_count:usize,hmax:usize,vmax:usize,mcus_x:usize,mcus_y:usize,allocate_at:usize,initialize_at:usize,working_bytes:usize,#[doc(hidden)] pub image:RasterImage,
 scan:[usize;4],scan_count:usize,scan_validation_component:usize,scan_validation_band:usize,dc:[usize;4],ac:[usize;4],spectral_start:usize,spectral_end:usize,successive_high:u8,successive_low:u8,unit:usize,scan_component:usize,sub_block:usize,units:usize,bits:u8,bit_count:u8,eob_run:usize,restart_interval:usize,restart_index:u8,restart_units:usize,transform_component:usize,transform_block:usize,transform_stage:u8,transform_at:usize,points:usize,adobe:i8,jfif:bool,natural:Vec<f64>,temporary:Vec<f64>,streaming:bool,band:usize,band_requested:bool,band_released:bool
}
impl JpegDecodeJob {
 /// 🌊️ Requests one funded sequential output band before decoding begins.
 pub fn banded(&mut self)->Result<(),JpegDecodeError>{
  self.check()?;
  if self.work!=0||self.paged_output.is_some()||self.band_requested{return Err(invalid("JPEG band mode must be selected before decoding"))}
  self.band_requested=true;Ok(())
 }
 /// 🖼️ Borrows the current completed band until it is resumed.
 pub fn band(&self)->Option<(usize,&[u8])>{
  if self.check().is_err()||!self.band_ready(){return None}
  let top=self.band_top();let length=(self.pixel_limit()-top*self.output_width())*4;
  Some((top,&self.image.pixels[..length]))
 }
 /// ▶️ Releases a completed band for reuse.
 pub fn resume(&mut self)->Result<(),JpegDecodeError>{
  self.check()?;if !self.band_ready(){return Err(invalid("JPEG has no completed band"))}
  self.band_released=true;Ok(())
 }
 fn band_top(&self)->usize{self.band*if self.scan_count==1{self.points}else{self.vmax*self.points}}
 fn band_ready(&self)->bool{self.band_requested&&!self.band_released&&self.streaming&&self.band!=usize::MAX&&self.phase=="pixels"&&self.pixels==self.pixel_limit()}
 fn output_buffer_bytes(&self)->usize{if self.band_requested{self.output_width()*self.output_height().min(self.vmax*self.points)*4}else{self.output_pixels()*4}}
 pub fn new(input:JpegDecodeInput)->Result<Self,(JpegDecodeError,JpegDecodeInput)>{
  if !(1..=MAXIMUM_JPEG_PIXELS).contains(&input.max_pixels)||!(4..=67108864).contains(&input.max_bytes)||!(1..=65536).contains(&input.max_segments)||!(256..=MAXIMUM_JPEG_WORKING_BYTES).contains(&input.max_working_bytes)||input.data.len()<4||input.data.len()>input.max_bytes||input.data[..2]!=[255,216]{return Err((invalid("Invalid JPEG input contract"),input));}
  Ok(Self::from_validated(input,None))
 }
 fn from_validated(input:JpegDecodeInput,paged_source:Option<OriginalPages>)->Self{
  Self{input,paged_output:paged_source.as_ref().map(|_|PagedRaster::default()),raster_selection:None,paged_source,source_depth:1,source_work:1,signature_at:0,cache:[0;32],cache_start:0,cache_len:0,phase:"birth",at:2,consumed:2,work:0,blocks:0,pixels:0,segments:0,width:0,height:0,progressive:false,framed:false,scanned:false,cancelled:false,failure:None,last_items:0,last_copy:0,last_capacity:0,entropy_cursor:None,entropy_turn_work:0,marker:0,end:0,table:None,table_at:0,table_count:0,table_symbols:0,table_code:0,precision:0,quant:Vec::new(),quant_valid:[false;4],huffman:Vec::new(),components:Vec::new(),birth_at:0,birth_index:0,component_count:0,hmax:1,vmax:1,mcus_x:0,mcus_y:0,allocate_at:0,initialize_at:0,working_bytes:0,image:RasterImage::default(),scan:[0;4],scan_count:0,scan_validation_component:0,scan_validation_band:0,dc:[0;4],ac:[0;4],spectral_start:0,spectral_end:63,successive_high:0,successive_low:0,unit:0,scan_component:0,sub_block:0,units:0,bits:0,bit_count:0,eob_run:0,restart_interval:0,restart_index:0,restart_units:0,transform_component:0,transform_block:0,transform_stage:0,transform_at:0,points:8,adobe:-1,jfif:false,natural:Vec::new(),temporary:Vec::new(),streaming:false,band:0,band_requested:false,band_released:false}
 }
 /// 📏️ Quotes the movement of the original encoded pages and decoder owner.
 pub fn paged_birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:std::mem::size_of::<Option<Self>>()+std::mem::size_of::<Option<OriginalPages>>(),depth:1,..Default::default()}}
 /// 📥️ Moves the original page owner only after validation and funded admission.
 pub fn admit_paged(source:&mut ControlledRetirement<OriginalPages>,limits:JpegPagedLimits,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(Self,RetainedCloneProgress)>,JpegDecodeError>{
  let demand=Self::paged_birth_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units().map_err(|_|JpegDecodeError::WorkLimit)?<64{return Ok(None)}
  if !source.original_is_untouched(){return Err(invalid("JPEG source is no longer available for transfer"))}let pages=source.original().ok_or(JpegDecodeError::Incomplete)?;let len=pages.byte_len();
  if !(1..=MAXIMUM_JPEG_PIXELS).contains(&limits.max_pixels)||!(4..=67108864).contains(&limits.max_bytes)||!(1..=65536).contains(&limits.max_segments)||!(256..=MAXIMUM_JPEG_WORKING_BYTES).contains(&limits.max_working_bytes)||len<4||len>limits.max_bytes{return Err(invalid("Invalid JPEG input contract"))}
  let depth=pages.byte_read_depth(0).map_err(|_|invalid("JPEG source depth refused"))?;let work=pages.retained_bytes().get_source_work_demand(len-1).map_err(|_|invalid("JPEG source work refused"))?;if effect.grant().maximum_depth<depth{return Ok(None)}
  if !effect.performed(64).map_err(|_|JpegDecodeError::WorkLimit)?{return Ok(None)}let pages=source.take_original().ok_or(JpegDecodeError::Incomplete)?;let input=JpegDecodeInput{data:Vec::new(),max_pixels:limits.max_pixels,max_bytes:limits.max_bytes,max_segments:limits.max_segments,max_working_bytes:limits.max_working_bytes};let mut job=Self::from_validated(input,Some(pages));job.phase="signature";job.at=0;job.consumed=0;job.source_depth=depth;job.source_work=work;
  Ok(Some((job,RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})))

 }
 fn signature_step(&mut self)->Result<(),JpegDecodeError>{let expected=[255,216];let value=self.paged_source.as_ref().and_then(|source|source.byte_at(self.signature_at)).ok_or_else(||invalid("Truncated JPEG signature"))?;if value!=expected[self.signature_at]{return Err(invalid("Invalid JPEG input contract"))}self.signature_at+=1;self.at=self.signature_at;self.consumed=self.at;if self.signature_at==2{self.phase="birth"}Ok(())}
 fn source_len(&self)->usize{self.paged_source.as_ref().map_or(self.input.data.len(),ByteReadSource::byte_len)}
 fn source_byte(&self,at:usize)->Option<u8>{if self.paged_source.is_some(){at.checked_sub(self.cache_start).filter(|index|*index<self.cache_len).map(|index|self.cache[index])}else{self.input.data.get(at).copied()}}
 pub fn source(&self)->&[u8]{assert!(self.paged_source.is_none(),"paged JPEG requires paged source access");&self.input.data}
 /// 🔍️ Decodes at 1, 1/2, 1/4 or 1/8 of the stored size by transforming each block to fewer
 /// points; refused once samples exist. The result is `ceil(width / denominator)` wide.
 pub fn reduce(&mut self,denominator:usize)->Result<(),JpegDecodeError>{if !matches!(denominator,1|2|4|8)||!matches!(self.phase,"signature"|"birth"|"markers"|"skip"|"tables"){return Err(invalid("Invalid JPEG reduction"))}self.points=8/denominator;Ok(())}
 fn output_width(&self)->usize{(self.width*self.points).div_ceil(8)}
 fn output_height(&self)->usize{(self.height*self.points).div_ceil(8)}
 fn output_pixels(&self)->usize{self.output_width()*self.output_height()}
 pub fn progress(&self)->JpegDecodeProgress{JpegDecodeProgress{phase:self.phase,bytes:self.consumed,total_bytes:self.source_len(),blocks:self.blocks,pixels:self.pixels,total_pixels:self.output_pixels(),work:self.work,done:self.phase=="complete"}}
 fn pending_paged_output_allocation(&self)->bool{self.phase=="pixels"&&self.pixels<self.output_pixels()&&self.paged_output.as_ref().is_some_and(|output|!output.samples.has_reserved_slot())}
 pub fn next_copy_byte_demand(&self)->usize{if self.pending_source_window(){return 32}if self.pending_paged_output_allocation(){return self.raster_reservation_demand().0.copy_bytes}if self.phase=="pixels"&&self.pixels<self.output_pixels(){if let Some(output)=self.paged_output.as_ref(){return output.samples.push_reserved_source_demand().map(|d|d.copy_bytes).unwrap_or(usize::MAX)}}match self.phase{"complete"|"transferred"=>0,"birth"=>self.birth_copy_demand(),"allocate"=>size_of::<Vec<u8>>(),"initialize"=>{if self.initialize_at<self.component_count*2{let c=&self.components[self.initialize_at/2];if self.initialize_at%2==0{256}else{64.min(c.held*self.points*self.points-c.samples.len())}}else if self.paged_output.is_some(){0}else{256.min(self.output_buffer_bytes()-self.image.pixels.len())}},"entropy"=>256,"transform"=>64,"pixels"=>4,_=>32}}
 pub fn next_capacity_byte_demand(&self)->usize{if self.pending_source_window(){return 0}if self.pending_paged_output_allocation(){return self.raster_reservation_demand().0.capacity_bytes}if self.phase=="birth"{return self.birth_capacity_demand()}if self.phase!="allocate"{return 0;}if self.allocate_at<self.component_count*2{let c=&self.components[self.allocate_at/2];c.held*if self.allocate_at%2==0{256}else{self.points*self.points}}else if self.paged_output.is_some(){0}else{self.output_buffer_bytes()}}
 pub fn next_release_byte_demand(&self)->usize{0}
 pub fn next_depth_demand(&self)->usize{if self.pending_source_window(){return self.source_depth}if self.pending_paged_output_allocation(){return self.raster_reservation_demand().0.depth}if self.phase=="pixels"&&self.pixels<self.output_pixels(){if let Some(output)=self.paged_output.as_ref(){return output.samples.push_reserved_source_demand().map(|d|d.depth).unwrap_or(usize::MAX)}}if self.phase=="signature"{return self.source_depth}usize::from(self.phase!="complete"&&self.phase!="transferred")}
 fn check(&self)->Result<(),JpegDecodeError>{if self.cancelled{Err(JpegDecodeError::Cancelled)}else if let Some(error)=self.failure{Err(error)}else{Ok(())}}
 /// 🧾️ Reports the physical allocation and conservative copy receipt of the latest turn, including refusals.
 pub fn last_turn_progress(&self)->RetainedCloneProgress{RetainedCloneProgress{copied_items:self.last_items,copied_bytes:self.last_copy,retained_capacity_bytes:self.last_capacity,..Default::default()}}
 fn retained_capacity_bytes(&self)->usize{self.components.capacity()*size_of::<Component>()+self.quant.capacity()*size_of::<[u16;64]>()+self.huffman.capacity()*size_of::<Huffman>()+self.huffman.iter().map(|h|h.symbols.capacity()).sum::<usize>()+self.natural.capacity()*size_of::<f64>()+self.temporary.capacity()*size_of::<f64>()+self.components.iter().map(|component|component.coefficients.capacity()*size_of::<[i32;64]>()+component.samples.capacity()).sum::<usize>()+self.image.pixels.capacity()}
 /// ⛽️ Quotes the next indivisible decoder action before it touches the retained original.
 pub fn next_work_unit_demand(&self)->u64{
  if self.pending_source_window(){return self.source_work.saturating_add(32)}
  if self.pending_paged_output_allocation(){return self.raster_reservation_demand().1}
  let remaining=self.source_len().saturating_sub(self.at);match self.phase{
   "birth"=>self.birth_work_demand(),
   "signature"=>self.source_work.saturating_add(1),
   "markers"=>32,
   "skip"=>self.end.saturating_sub(self.at).min(32).max(1) as u64,
   "tables"=>remaining.min(2).max(1)as u64,
   "entropy"=>64,
   "initialize"=>{if self.initialize_at<self.component_count*2{let c=&self.components[self.initialize_at/2];if self.initialize_at%2==0{1}else{(c.held*self.points*self.points-c.samples.len()).min(64).max(1)as u64}}else if self.paged_output.is_some(){1}else{(self.output_buffer_bytes()-self.image.pixels.len()).min(256).max(1)as u64}},
   "transform"=>if self.transform_component==self.component_count||self.transform_stage==0{1}else{self.points as u64},"pixels" if self.pixels<self.pixel_limit()=>self.paged_output.as_ref().map_or(1,|output|output.samples.push_reserved_source_work_demand().unwrap_or(u64::MAX).saturating_add(1)),_=>1
  }
 }
 /// ⛽️ Checks the bound before each action and records its actual work on the original receipt.
 pub fn advance(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<(JpegDecodeProgress,RetainedCloneProgress),JpegDecodeError>{self.advance_while(effect,&mut||true)}
 /// ⏱️ Advances while the grant lasts and `continue_work` holds, asked between actions; a turn always performs one.
 pub fn advance_while(&mut self,effect:&mut RetainedAllocationEffect<'_>,continue_work:&mut dyn FnMut()->bool)->Result<(JpegDecodeProgress,RetainedCloneProgress),JpegDecodeError>{
  let free=std::cell::Cell::new(true);let continue_work=&mut||free.replace(false)||continue_work();
  self.last_items=0;self.last_copy=0;self.last_capacity=0;self.check()?;let grant=effect.grant();
  while self.last_items<grant.maximum_items{
   if matches!(self.phase,"complete"|"transferred")||self.band_ready()||self.last_items!=0&&!continue_work(){break;}
   if grant.maximum_depth>=self.next_depth_demand(){let left=batch::Left{items:grant.maximum_items-self.last_items,copy_bytes:grant.maximum_copy_bytes.saturating_sub(self.last_copy),work:effect.remaining_work_units().unwrap_or(0)};let done=self.batch(left,continue_work);if done.items>0{self.last_items+=done.items;self.last_copy+=done.copy_bytes;self.work+=done.work;if let Err(error)=Self::record(effect,done.work){self.failure=Some(error);return Err(error);}if let Some(error)=done.failure{self.failure=Some(error);return Err(error);}continue;}}let copy=self.next_copy_byte_demand();let capacity=self.next_capacity_byte_demand();let work=self.next_work_unit_demand();
   if grant.maximum_depth<self.next_depth_demand()||copy>grant.maximum_copy_bytes.saturating_sub(self.last_copy)||capacity>grant.maximum_capacity_bytes.saturating_sub(self.last_capacity){break;}
   if effect.remaining_work_units().unwrap_or(0)<work{break;}
   if self.pending_source_window(){if let Err(error)=self.source_window_turn(effect){self.failure=Some(error);return Err(error)}return Ok((self.progress(),self.last_turn_progress()))}
   if self.pending_paged_output_allocation(){if effect.actual().is_some(){break}if let Err(error)=self.reserve_raster_turn(effect){self.failure=Some(error);return Err(error)}return Ok((self.progress(),self.last_turn_progress()))}
   if capacity>0&&effect.actual().is_some(){break}let before=self.retained_capacity_bytes();let at=self.at;let result=self.step();let actual=self.retained_capacity_bytes().saturating_sub(before);
   free.set(false);self.last_items+=1;self.last_copy+=copy;self.last_capacity+=actual;if capacity>0||actual>0{*effect.actual()=Some(self.last_capacity);}
   let performed=match result{Ok(units)=>units,Err(_) if self.phase=="entropy"=>self.entropy_turn_work.saturating_add(1),Err(_) if self.phase=="signature"=>self.source_work.saturating_add(1),Err(_)=>self.read_since(at)};self.work+=performed;
   if let Err(error)=Self::record(effect,performed){self.failure=Some(error);return Err(error);}
   if performed>work||self.last_capacity>grant.maximum_capacity_bytes{let error=invalid("JPEG action exceeded its original grant");self.failure=Some(error);return Err(error);}
   if let Err(error)=result{self.failure=Some(error);return Err(error);}
  }
  Ok((self.progress(),self.last_turn_progress()))
 }
 pub fn cancel(&mut self){self.cancelled=true;}
 pub fn result(&self)->Result<&RasterImage,JpegDecodeError>{self.check()?;if self.band_requested{return Err(invalid("JPEG band mode has no whole-picture result"))}if self.paged_output.is_some(){return Err(invalid("JPEG paged output requires its paged handoff"))}if self.phase!="complete"{return Err(JpegDecodeError::Incomplete);}Ok(&self.image)}
 pub fn take_result(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(RasterImage,RetainedCloneProgress)>,JpegDecodeError>{let grant=effect.grant();self.result()?;if grant.maximum_items<1||grant.maximum_copy_bytes<size_of::<RasterImage>()||grant.maximum_depth<1{return Ok(None);}Self::record(effect,1)?;self.work+=1;let image=std::mem::take(&mut self.image);self.phase="transferred";Ok(Some((image,RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<RasterImage>(),..Default::default()})))}
 /// 📤️ Donates the actual paged raster after its final funded decode turn.
 pub fn take_paged_result(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(PagedRaster,RetainedCloneProgress)>,JpegDecodeError>{self.check()?;if self.phase!="complete"{return Err(JpegDecodeError::Incomplete)}let grant=effect.grant();if grant.maximum_items<1||grant.maximum_copy_bytes<size_of::<PagedRaster>()||grant.maximum_depth<1{return Ok(None)}Self::record(effect,1)?;let output=self.paged_output.take().ok_or_else(||invalid("JPEG paged output is absent"))?;self.work+=1;self.phase="transferred";Ok(Some((output,RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<PagedRaster>(),..Default::default()})))}
 fn byte(&mut self)->Result<u8,JpegDecodeError>{if self.phase=="entropy"{self.entropy_turn_work=self.entropy_turn_work.saturating_add(1);}let value=self.source_byte(self.at).ok_or_else(||invalid("Truncated JPEG source"))?;self.at+=1;self.consumed=self.consumed.max(self.at);Ok(value)}
 fn u16(&mut self)->Result<usize,JpegDecodeError>{Ok(usize::from(self.byte()?)*256+usize::from(self.byte()?))}
 /// ⛽️ Records performed work; only an exhausted authority is a work limit, any other receipt fault stays its own refusal.
 fn record(effect:&mut RetainedAllocationEffect<'_>,work:u64)->Result<(),JpegDecodeError>{match effect.performed(work){Ok(true)=>Ok(()),Ok(false)=>Err(JpegDecodeError::WorkLimit),Err(error)=>Err(if matches!(error.kind,semio_framework_value::ValueRefusalKind::WorkLimit){JpegDecodeError::WorkLimit}else{invalid("JPEG work could not be recorded")})}}
 /// ⛽️ One action and the work it truly did: source bytes consumed, samples or elements produced, pixels converted.
 fn step(&mut self)->Result<u64,JpegDecodeError>{let at=self.at;match self.phase{"signature"=>{let work=self.source_work.saturating_add(1);self.signature_step().map(|_|work)},"birth"=>self.birth_step(),"scan-validation"=>self.scan_validation_step().map(|_|1),"markers"=>self.marker_step().map(|_|self.read_since(at).max(16)),"skip"=>{self.at=(self.at+32).min(self.end);self.consumed=self.consumed.max(self.at);if self.at==self.end{self.phase="markers"}Ok(self.read_since(at))},"tables"=>self.table_step().map(|_|self.read_since(at)),"allocate"=>self.allocate_step().map(|_|1),"initialize"=>Ok(self.initialize_step()),"entropy"=>{self.entropy_turn_work=0;self.entropy_cursor_step().map(|_|self.entropy_turn_work.saturating_add(1))},"transform"=>self.transform_step(),"pixels"=>{let work=self.next_work_unit_demand();self.pixel_step().map(|_|work)},_=>Err(invalid("Invalid JPEG phase"))}}
 fn read_since(&self,at:usize)->u64{self.at.saturating_sub(at).max(1)as u64}
 fn marker_step(&mut self)->Result<(),JpegDecodeError>{
  if self.byte()?!=255{return Err(invalid("JPEG marker prefix missing"));}let marker=self.byte()?;if marker==255{self.at-=1;return Ok(());}
  if marker==217{if !self.framed||!self.scanned||self.at!=self.source_len(){return Err(invalid("Invalid JPEG end marker"));}if self.streaming{self.band=usize::MAX;self.phase="pixels";}else{self.phase="transform";}return Ok(());}
  if matches!(marker,0|208..=216){return Err(invalid("Unexpected JPEG marker"));}self.segments+=1;if self.segments>self.input.max_segments{return Err(invalid("JPEG segment limit exceeded"));}let length=self.u16()?;if length<2||self.at+length-2>self.source_len(){return Err(invalid("Invalid JPEG segment extent"));}self.marker=marker;self.end=self.at+length-2;
  match marker {219|196=>{self.table=None;self.phase="tables";},192|194=>{self.frame(marker)?;self.at=self.end;},218=>self.start_scan()?,221=>{if length!=4{return Err(invalid("Invalid JPEG restart interval"));}self.restart_interval=self.u16()?;},224..=239|254=>{if marker==224&&length>=16&&(0..5).all(|i|self.source_byte(self.at+i)==Some(b"JFIF\0"[i])){self.jfif=true;}if marker==238&&length>=14&&(0..5).all(|i|self.source_byte(self.at+i)==Some(b"Adobe"[i])){self.adobe=self.source_byte(self.at+11).ok_or_else(||invalid("Truncated JPEG Adobe marker"))? as i8;}self.phase="skip";},_=>return Err(JpegDecodeError::Unsupported("Unsupported JPEG coding process"))}Ok(())
 }
 fn frame(&mut self,marker:u8)->Result<(),JpegDecodeError>{
  if self.framed||self.end-self.at<6{return Err(invalid("Duplicate or truncated JPEG frame"));}let precision=self.byte()?;self.height=self.u16()?;self.width=self.u16()?;let count=usize::from(self.byte()?);if precision!=8||self.width==0||self.height==0||!matches!(count,1|3)||self.end-self.at!=count*3{return Err(JpegDecodeError::Unsupported("Unsupported JPEG frame"));}if self.width*self.height>self.input.max_pixels{return Err(invalid("JPEG pixel limit exceeded"));}self.progressive=marker==194;
  for index in 0..count{let id=self.byte()?;let sampling=self.byte()?;let quant=usize::from(self.byte()?);let h=usize::from(sampling>>4);let v=usize::from(sampling&15);if !(1..=4).contains(&h)||!(1..=4).contains(&v)||quant>3||self.components[..index].iter().any(|c|c.id==id){return Err(invalid("Invalid JPEG frame component"));}self.hmax=self.hmax.max(h);self.vmax=self.vmax.max(v);let c=&mut self.components[index];c.id=id;c.h=h;c.v=v;c.quant=quant;}
  self.component_count=count;self.mcus_x=self.width.div_ceil(self.hmax*8);self.mcus_y=self.height.div_ceil(self.vmax*8);
  for c in &mut self.components[..count]{if self.hmax%c.h!=0||self.vmax%c.v!=0{return Err(JpegDecodeError::Unsupported("Unsupported JPEG sampling ratio"));}c.cols=self.mcus_x*c.h;c.rows=self.mcus_y*c.v;c.actual_cols=(self.width*c.h).div_ceil(self.hmax*8);c.actual_rows=(self.height*c.v).div_ceil(self.vmax*8);self.working_bytes+=c.cols*if self.band_requested&&marker!=194{c.v}else{c.rows}*64*5;}self.working_bytes+=if self.band_requested{self.output_buffer_bytes()}else{self.width*self.height*4};if self.working_bytes>self.input.max_working_bytes{return Err(invalid("JPEG working storage limit exceeded"));}self.framed=true;Ok(())
 }
 fn table_step(&mut self)->Result<(),JpegDecodeError>{
  if self.at==self.end&&self.table.is_none(){self.phase="markers";return Ok(());}if self.at>=self.end{return Err(invalid("Truncated JPEG table"));}
  let Some(table)=self.table else{let info=self.byte()?;let id=usize::from(info&15);self.precision=info>>4;if id>3||self.precision>1{return Err(invalid("Invalid JPEG table selector"));}let id=if self.marker==196{id+usize::from(self.precision)*4}else{id};self.table=Some(id);self.table_at=0;self.table_count=0;self.table_symbols=0;self.table_code=0;if self.marker==196{self.huffman[id].valid=false;self.huffman[id].maximum=[-1;17];}return Ok(());};
  if self.marker==219{let value=if self.precision==0{usize::from(self.byte()?)}else{self.u16()?};if value==0||self.at>self.end{return Err(invalid("Invalid JPEG quantization value"));}self.quant[table][self.table_at]=value as u16;self.table_at+=1;if self.table_at==64{self.quant_valid[table]=true;self.table=None;}return Ok(());}
  if self.table_at<16{let count=i32::from(self.byte()?);let len=self.table_at+1;let h=&mut self.huffman[table];h.minimum[len]=self.table_code;h.maximum[len]=if count==0{-1}else{self.table_code+count-1};h.offset[len]=self.table_symbols;self.table_symbols+=count as usize;if self.table_symbols>256||self.table_code+count>1<<len{return Err(invalid("Oversubscribed JPEG Huffman table"));}self.table_code=(self.table_code+count)*2;self.table_at+=1;return Ok(());}
  if self.table_count<self.table_symbols{let value=self.byte()?;self.huffman[table].symbols[self.table_count]=value;self.table_count+=1;if self.table_count==self.table_symbols{self.huffman[table].valid=true;self.table=None;}return Ok(());}Err(invalid("Empty JPEG Huffman table"))
 }
 fn start_scan(&mut self)->Result<(),JpegDecodeError>{
  if self.band_requested&&self.scanned{return Err(JpegDecodeError::Unsupported("JPEG band mode requires a single sequential scan"))}
  if !self.framed||self.end-self.at<4{return Err(invalid("JPEG scan before frame"));}let count=usize::from(self.byte()?);if count==0||count>self.component_count||self.end-self.at!=count*2+3{return Err(invalid("Invalid JPEG scan components"));}
  for index in 0..count{let id=self.byte()?;let tables=self.byte()?;let component=self.components[..self.component_count].iter().position(|c|c.id==id).ok_or_else(||invalid("Invalid JPEG scan selector"))?;if self.scan[..index].contains(&component)||tables>>4>3||tables&15>3{return Err(invalid("Invalid JPEG scan selector"));}self.scan[index]=component;self.dc[component]=usize::from(tables>>4);self.ac[component]=usize::from(tables&15);}
  self.scan_count=count;self.spectral_start=usize::from(self.byte()?);self.spectral_end=usize::from(self.byte()?);let approximation=self.byte()?;self.successive_high=approximation>>4;self.successive_low=approximation&15;
  if self.progressive{if self.spectral_start>self.spectral_end||self.spectral_end>63||self.spectral_start==0&&self.spectral_end!=0||self.spectral_start!=0&&count!=1||self.successive_low>13||self.successive_high>13||self.successive_high!=0&&self.successive_high!=self.successive_low+1{return Err(invalid("Invalid progressive JPEG scan"));}}else if self.spectral_start!=0||self.spectral_end!=63||approximation!=0{return Err(invalid("Invalid sequential JPEG scan"));}
  self.scan_validation_component=0;self.scan_validation_band=self.spectral_start;self.phase="scan-validation";Ok(())
 }
 fn scan_validation_step(&mut self)->Result<(),JpegDecodeError>{
  if self.scan_validation_component==self.scan_count{self.unit=0;self.scan_component=0;self.sub_block=0;self.entropy_cursor=None;self.eob_run=0;self.bits=0;self.bit_count=0;self.restart_units=0;self.restart_index=0;let first=&self.components[self.scan[0]];self.units=if self.scan_count==1{first.actual_cols*first.actual_rows}else{self.mcus_x*self.mcus_y};self.scanned=true;if self.image.width==0{self.hold_planes()?;}self.phase=if self.image.width==0{"allocate"}else{"entropy"};return Ok(())}
  let index=self.scan[self.scan_validation_component];let c=&mut self.components[index];if !self.quant_valid[c.quant]{return Err(invalid("Missing JPEG quantization table"))}let band=self.scan_validation_band;if c.bands[band]!=if self.successive_high==0{-1}else{self.successive_high as i8}{return Err(invalid("Invalid JPEG coefficient scan order"))}c.bands[band]=self.successive_low as i8;if band==self.spectral_end{c.predictor=0;self.scan_validation_component+=1;self.scan_validation_band=self.spectral_start}else{self.scan_validation_band+=1}Ok(())

 }
 fn allocate_step(&mut self)->Result<(),JpegDecodeError>{
  if self.allocate_at<self.component_count*2{let c=&mut self.components[self.allocate_at/2];if self.allocate_at%2==0{c.coefficients.try_reserve_exact(c.held).map_err(|_|invalid("JPEG coefficient allocation refused"))?;}else{c.samples.try_reserve_exact(c.held*self.points*self.points).map_err(|_|invalid("JPEG sample allocation refused"))?;}self.allocate_at+=1;return Ok(());}
  let(width,height,bytes)=(self.output_width()as u32,self.output_height()as u32,self.output_buffer_bytes());self.image.width=width;self.image.height=height;if let Some(output)=self.paged_output.as_mut(){output.width=width;output.height=height;}else{self.image.pixels.try_reserve_exact(bytes).map_err(|_|invalid("JPEG output allocation refused"))?;}self.phase="initialize";Ok(())
 }
 fn initialize_step(&mut self)->u64{
  let(points,bytes)=(self.points,self.output_buffer_bytes());
  if self.initialize_at<self.component_count*2{let c=&mut self.components[self.initialize_at/2];if self.initialize_at%2==0{if c.coefficients.len()<c.held{c.coefficients.push([0;64]);return 1;}}else if c.samples.len()<c.held*points*points{let before=c.samples.len();c.samples.resize((before+64).min(c.held*points*points),0);return(c.samples.len()-before)as u64;}self.initialize_at+=1;return 1;}
  if self.paged_output.is_none()&&self.image.pixels.len()<bytes{let before=self.image.pixels.len();self.image.pixels.resize((before+256).min(bytes),0);return(self.image.pixels.len()-before)as u64;}self.phase="entropy";1
 }
 fn read_bit(&mut self)->Result<i32,JpegDecodeError>{self.entropy_turn_work=self.entropy_turn_work.saturating_add(1);if self.bit_count==0{self.load_bits()?;}self.bit_count-=1;Ok(i32::from(self.bits>>self.bit_count&1))}
 fn load_bits(&mut self)->Result<(),JpegDecodeError>{self.bits=self.byte()?;if self.bits==255&&self.byte()?!=0{return Err(invalid("Unexpected JPEG entropy marker"));}self.bit_count=8;Ok(())}
 /// 🔢️ Takes `count` bits a byte at a time, charging one work unit per bit like [`Self::read_bit`].
 fn read_bits(&mut self,mut count:u8)->Result<i32,JpegDecodeError>{let mut value=0;while count>0{if self.bit_count==0{if let Err(error)=self.load_bits(){self.entropy_turn_work=self.entropy_turn_work.saturating_add(1);return Err(error)}}let take=count.min(self.bit_count);self.bit_count-=take;value=value<<take|i32::from(self.bits>>self.bit_count)&((1<<take)-1);self.entropy_turn_work=self.entropy_turn_work.saturating_add(u64::from(take));count-=take;}Ok(value)}
 /// 👀️ The length and symbol of the next code, looked up without consuming; `None` near a marker,
 /// the end of the readable window or an invalid code.
 fn peek_symbol(&self,table:usize)->Option<(u8,u8)>{let mut window=u32::from(self.bits)&((1<<self.bit_count)-1);let mut available=u32::from(self.bit_count);let mut at=self.at;while available<16{let Some(byte)=self.source_byte(at)else{break};if byte==255{if self.source_byte(at+1)!=Some(0){break}at+=1;}at+=1;window=window<<8|u32::from(byte);available+=8;}let h=&self.huffman[table];for length in 1..=available.min(16){let code=(window>>(available-length))as i32;if code<=h.maximum[length as usize]&&code>=h.minimum[length as usize]{return Some((length as u8,h.symbols[h.offset[length as usize]+(code-h.minimum[length as usize])as usize]));}}None}
 fn receive(&mut self,count:u8)->Result<i32,JpegDecodeError>{if count==0{return Ok(0);}if count>16{return Err(invalid("Invalid JPEG coefficient magnitude"));}let value=self.read_bits(count)?;Ok(if value<1<<(count-1){value-((1<<count)-1)}else{value})}
 fn symbol(&mut self,table:usize)->Result<u8,JpegDecodeError>{if !self.huffman[table].valid{return Err(invalid("Missing JPEG Huffman table"));}if let Some((length,symbol))=self.peek_symbol(table){self.read_bits(length)?;return Ok(symbol)}let mut code=0;for len in 1..=16{code=code*2+self.read_bit()?;let h=&self.huffman[table];if h.maximum[len]>=0&&code>=h.minimum[len]&&code<=h.maximum[len]{return Ok(h.symbols[h.offset[len]+(code-h.minimum[len])as usize]);}}Err(invalid("Invalid JPEG Huffman symbol"))}
 fn refine(&mut self,index:usize,block:usize,k:usize)->Result<(),JpegDecodeError>{let bit=self.read_bit()?;let value=&mut self.components[index].coefficients[block][ZIGZAG[k]];if bit!=0&&(value.abs()&(1<<self.successive_low))==0{*value+=if *value<0{-(1<<self.successive_low)}else{1<<self.successive_low};}Ok(())}
 /// 🪟️ Chooses how many block rows of each component stay in memory. A sequential file whose one scan
 /// carries every component needs one row of minimum coded units: it is transformed and converted as it
 /// arrives. A progressive file, or one that scans its components apart, keeps every block.
 fn hold_planes(&mut self)->Result<(),JpegDecodeError>{
  self.streaming=self.band_requested&&!self.progressive&&self.paged_output.is_none()&&self.scan_count==self.component_count;if self.band_requested&&!self.streaming{return Err(JpegDecodeError::Unsupported("JPEG band mode requires a single sequential scan"))}let mut full=self.output_pixels()*4;
  for c in &mut self.components[..self.component_count]{c.window=if !self.streaming{c.rows}else if self.scan_count==1{1}else{c.v};c.held=c.cols*c.window;c.base=0;full+=c.cols*c.rows*64*5;}
  if !self.streaming&&!self.progressive&&full>self.input.max_working_bytes{return Err(invalid("JPEG working storage limit exceeded"));}Ok(())
 }
 /// 📏️ The minimum coded units of one held row.
 fn band_units(&self)->usize{if self.scan_count==1{self.components[self.scan[0]].actual_cols}else{self.mcus_x}}
 /// 🚧️ The pixels that can be converted now: the whole image, or the rows of the held band.
 fn pixel_limit(&self)->usize{
  if !self.streaming||self.band==usize::MAX{return self.output_pixels()}
  let rows=if self.scan_count==1{self.points}else{self.vmax*self.points};self.output_pixels().min((self.band+1)*rows*self.output_width())
 }
 /// ⏭️ Moves the held row down once its pixels are written.
 fn next_band(&mut self){
  self.band+=1;let(band,points)=(self.band,self.points);for c in &mut self.components[..self.component_count]{c.base=band*c.window*points;}self.phase="entropy";
 }
 fn transform_step(&mut self)->Result<u64,JpegDecodeError>{
  if self.transform_component==self.component_count{self.phase="pixels";return Ok(1)}if self.components[self.transform_component].bands[0]==-1{return Err(invalid("JPEG component missing DC scan"))}if self.transform_stage>2{return Err(invalid("Invalid JPEG transform stage"))}let work=if self.transform_stage==0{1}else{self.points as u64};self.transform_span(1);Ok(work)
 }
 fn pixel_step(&mut self)->Result<(),JpegDecodeError>{
  if self.streaming&&self.band!=usize::MAX&&self.pixels==self.pixel_limit(){self.next_band();self.band_released=false;return Ok(())}
  if self.pixels==self.output_pixels(){self.phase="complete";return Ok(());}let mut rgba=[0;4];self.convert_span(self.pixels,&mut rgba);if let Some(output)=self.paged_output.as_mut(){output.samples.push_reserved(rgba).map_err(|_|invalid("JPEG paged output backing disappeared"))?;}else{let at=(self.pixels-self.band_top()*self.output_width()*usize::from(self.band_requested))*4;self.image.pixels[at..at+4].copy_from_slice(&rgba);}self.pixels+=1;Ok(())
 }
}


#[cfg(feature = "testkit")]
#[doc(hidden)]
pub mod testkit {
    use super::*;
    pub fn invalid(message:&'static str) ->JpegDecodeError {
        super::invalid(message)
    }
}
