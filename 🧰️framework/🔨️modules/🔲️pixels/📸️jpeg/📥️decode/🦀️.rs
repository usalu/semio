//! 📸️ Caller-funded JPEG reconstruction owns source, coefficients, samples and private output.
use semio_framework_pixels_raster::RasterImage;
use semio_framework_value::retained_clone::RetainedCloneProgress;
use semio_framework_value::RetainedAllocationEffect;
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
struct Component {pub id:u8,pub h:usize,v:usize,quant:usize,cols:usize,rows:usize,actual_cols:usize,actual_rows:usize,coefficients:Vec<[i32;64]>,samples:Vec<u8>,predictor:i32,bands:[i8;64]}
impl Default for Component {fn default()->Self{Self{id:0,h:0,v:0,quant:0,cols:0,rows:0,actual_cols:0,actual_rows:0,coefficients:Vec::new(),samples:Vec::new(),predictor:0,bands:[-1;64]}}}
#[derive(semio_framework_value::RetireOwned)]
struct Huffman {symbols:[u8;256],minimum:[i32;17],maximum:[i32;17],offset:[usize;17],valid:bool}
impl Default for Huffman {fn default()->Self{Self{symbols:[0;256],minimum:[0;17],maximum:[-1;17],offset:[0;17],valid:false}}}
/// 🧾️ Every work transition quotes independent copy/capacity/depth before changing original custody.
#[derive(semio_framework_value::RetireOwned)]
pub struct JpegDecodeJob {
 #[doc(hidden)] pub input:JpegDecodeInput,#[doc(hidden)] pub phase:&'static str,#[doc(hidden)] pub at:usize,consumed:usize,#[doc(hidden)] pub work:u64,blocks:usize,#[doc(hidden)] pub pixels:usize,segments:usize,#[doc(hidden)] pub width:usize,#[doc(hidden)] pub height:usize,progressive:bool,framed:bool,scanned:bool,cancelled:bool,failure:Option<JpegDecodeError>,
 last_items:usize,last_copy:usize,last_capacity:usize,marker:u8,end:usize,table:Option<usize>,table_at:usize,table_count:usize,table_symbols:usize,table_code:i32,precision:u8,quant:[[u16;64];4],quant_valid:[bool;4],huffman:[Huffman;8],components:[Component;4],component_count:usize,hmax:usize,vmax:usize,mcus_x:usize,mcus_y:usize,allocate_at:usize,initialize_at:usize,working_bytes:usize,#[doc(hidden)] pub image:RasterImage,
 scan:[usize;4],scan_count:usize,dc:[usize;4],ac:[usize;4],spectral_start:usize,spectral_end:usize,successive_high:u8,successive_low:u8,unit:usize,scan_component:usize,sub_block:usize,units:usize,bits:u8,bit_count:u8,eob_run:usize,restart_interval:usize,restart_index:u8,restart_units:usize,transform_component:usize,transform_block:usize,adobe:i8,jfif:bool,natural:[f64;64],temporary:[f64;64]
}
impl JpegDecodeJob {
 pub fn new(input:JpegDecodeInput)->Result<Self,(JpegDecodeError,JpegDecodeInput)>{
  if !(1..=16777216).contains(&input.max_pixels)||!(4..=67108864).contains(&input.max_bytes)||!(1..=65536).contains(&input.max_segments)||!(256..=536870912).contains(&input.max_working_bytes)||input.data.len()<4||input.data.len()>input.max_bytes||input.data[..2]!=[255,216]{return Err((invalid("Invalid JPEG input contract"),input));}
  Ok(Self{input,phase:"markers",at:2,consumed:2,work:0,blocks:0,pixels:0,segments:0,width:0,height:0,progressive:false,framed:false,scanned:false,cancelled:false,failure:None,last_items:0,last_copy:0,last_capacity:0,marker:0,end:0,table:None,table_at:0,table_count:0,table_symbols:0,table_code:0,precision:0,quant:[[0;64];4],quant_valid:[false;4],huffman:std::array::from_fn(|_|Huffman::default()),components:std::array::from_fn(|_|Component::default()),component_count:0,hmax:1,vmax:1,mcus_x:0,mcus_y:0,allocate_at:0,initialize_at:0,working_bytes:0,image:RasterImage::default(),scan:[0;4],scan_count:0,dc:[0;4],ac:[0;4],spectral_start:0,spectral_end:63,successive_high:0,successive_low:0,unit:0,scan_component:0,sub_block:0,units:0,bits:0,bit_count:0,eob_run:0,restart_interval:0,restart_index:0,restart_units:0,transform_component:0,transform_block:0,adobe:-1,jfif:false,natural:[0.;64],temporary:[0.;64]})
 }
 pub fn source(&self)->&[u8]{&self.input.data}
 pub fn progress(&self)->JpegDecodeProgress{JpegDecodeProgress{phase:self.phase,bytes:self.consumed,total_bytes:self.input.data.len(),blocks:self.blocks,pixels:self.pixels,total_pixels:self.width*self.height,work:self.work,done:self.phase=="complete"}}
 pub fn next_copy_byte_demand(&self)->usize{match self.phase{"complete"|"transferred"=>0,"allocate"=>size_of::<Vec<u8>>(),"initialize"=>{if self.initialize_at<self.component_count*2{let c=&self.components[self.initialize_at/2];if self.initialize_at%2==0{256}else{64.min(c.cols*c.rows*64-c.samples.len())}}else{256.min(self.width*self.height*4-self.image.pixels.len())}},"entropy"=>256,"transform"=>64,"pixels"=>4,_=>32}}
 pub fn next_capacity_byte_demand(&self)->usize{if self.phase!="allocate"{return 0;}if self.allocate_at<self.component_count*2{let c=&self.components[self.allocate_at/2];c.cols*c.rows*64*if self.allocate_at%2==0{4}else{1}}else{self.width*self.height*4}}
 pub fn next_release_byte_demand(&self)->usize{0}
 pub fn next_depth_demand(&self)->usize{usize::from(self.phase!="complete"&&self.phase!="transferred")}
 fn check(&self)->Result<(),JpegDecodeError>{if self.cancelled{Err(JpegDecodeError::Cancelled)}else if let Some(error)=self.failure{Err(error)}else{Ok(())}}
 /// 🧾️ Reports the physical allocation and conservative copy receipt of the latest turn, including refusals.
 pub fn last_turn_progress(&self)->RetainedCloneProgress{RetainedCloneProgress{copied_items:self.last_items,copied_bytes:self.last_copy,retained_capacity_bytes:self.last_capacity,..Default::default()}}
 fn retained_capacity_bytes(&self)->usize{self.components.iter().map(|component|component.coefficients.capacity()*size_of::<[i32;64]>()+component.samples.capacity()).sum::<usize>()+self.image.pixels.capacity()}
 /// ⛽️ Quotes the next indivisible decoder action before it touches the retained original.
 pub fn next_work_unit_demand(&self)->u64{
  let remaining=self.input.data.len().saturating_sub(self.at);match self.phase{
   "markers"=>{let source=&self.input.data[self.at.min(self.input.data.len())..];if source.len()<2{remaining.max(1)as u64}else if source[0]!=255{1}else if matches!(source[1],255|217|0|208..=216){2}else if source.len()<4{remaining.max(1)as u64}else{(usize::from(source[2])*256+usize::from(source[3])+2).max(4).min(remaining).max(1)as u64}},
   "tables"=>remaining.min(2).max(1)as u64,
   "entropy"=>remaining.min(516).max(1)as u64,
   "initialize"=>{if self.initialize_at<self.component_count*2{let c=&self.components[self.initialize_at/2];if self.initialize_at%2==0{1}else{(c.cols*c.rows*64-c.samples.len()).min(64).max(1)as u64}}else{(self.width*self.height*4-self.image.pixels.len()).min(256).max(1)as u64}},
   "transform"=>if self.transform_component==self.component_count{1}else{64},_=>1
  }
 }
 /// ⛽️ Checks the bound before each action and records its actual work on the original receipt.
 pub fn advance(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<(JpegDecodeProgress,RetainedCloneProgress),JpegDecodeError>{
  self.last_items=0;self.last_copy=0;self.last_capacity=0;self.check()?;let grant=effect.grant();
  for _ in 0..grant.maximum_items{
   if matches!(self.phase,"complete"|"transferred"){break;}let copy=self.next_copy_byte_demand();let capacity=self.next_capacity_byte_demand();let work=self.next_work_unit_demand();
   if grant.maximum_depth<1||copy>grant.maximum_copy_bytes.saturating_sub(self.last_copy)||capacity>grant.maximum_capacity_bytes.saturating_sub(self.last_capacity){break;}
   if effect.remaining_work_units().unwrap_or(0)<work{break;}
   let before=self.retained_capacity_bytes();let at=self.at;let result=self.step();let actual=self.retained_capacity_bytes().saturating_sub(before);
   self.last_items+=1;self.last_copy+=copy;self.last_capacity+=actual;if capacity>0||actual>0{*effect.actual()=Some(self.last_capacity);}
   let performed=match result{Ok(units)=>units,Err(_)=>self.read_since(at)};self.work+=performed;
   if let Err(error)=Self::record(effect,performed){self.failure=Some(error);return Err(error);}
   if performed>work||self.last_capacity>grant.maximum_capacity_bytes{let error=invalid("JPEG action exceeded its original grant");self.failure=Some(error);return Err(error);}
   if let Err(error)=result{self.failure=Some(error);return Err(error);}
  }
  Ok((self.progress(),self.last_turn_progress()))
 }
 pub fn cancel(&mut self){self.cancelled=true;}
 pub fn result(&self)->Result<&RasterImage,JpegDecodeError>{self.check()?;if self.phase!="complete"{return Err(JpegDecodeError::Incomplete);}Ok(&self.image)}
 pub fn take_result(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(RasterImage,RetainedCloneProgress)>,JpegDecodeError>{let grant=effect.grant();self.result()?;if grant.maximum_items<1||grant.maximum_copy_bytes<size_of::<RasterImage>()||grant.maximum_depth<1{return Ok(None);}Self::record(effect,1)?;self.work+=1;let image=std::mem::take(&mut self.image);self.phase="transferred";Ok(Some((image,RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<RasterImage>(),..Default::default()})))}
 fn byte(&mut self)->Result<u8,JpegDecodeError>{let value=*self.input.data.get(self.at).ok_or_else(||invalid("Truncated JPEG source"))?;self.at+=1;self.consumed=self.consumed.max(self.at);Ok(value)}
 fn u16(&mut self)->Result<usize,JpegDecodeError>{Ok(usize::from(self.byte()?)*256+usize::from(self.byte()?))}
 /// ⛽️ Records performed work; only an exhausted authority is a work limit, any other receipt fault stays its own refusal.
 fn record(effect:&mut RetainedAllocationEffect<'_>,work:u64)->Result<(),JpegDecodeError>{match effect.performed(work){Ok(true)=>Ok(()),Ok(false)=>Err(JpegDecodeError::WorkLimit),Err(error)=>Err(if matches!(error.kind,semio_framework_value::ValueRefusalKind::WorkLimit){JpegDecodeError::WorkLimit}else{invalid("JPEG work could not be recorded")})}}
 /// ⛽️ One action and the work it truly did: source bytes consumed, samples or elements produced, pixels converted.
 fn step(&mut self)->Result<u64,JpegDecodeError>{let at=self.at;match self.phase{"markers"=>self.marker_step().map(|_|self.read_since(at)),"tables"=>self.table_step().map(|_|self.read_since(at)),"allocate"=>self.allocate_step().map(|_|1),"initialize"=>Ok(self.initialize_step()),"entropy"=>self.entropy_step().map(|_|self.read_since(at)),"transform"=>self.transform_step(),"pixels"=>{self.pixel_step();Ok(1)},_=>Err(invalid("Invalid JPEG phase"))}}
 fn read_since(&self,at:usize)->u64{self.at.saturating_sub(at).max(1)as u64}
 fn marker_step(&mut self)->Result<(),JpegDecodeError>{
  if self.byte()?!=255{return Err(invalid("JPEG marker prefix missing"));}let marker=self.byte()?;if marker==255{self.at-=1;return Ok(());}
  if marker==217{if !self.framed||!self.scanned||self.at!=self.input.data.len(){return Err(invalid("Invalid JPEG end marker"));}self.phase="transform";return Ok(());}
  if matches!(marker,0|208..=216){return Err(invalid("Unexpected JPEG marker"));}self.segments+=1;if self.segments>self.input.max_segments{return Err(invalid("JPEG segment limit exceeded"));}let length=self.u16()?;if length<2||self.at+length-2>self.input.data.len(){return Err(invalid("Invalid JPEG segment extent"));}self.marker=marker;self.end=self.at+length-2;
  match marker {219|196=>{self.table=None;self.phase="tables";},192|194=>{self.frame(marker)?;self.at=self.end;},218=>self.start_scan()?,221=>{if length!=4{return Err(invalid("Invalid JPEG restart interval"));}self.restart_interval=self.u16()?;},224..=239|254=>{if marker==224&&length>=16&&self.input.data[self.at..self.at+5]==*b"JFIF\0"{self.jfif=true;}if marker==238&&length>=14&&self.input.data[self.at..self.at+5]==*b"Adobe"{self.adobe=self.input.data[self.at+11]as i8;}self.at=self.end;self.consumed=self.consumed.max(self.at);},_=>return Err(JpegDecodeError::Unsupported("Unsupported JPEG coding process"))}Ok(())
 }
 fn frame(&mut self,marker:u8)->Result<(),JpegDecodeError>{
  if self.framed||self.end-self.at<6{return Err(invalid("Duplicate or truncated JPEG frame"));}let precision=self.byte()?;self.height=self.u16()?;self.width=self.u16()?;let count=usize::from(self.byte()?);if precision!=8||self.width==0||self.height==0||!matches!(count,1|3)||self.end-self.at!=count*3{return Err(JpegDecodeError::Unsupported("Unsupported JPEG frame"));}if self.width*self.height>self.input.max_pixels{return Err(invalid("JPEG pixel limit exceeded"));}self.progressive=marker==194;
  for index in 0..count{let id=self.byte()?;let sampling=self.byte()?;let quant=usize::from(self.byte()?);let h=usize::from(sampling>>4);let v=usize::from(sampling&15);if !(1..=4).contains(&h)||!(1..=4).contains(&v)||quant>3||self.components[..index].iter().any(|c|c.id==id){return Err(invalid("Invalid JPEG frame component"));}self.hmax=self.hmax.max(h);self.vmax=self.vmax.max(v);let c=&mut self.components[index];c.id=id;c.h=h;c.v=v;c.quant=quant;}
  self.component_count=count;self.mcus_x=self.width.div_ceil(self.hmax*8);self.mcus_y=self.height.div_ceil(self.vmax*8);
  for c in &mut self.components[..count]{if self.hmax%c.h!=0||self.vmax%c.v!=0{return Err(JpegDecodeError::Unsupported("Unsupported JPEG sampling ratio"));}c.cols=self.mcus_x*c.h;c.rows=self.mcus_y*c.v;c.actual_cols=(self.width*c.h).div_ceil(self.hmax*8);c.actual_rows=(self.height*c.v).div_ceil(self.vmax*8);self.working_bytes+=c.cols*c.rows*64*5;}self.working_bytes+=self.width*self.height*4;if self.working_bytes>self.input.max_working_bytes{return Err(invalid("JPEG working storage limit exceeded"));}self.framed=true;Ok(())
 }
 fn table_step(&mut self)->Result<(),JpegDecodeError>{
  if self.at==self.end&&self.table.is_none(){self.phase="markers";return Ok(());}if self.at>=self.end{return Err(invalid("Truncated JPEG table"));}
  let Some(table)=self.table else{let info=self.byte()?;let id=usize::from(info&15);self.precision=info>>4;if id>3||self.precision>1{return Err(invalid("Invalid JPEG table selector"));}let id=if self.marker==196{id+usize::from(self.precision)*4}else{id};self.table=Some(id);self.table_at=0;self.table_count=0;self.table_symbols=0;self.table_code=0;if self.marker==196{self.huffman[id].valid=false;self.huffman[id].maximum=[-1;17];}return Ok(());};
  if self.marker==219{let value=if self.precision==0{usize::from(self.byte()?)}else{self.u16()?};if value==0||self.at>self.end{return Err(invalid("Invalid JPEG quantization value"));}self.quant[table][self.table_at]=value as u16;self.table_at+=1;if self.table_at==64{self.quant_valid[table]=true;self.table=None;}return Ok(());}
  if self.table_at<16{let count=i32::from(self.byte()?);let len=self.table_at+1;let h=&mut self.huffman[table];h.minimum[len]=self.table_code;h.maximum[len]=if count==0{-1}else{self.table_code+count-1};h.offset[len]=self.table_symbols;self.table_symbols+=count as usize;if self.table_symbols>256||self.table_code+count>1<<len{return Err(invalid("Oversubscribed JPEG Huffman table"));}self.table_code=(self.table_code+count)*2;self.table_at+=1;return Ok(());}
  if self.table_count<self.table_symbols{let value=self.byte()?;self.huffman[table].symbols[self.table_count]=value;self.table_count+=1;if self.table_count==self.table_symbols{self.huffman[table].valid=true;self.table=None;}return Ok(());}Err(invalid("Empty JPEG Huffman table"))
 }
 fn start_scan(&mut self)->Result<(),JpegDecodeError>{
  if !self.framed||self.end-self.at<4{return Err(invalid("JPEG scan before frame"));}let count=usize::from(self.byte()?);if count==0||count>self.component_count||self.end-self.at!=count*2+3{return Err(invalid("Invalid JPEG scan components"));}
  for index in 0..count{let id=self.byte()?;let tables=self.byte()?;let component=self.components[..self.component_count].iter().position(|c|c.id==id).ok_or_else(||invalid("Invalid JPEG scan selector"))?;if self.scan[..index].contains(&component)||tables>>4>3||tables&15>3{return Err(invalid("Invalid JPEG scan selector"));}self.scan[index]=component;self.dc[component]=usize::from(tables>>4);self.ac[component]=usize::from(tables&15);}
  self.scan_count=count;self.spectral_start=usize::from(self.byte()?);self.spectral_end=usize::from(self.byte()?);let approximation=self.byte()?;self.successive_high=approximation>>4;self.successive_low=approximation&15;
  if self.progressive{if self.spectral_start>self.spectral_end||self.spectral_end>63||self.spectral_start==0&&self.spectral_end!=0||self.spectral_start!=0&&count!=1||self.successive_low>13||self.successive_high>13||self.successive_high!=0&&self.successive_high!=self.successive_low+1{return Err(invalid("Invalid progressive JPEG scan"));}}else if self.spectral_start!=0||self.spectral_end!=63||approximation!=0{return Err(invalid("Invalid sequential JPEG scan"));}
  for &index in &self.scan[..count]{let c=&mut self.components[index];if !self.quant_valid[c.quant]{return Err(invalid("Missing JPEG quantization table"));}for k in self.spectral_start..=self.spectral_end{if c.bands[k]!=if self.successive_high==0{-1}else{self.successive_high as i8}{return Err(invalid("Invalid JPEG coefficient scan order"));}c.bands[k]=self.successive_low as i8;}c.predictor=0;}
  self.unit=0;self.scan_component=0;self.sub_block=0;self.eob_run=0;self.bits=0;self.bit_count=0;self.restart_units=0;self.restart_index=0;let first=&self.components[self.scan[0]];self.units=if count==1{first.actual_cols*first.actual_rows}else{self.mcus_x*self.mcus_y};self.scanned=true;self.phase=if self.image.pixels.is_empty(){"allocate"}else{"entropy"};Ok(())
 }
 fn allocate_step(&mut self)->Result<(),JpegDecodeError>{
  if self.allocate_at<self.component_count*2{let c=&mut self.components[self.allocate_at/2];if self.allocate_at%2==0{c.coefficients.try_reserve_exact(c.cols*c.rows).map_err(|_|invalid("JPEG coefficient allocation refused"))?;}else{c.samples.try_reserve_exact(c.cols*c.rows*64).map_err(|_|invalid("JPEG sample allocation refused"))?;}self.allocate_at+=1;return Ok(());}
  self.image.width=self.width as u32;self.image.height=self.height as u32;self.image.pixels.try_reserve_exact(self.width*self.height*4).map_err(|_|invalid("JPEG output allocation refused"))?;self.phase="initialize";Ok(())
 }
 fn initialize_step(&mut self)->u64{
  if self.initialize_at<self.component_count*2{let c=&mut self.components[self.initialize_at/2];if self.initialize_at%2==0{if c.coefficients.len()<c.cols*c.rows{c.coefficients.push([0;64]);return 1;}}else if c.samples.len()<c.cols*c.rows*64{let before=c.samples.len();c.samples.resize((before+64).min(c.cols*c.rows*64),0);return(c.samples.len()-before)as u64;}self.initialize_at+=1;return 1;}
  if self.image.pixels.len()<self.width*self.height*4{let before=self.image.pixels.len();self.image.pixels.resize((before+256).min(self.width*self.height*4),0);return(self.image.pixels.len()-before)as u64;}self.phase="entropy";1
 }
 fn read_bit(&mut self)->Result<i32,JpegDecodeError>{if self.bit_count==0{self.bits=self.byte()?;if self.bits==255&&self.byte()?!=0{return Err(invalid("Unexpected JPEG entropy marker"));}self.bit_count=8;}self.bit_count-=1;Ok(i32::from(self.bits>>self.bit_count&1))}
 fn read_bits(&mut self,count:u8)->Result<i32,JpegDecodeError>{let mut value=0;for _ in 0..count{value=value*2+self.read_bit()?;}Ok(value)}
 fn receive(&mut self,count:u8)->Result<i32,JpegDecodeError>{if count==0{return Ok(0);}if count>16{return Err(invalid("Invalid JPEG coefficient magnitude"));}let value=self.read_bits(count)?;Ok(if value<1<<(count-1){value-((1<<count)-1)}else{value})}
 fn symbol(&mut self,table:usize)->Result<u8,JpegDecodeError>{if !self.huffman[table].valid{return Err(invalid("Missing JPEG Huffman table"));}let mut code=0;for len in 1..=16{code=code*2+self.read_bit()?;let h=&self.huffman[table];if h.maximum[len]>=0&&code>=h.minimum[len]&&code<=h.maximum[len]{return Ok(h.symbols[h.offset[len]+(code-h.minimum[len])as usize]);}}Err(invalid("Invalid JPEG Huffman symbol"))}
 fn refine(&mut self,index:usize,block:usize,k:usize)->Result<(),JpegDecodeError>{let bit=self.read_bit()?;let value=&mut self.components[index].coefficients[block][ZIGZAG[k]];if bit!=0&&(value.abs()&(1<<self.successive_low))==0{*value+=if *value<0{-(1<<self.successive_low)}else{1<<self.successive_low};}Ok(())}
 fn decode_block(&mut self,index:usize,block:usize)->Result<(),JpegDecodeError>{
  let low=self.successive_low;
  if !self.progressive{let size=self.symbol(self.dc[index])?;if size>11{return Err(invalid("Invalid JPEG DC category"));}let difference=self.receive(size)?;self.components[index].predictor+=difference;self.components[index].coefficients[block][0]=self.components[index].predictor;let mut k=1;while k<=63{let symbol=self.symbol(4+self.ac[index])?;let run=usize::from(symbol>>4);let size=symbol&15;if size==0{if run==15{k+=16;if k>64{return Err(invalid("JPEG zero run exceeds block"));}continue;}if run!=0{return Err(invalid("Invalid sequential JPEG EOB"));}break;}if size>10{return Err(invalid("Invalid JPEG AC category"));}k+=run;if k>63{return Err(invalid("JPEG AC run exceeds block"));}let value=self.receive(size)?;self.components[index].coefficients[block][ZIGZAG[k]]=value;k+=1;}return Ok(());}
  if self.spectral_start==0{if self.successive_high==0{let size=self.symbol(self.dc[index])?;if size>11{return Err(invalid("Invalid JPEG DC category"));}let difference=self.receive(size)?;self.components[index].predictor+=difference;self.components[index].coefficients[block][0]=self.components[index].predictor*(1<<low);}else{let bit=self.read_bit()?;self.components[index].coefficients[block][0]|=bit<<low;}return Ok(());}
  let mut k=self.spectral_start;
  if self.successive_high==0{if self.eob_run>0{self.eob_run-=1;return Ok(());}while k<=self.spectral_end{let symbol=self.symbol(4+self.ac[index])?;let run=symbol>>4;let size=symbol&15;if size==0{if run==15{k+=16;if k>self.spectral_end+1{return Err(invalid("JPEG zero run exceeds spectral band"));}continue;}self.eob_run=(1usize<<run)+self.read_bits(run)?as usize-1;break;}if size>10{return Err(invalid("Invalid JPEG AC category"));}k+=usize::from(run);if k>self.spectral_end{return Err(invalid("JPEG AC run exceeds spectral band"));}let value=self.receive(size)?*(1<<low);self.components[index].coefficients[block][ZIGZAG[k]]=value;k+=1;}return Ok(());}
  if self.eob_run==0{while k<=self.spectral_end{let symbol=self.symbol(4+self.ac[index])?;let size=symbol&15;let mut run=usize::from(symbol>>4);let mut new_value=0;if size==0{if run<15{self.eob_run=(1usize<<run)+self.read_bits(run as u8)?as usize;break;}run=16;}else{if size!=1{return Err(invalid("Invalid JPEG AC refinement size"));}new_value=if self.read_bit()?!=0{1<<low}else{-(1<<low)};}while k<=self.spectral_end{if self.components[index].coefficients[block][ZIGZAG[k]]!=0{self.refine(index,block,k)?;}else if run>0{run-=1;}else{break;}k+=1;}if new_value!=0{if k>self.spectral_end{return Err(invalid("JPEG refined coefficient exceeds band"));}self.components[index].coefficients[block][ZIGZAG[k]]=new_value;k+=1;}else if run>0{return Err(invalid("JPEG refinement zero run exceeds band"));}}}
  if self.eob_run>0{while k<=self.spectral_end{if self.components[index].coefficients[block][ZIGZAG[k]]!=0{self.refine(index,block,k)?;}k+=1;}self.eob_run-=1;}Ok(())
 }
 fn entropy_step(&mut self)->Result<(),JpegDecodeError>{
  if self.unit==self.units{if self.eob_run!=0{return Err(invalid("JPEG EOB run exceeds scan"));}self.bits=0;self.bit_count=0;self.phase="markers";return Ok(());}
  if self.scan_component==0&&self.sub_block==0&&self.restart_interval>0&&self.restart_units==self.restart_interval{self.bits=0;self.bit_count=0;if self.byte()?!=255||self.byte()?!=208+self.restart_index{return Err(invalid("Invalid JPEG restart marker sequence"));}self.restart_index=(self.restart_index+1)%8;self.restart_units=0;self.eob_run=0;for c in &mut self.components[..self.component_count]{c.predictor=0;}return Ok(());}
  let index=self.scan[self.scan_component];let c=&self.components[index];let block=if self.scan_count==1{self.unit/c.actual_cols*c.cols+self.unit%c.actual_cols}else{(self.unit/self.mcus_x*c.v+self.sub_block/c.h)*c.cols+self.unit%self.mcus_x*c.h+self.sub_block%c.h};let block_count=if self.scan_count==1{1}else{c.h*c.v};self.decode_block(index,block)?;self.blocks+=1;self.sub_block+=1;if self.sub_block==block_count{self.sub_block=0;self.scan_component+=1;if self.scan_component==self.scan_count{self.scan_component=0;self.unit+=1;self.restart_units+=1;}}Ok(())
 }
 fn transform_step(&mut self)->Result<u64,JpegDecodeError>{
  if self.transform_component==self.component_count{self.phase="pixels";return Ok(1);}let c=&mut self.components[self.transform_component];if c.bands[0]==-1{return Err(invalid("JPEG component missing DC scan"));}let coeff=&c.coefficients[self.transform_block];let q=&self.quant[c.quant];for z in 0..64{self.natural[ZIGZAG[z]]=f64::from(coeff[ZIGZAG[z]])*f64::from(q[z]);}
  for y in 0..8{for x in 0..8{let mut value=0.;for u in 0..8{value+=if u==0{std::f64::consts::FRAC_1_SQRT_2}else{1.}*self.natural[y*8+u]*((2*x+1)as f64*u as f64*std::f64::consts::PI/16.).cos();}self.temporary[y*8+x]=value/2.;}}
  let bx=self.transform_block%c.cols*8;let by=self.transform_block/c.cols*8;let stride=c.cols*8;for y in 0..8{for x in 0..8{let mut value=0.;for u in 0..8{value+=if u==0{std::f64::consts::FRAC_1_SQRT_2}else{1.}*self.temporary[u*8+x]*((2*y+1)as f64*u as f64*std::f64::consts::PI/16.).cos();}c.samples[(by+y)*stride+bx+x]=(value/2.+128.).round().clamp(0.,255.)as u8;}}
  self.transform_block+=1;if self.transform_block==c.cols*c.rows{self.transform_block=0;self.transform_component+=1;}Ok(64)
 }
 fn pixel_step(&mut self){
  if self.pixels==self.width*self.height{self.phase="complete";return;}let x=self.pixels%self.width;let y=self.pixels/self.width;let mut values=[0.;3];for (index,c)in self.components[..self.component_count].iter().enumerate(){values[index]=f64::from(c.samples[y*c.v/self.vmax*c.cols*8+x*c.h/self.hmax]);}let [mut r,mut g,mut b]=values;if self.component_count==1{g=r;b=r;}else if self.adobe==1||self.adobe!=0&&(self.jfif||self.components[0].id!=b'R'||self.components[1].id!=b'G'||self.components[2].id!=b'B'){let cb=g-128.;let cr=b-128.;g=r-0.344136*cb-0.714136*cr;b=r+1.772*cb;r+=1.402*cr;}let at=self.pixels*4;self.image.pixels[at..at+4].copy_from_slice(&[r.round().clamp(0.,255.)as u8,g.round().clamp(0.,255.)as u8,b.round().clamp(0.,255.)as u8,255]);self.pixels+=1;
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
