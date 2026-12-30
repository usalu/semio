use std::path::Path;

struct Combined {
 zip: StoredZipStream,
 page: Option<Vec<u8>>,
 ready: bool,
 accepted: Vec<Vec<u8>>,
 slot_ready: bool,
 denied: usize,
 tail_reserves: usize,
 cancelled: bool,
 sealed: bool,
}
impl Combined {
 fn new(expected:usize,limit:u32)->Self{Self{zip:StoredZipStream::new(expected,limit).unwrap(),page:None,ready:false,accepted:Vec::new(),slot_ready:false,denied:0,tail_reserves:0,cancelled:false,sealed:false}}
 fn begin(&mut self,name:String){self.ensure_ready();assert!(!self.cancelled);self.zip.begin(name).unwrap()}
 fn page(&mut self){if self.page.is_none(){self.page=Some(Vec::with_capacity(4096));}}
 fn flush(&mut self,deny:bool)->bool{
  if self.cancelled{return false}if !self.ready{return true}
  let original=self.page.as_ref().unwrap();let ptr=original.as_ptr();let len=original.len();let checksum=original.iter().fold(0u64,|sum,&byte|sum.wrapping_mul(31).wrapping_add(byte as u64));
  if deny{self.denied+=1;assert_eq!((original.as_ptr(),original.len()),(ptr,len));assert_eq!(original.iter().fold(0u64,|sum,&byte|sum.wrapping_mul(31).wrapping_add(byte as u64)),checksum);return false}
  if !self.slot_ready{self.slot_ready=true;self.tail_reserves+=1;assert_eq!((self.page.as_ref().unwrap().as_ptr(),self.page.as_ref().unwrap().len()),(ptr,len));return false}
  let page=self.page.take().unwrap();assert_eq!(page.as_ptr(),ptr);self.accepted.push(page);self.ready=false;if self.accepted.len()%256==0{self.slot_ready=false}true
 }
 fn ensure_ready(&mut self){if self.ready{let ptr=self.page.as_ref().unwrap().as_ptr();assert!(!self.flush(true));assert_eq!(self.page.as_ref().unwrap().as_ptr(),ptr);while !self.flush(false){}}}
 fn frame(&mut self,window:usize)->Result<usize,StreamError>{
  self.ensure_ready();self.page();let page=self.page.as_mut().unwrap();let at=page.len();let room=(4096-at).min(window);page.resize(4096,0);
  let result=self.zip.frame(&mut page[at..at+room]);match result{Ok(n)=>{page.truncate(at+n);if page.len()==4096{self.ready=true}Ok(n)},Err(e)=>{page.truncate(at);Err(e)}}
 }
 fn payload(&mut self,png:&mut PngSlot,window:usize)->Result<usize,StreamError>{
  self.ensure_ready();self.page();let page=self.page.as_mut().unwrap();let at=page.len();let room=(4096-at).min(window);page.resize(4096,0);
  let result=self.zip.payload(png.pending(),&mut page[at..at+room]);match result{Ok(n)=>{page.truncate(at+n);png.consume(n).unwrap();if page.len()==4096{self.ready=true}Ok(n)},Err(e)=>{page.truncate(at);Err(e)}}
 }
 fn frames(&mut self,phase:ZipPhase,window:usize){while self.zip.phase()==Ok(phase){assert!(self.frame(window).unwrap()>0)}}
 fn end_entry(&mut self,png:&SlotPng){assert!(png.finished&&png.output.pending().is_empty());self.zip.end_entry().unwrap()}
 fn end(&mut self){self.zip.begin_directory().unwrap()}
 fn finish(&mut self)->bool{
  if self.cancelled||self.zip.phase()!=Ok(ZipPhase::Complete){return false}
  if self.page.as_ref().is_some_and(|page|!page.is_empty()){self.ready=true;self.flush(false);return false}
  assert!(!self.ready);self.sealed=true;true
 }
 fn cancel(&mut self){self.cancelled=true;self.zip.cancel()}
}
fn run(root:&Path,window:usize){
 let mut work=Combined::new(2,8_000_000);
 for (number,width,height) in [(1,281,37),(2,67,45)]{
  work.begin(format!("page-{number}.png"));work.frames(ZipPhase::Local,window);
  let mut donor=Some(PipelineRasterPages::generated(width,height));let mut png=SlotPng::new(&mut donor,width as u32,height as u32,4096,2_000_000).unwrap();
  loop{if !png.output.pending().is_empty(){assert!(work.payload(&mut png.output,window).unwrap()>0);continue}if png.finished{break}let (n,_)=png.advance_budget(4096).unwrap();assert!(n>0&&n<=4096)}
  work.end_entry(&png);work.frames(ZipPhase::Descriptor,window);
 }
 work.end();work.frames(ZipPhase::Directory,window);work.frames(ZipPhase::End,window);
 if work.page.as_ref().is_some_and(|p|!p.is_empty()){assert!(!work.finish());assert!(!work.sealed)}
 while !work.finish(){}assert!(work.sealed&&work.page.is_none()&&!work.ready&&work.denied>0&&work.tail_reserves>0);
 use std::io::Write;let mut output=std::fs::File::create(root.join(format!("combined-{window}.zip"))).unwrap();for page in &work.accepted{assert!(!page.is_empty()&&page.len()<=4096);output.write_all(page).unwrap()}
}
fn denial(){
 let mut x=Combined::new(1,64);x.begin("page.png".to_owned());x.frames(ZipPhase::Local,4096);
 let before=x.zip.position();let pointer=x.page.as_ref().unwrap().as_ptr();let snapshot=x.page.as_ref().unwrap().clone();let mut png=PngSlot::new(1,1,100).unwrap();
 assert_eq!(x.payload(&mut png,4096),Err(StreamError::Limit));assert_eq!(x.zip.position(),before);assert_eq!(x.page.as_ref().unwrap().as_ptr(),pointer);assert_eq!(*x.page.as_ref().unwrap(),snapshot);assert!(!x.finish()&&!x.sealed);
 let mut x=Combined::new(1,4096);x.begin("page.png".to_owned());x.frames(ZipPhase::Local,4096);let pointer=x.page.as_ref().unwrap().as_ptr();x.cancel();assert!(!x.finish());assert_eq!(x.page.as_ref().unwrap().as_ptr(),pointer);assert!(!x.sealed);
}
fn main(){let root=std::env::args_os().nth(1).unwrap();denial();run(Path::new(&root),7);run(Path::new(&root),4096)}
