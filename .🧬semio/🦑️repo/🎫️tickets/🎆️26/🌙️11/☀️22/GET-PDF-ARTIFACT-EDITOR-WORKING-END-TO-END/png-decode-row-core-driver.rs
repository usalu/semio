extern crate self as semio_framework_value;
#[derive(Clone, Copy, Debug, Default)] pub struct RetirementDemand { pub copy_bytes:usize, pub capacity_bytes:usize, pub release_bytes:usize, pub depth:usize }
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum ValueRefusalKind { AllocationFailed, InvariantViolated, OwnershipLimit }
#[path="__ERRORS__"] mod errors_and_tables; use errors_and_tables::*;
#[path="__BITS__"] mod bit_io_and_huffman; use bit_io_and_huffman::*;
#[path="__STATE__"] mod inflate_state; use inflate_state::*;
#[path="__INFLATER__"] mod inflater; use inflater::*;
struct PngInflater(Inflater);
impl std::ops::Deref for PngInflater{type Target=Inflater;fn deref(&self)->&Inflater{&self.0}}
impl std::ops::DerefMut for PngInflater{fn deref_mut(&mut self)->&mut Inflater{&mut self.0}}
type PngDecodeError = &'static str;
fn invalid(s:&'static str)->PngDecodeError{s}
fn be(b:&[u8],at:usize)->u32{u32::from_be_bytes(b[at..at+4].try_into().unwrap())}
trait Bytes {fn byte_at(&self,at:usize)->Option<u8>;}
impl Bytes for Vec<u8>{fn byte_at(&self,at:usize)->Option<u8>{self.get(at).copied()}}
#[derive(Clone)] struct Ihdr {width:u32,height:u32,bit_depth:u8,color_type:u8,interlace:u8}
struct Core {
 source:Vec<u8>, ranges:Vec<(usize,usize)>,range:usize,range_at:usize,z_at:usize,z_length:usize,
 z_header:[u8;2],z_header_length:usize,tail:[u8;4],tail_length:usize,inflater:Option<PngInflater>,pending:Option<u8>,
 header:Option<Ihdr>,pass:usize,pass_width:usize,pass_height:usize,sx:u32,sy:u32,dx:u32,dy:u32,
 row:usize,column:usize,row_at:Option<usize>,row_bytes:usize,bpp:usize,filter:u8,current:Vec<u8>,previous:Vec<u8>,
 raw_bytes:usize,expected_bytes:usize,adler_a:u32,adler_b:u32,stream_done:bool,pixels:usize,total_pixels:usize,
 phase:&'static str,palette:[[u8;3];256],palette_length:usize,alpha:[u8;256],alpha_length:usize,
 gray_trans:Option<u32>,rgb_trans:Option<(u32,u32,u32)>, pending_pixel:Option<(usize,[u8;4])>,cancelled:bool
}
__HELPERS__
impl Core {
__NEXT_PASS__
__Z_BYTE__
__RAW__
__PIXEL__
__INFLATE__
 fn new(source:Vec<u8>)->Self {
  assert_eq!(&source[..8],b"\x89PNG\r\n\x1a\n");
  let w=be(&source,16);let h=be(&source,20);
  assert_eq!(&source[24..28],&[8,6,0,0]);let interlace=source[28];assert!(interlace<=1);
  let mut ranges=Vec::new();let mut at=8;
  while at<source.len(){let n=be(&source,at)as usize;let kind=&source[at+4..at+8];if kind==b"IDAT"{ranges.push((at+8,at+8+n));}at+=12+n;}
  let z_length=ranges.iter().map(|(a,b)|b-a).sum();let range_at=ranges[0].0;let row_bytes=w as usize*4;
  let mut c=Self{source,ranges,range:0,range_at,z_at:0,z_length,z_header:[0;2],z_header_length:0,tail:[0;4],tail_length:0,inflater:None,pending:None,
    header:Some(Ihdr{width:w,height:h,bit_depth:8,color_type:6,interlace}),pass:0,pass_width:0,pass_height:0,sx:0,sy:0,dx:1,dy:1,
    row:0,column:0,row_at:None,row_bytes:0,bpp:4,filter:0,current:vec![0;row_bytes],previous:vec![0;row_bytes],
    raw_bytes:0,expected_bytes:if interlace==0{(row_bytes+1)*h as usize}else{(0..7).map(|p|{let(pw,ph)=adam7_pass_dims(w,h,p);if pw==0||ph==0{0}else{(pw as usize*4+1)*ph as usize}}).sum()},adler_a:1,adler_b:0,stream_done:false,pixels:0,total_pixels:w as usize*h as usize,
    phase:"inflating",palette:[[0;3];256],palette_length:0,alpha:[0;256],alpha_length:0,gray_trans:None,rgb_trans:None,pending_pixel:None,cancelled:false};
  c.next_pass();c
 }
 fn turn(&mut self,allow:bool,output:&mut Sink)->Result<bool,PngDecodeError>{
  if self.cancelled{return Err("cancelled")}
  if let Some((at,pixel))=self.pending_pixel {
   if !allow{return Ok(false)}
   output.insert(at,pixel);self.pending_pixel=None;return Ok(true)
  }
  if self.phase=="complete"{return Ok(false)}
  if self.phase=="pixels"{self.pixel_step()?}else{self.inflate_step()?;}
  Ok(true)
 }
}
struct Sink{pages:Vec<Option<Box<[u8;4096]>>>,written:Vec<bool>,count:usize}
impl Sink{fn new(pixels:usize)->Self{Self{pages:(0..(pixels*4).div_ceil(4096)).map(|_|None).collect(),written:vec![false;pixels],count:0}}fn insert(&mut self,at:usize,pixel:[u8;4]){assert_eq!(at%4,0);assert!(!self.written[at/4]);let page=self.pages[at/4096].get_or_insert_with(||Box::new([0;4096]));page[at%4096..at%4096+4].copy_from_slice(&pixel);self.written[at/4]=true;self.count+=1}fn bytes(&self)->Vec<u8>{let mut out=Vec::new();for page in &self.pages{out.extend_from_slice(page.as_ref().unwrap().as_slice())}out.truncate(self.written.len()*4);out}}
fn close_core(core:&mut Core){if let Some(i)=core.inflater.as_mut(){for _ in 0..100{if i.retained_terminal_is_empty(){return}i.close_retained_step(1,32768);}panic!("history did not retire")}}
fn main(){
 let args:Vec<_>=std::env::args_os().collect();let source=std::fs::read(&args[1]).unwrap();let mut core=Core::new(source);
 let mut output=Sink::new(core.total_pixels);let mut turns=0usize;let mut denied=0usize;let mut passes=0u8;let mut denied_page_births=0u8;
 while core.phase!="complete"||core.pending_pixel.is_some(){
  if core.phase=="pixels"&&core.pending_pixel.is_none(){passes|=1<<(core.pass-1);}
  if core.pending_pixel.is_some() && denied<1000 {
   let page=core.pending_pixel.unwrap().0/4096;if page<2&&output.pages[page].is_none(){denied_page_births|=1<<page;}let allocated=output.pages.iter().filter(|x|x.is_some()).count();
   let before=(core.z_at,core.range,core.range_at,core.pixels,core.raw_bytes,core.pending_pixel,output.count);
   for _ in 0..3{assert!(!core.turn(false,&mut output).unwrap());assert_eq!(before,(core.z_at,core.range,core.range_at,core.pixels,core.raw_bytes,core.pending_pixel,output.count));assert_eq!(allocated,output.pages.iter().filter(|x|x.is_some()).count());}denied+=1;
  }
  core.turn(true,&mut output).unwrap();turns+=1;assert!(turns<30000000);
 }
 if core.header.as_ref().unwrap().interlace==1{assert_eq!(passes,if core.total_pixels==1{1}else{127});if core.total_pixels==1221{assert_eq!(denied_page_births,3);}}
 assert_eq!(output.pages.iter().filter(|x|x.is_some()).count(),(core.total_pixels*4).div_ceil(4096));assert_eq!(output.count,core.total_pixels);assert_eq!(core.z_at,core.z_length);assert_eq!(denied,1000.min(core.total_pixels));
 let source=std::fs::read(&args[1]).unwrap();let mut c=Core::new(source);let mut unpublished=Sink::new(c.total_pixels);while c.pending_pixel.is_none(){c.turn(true,&mut unpublished).unwrap();}
 let frontier=(c.z_at,c.range,c.range_at,c.pending_pixel,unpublished.count);c.cancelled=true;assert_eq!(c.turn(true,&mut unpublished),Err("cancelled"));assert_eq!(frontier,(c.z_at,c.range,c.range_at,c.pending_pixel,unpublished.count));assert_eq!(unpublished.count,0);
 close_core(&mut c);close_core(&mut core);std::fs::write(&args[2],output.bytes()).unwrap();println!("turns={turns} denied={denied} z_bytes={} pages={} passes={passes}",core.z_at,output.pages.len());
}
