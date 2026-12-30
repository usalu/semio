use std::path::Path;

struct QueueModel {
    ready: Option<Vec<u8>>,
    accepted: Vec<Vec<u8>>,
    building: Vec<u8>,
    sealed: bool,
    cancelled: bool,
    slot_ready: bool,
    retries: usize,
    slot_allocations: usize,
}
impl QueueModel {
    fn new() -> Self { Self { ready: None, accepted: Vec::new(), building: Vec::with_capacity(4096), sealed: false, cancelled: false, slot_ready: false, retries: 0, slot_allocations: 0 } }
    fn flush(&mut self, denied: bool) -> bool {
        if self.cancelled { return false }
        if self.ready.is_none() && !self.building.is_empty() {
            self.ready=Some(std::mem::replace(&mut self.building,Vec::with_capacity(4096)));
        }
        let Some(donor)=self.ready.as_ref() else { return true };
        let ptr=donor.as_ptr();let len=donor.len();let checksum=donor.iter().fold(0u64,|sum,&byte|sum.wrapping_mul(31).wrapping_add(byte as u64));
        if denied { self.retries+=1;assert_eq!((self.ready.as_ref().unwrap().as_ptr(),self.ready.as_ref().unwrap().len()),(ptr,len));assert_eq!(self.ready.as_ref().unwrap().iter().fold(0u64,|sum,&byte|sum.wrapping_mul(31).wrapping_add(byte as u64)),checksum);return false }
        if !self.slot_ready { self.slot_ready=true;self.slot_allocations+=1;assert_eq!((self.ready.as_ref().unwrap().as_ptr(),self.ready.as_ref().unwrap().len()),(ptr,len));return false }
        let donor=self.ready.take().unwrap();assert_eq!(donor.as_ptr(),ptr);self.accepted.push(donor);
        if self.accepted.len()%256==0{self.slot_ready=false}true
    }
    fn append(&mut self, bytes:&[u8]) -> usize {
        assert!(!self.sealed);
        if self.cancelled {return 0}
        if self.ready.is_some(){return 0}
        let n=bytes.len().min(4096-self.building.len());self.building.extend_from_slice(&bytes[..n]);
        if self.building.len()==4096 { assert!(!self.flush(true)); }
        n
    }
    fn finish(&mut self, zip:&StoredZipStream, pending_frame:usize) -> bool {
        if self.cancelled||zip.phase()!=Ok(ZipPhase::Complete)||pending_frame!=0{return false}
        if self.ready.is_some()||!self.building.is_empty(){self.flush(false);return false}
        self.sealed=true;true
    }
}
fn rgba(width:usize,height:usize)->Vec<u8>{let mut r=0x65ab4522u32;(0..width*height*4).map(|pos|{r^=r<<13;r^=r>>17;r^=r<<5;if pos%4==3{255}else{r as u8}}).collect()}
fn drain(queue:&mut QueueModel, frame:&[u8], at:&mut usize) {
    while *at<frame.len(){let before=*at;let n=queue.append(&frame[*at..]);*at+=n;if n==0{let ptr=queue.ready.as_ref().unwrap().as_ptr();assert!(!queue.flush(true));assert_eq!(queue.ready.as_ref().unwrap().as_ptr(),ptr);while !queue.flush(false){} }else{assert!(*at>before)}}
}
fn frames(zip:&mut StoredZipStream,queue:&mut QueueModel,phase:ZipPhase,window:usize){
    while zip.phase().unwrap()==phase {let mut slice=[0u8;4096];let n=zip.frame(&mut slice[..window]).unwrap();assert!(n>0);if zip.phase()==Ok(ZipPhase::Complete){assert!(!queue.finish(zip,n));}let mut sent=0;drain(queue,&slice[..n],&mut sent);}
}
fn run(root:&Path,window:usize){
 let mut zip=StoredZipStream::new(2,8_000_000).unwrap();let mut queue=QueueModel::new();
 for (n,w,h) in [(1,281,37),(2,67,45)]{
  zip.begin(format!("page-{n}.png")).unwrap();frames(&mut zip,&mut queue,ZipPhase::Local,window);
  let mut donor=Some(PipelineRasterPages::generated(w,h));let mut png=SlotPng::new(&mut donor,w as u32,h as u32,4096,2_000_000).unwrap();
  loop{if !png.output.pending().is_empty(){let mut slice=[0;4096];let n=zip.payload(png.output.pending(),&mut slice[..window]).unwrap();assert!(n>0);png.output.consume(n).unwrap();let mut sent=0;drain(&mut queue,&slice[..n],&mut sent);continue}if png.finished{break}let (work,_)=png.advance_budget(4096).unwrap();assert!(work>0&&work<=4096)}
  zip.end_entry().unwrap();frames(&mut zip,&mut queue,ZipPhase::Descriptor,window);
 }
 zip.begin_directory().unwrap();frames(&mut zip,&mut queue,ZipPhase::Directory,window);frames(&mut zip,&mut queue,ZipPhase::End,window);
 assert_eq!(zip.phase(),Ok(ZipPhase::Complete));while !queue.finish(&zip,0){}assert!(queue.sealed&&queue.ready.is_none()&&queue.building.is_empty());assert!(queue.retries>0&&queue.slot_allocations>0);
 let mut file=std::fs::File::create(root.join(format!("queued-{window}.zip"))).unwrap();use std::io::Write;for page in &queue.accepted{assert!(!page.is_empty()&&page.len()<=4096);file.write_all(page).unwrap()}
}
fn edges(){
 for n in [0,1,4095,4096,4097]{let mut queue=QueueModel::new();let source=vec![7;n];let mut at=0;drain(&mut queue,&source,&mut at);while queue.ready.is_some()||!queue.building.is_empty(){queue.flush(false);}assert_eq!(at,n);assert!(queue.accepted.iter().all(|page|!page.is_empty()&&page.len()<=4096));assert_eq!(queue.accepted.concat(),source);}
 let mut cancelled=QueueModel::new();assert_eq!(cancelled.append(&[1;4096]),4096);let pointer=cancelled.ready.as_ref().unwrap().as_ptr();cancelled.cancelled=true;assert!(!cancelled.flush(false));assert_eq!(cancelled.append(&[2]),0);assert_eq!(cancelled.ready.as_ref().unwrap().as_ptr(),pointer);assert!(!cancelled.sealed);
 let mut limited=StoredZipStream::new(1,64).unwrap();let mut unfinished=QueueModel::new();limited.begin("page.png".to_owned()).unwrap();frames(&mut limited,&mut unfinished,ZipPhase::Local,4096);let before=limited.position();let mut scratch=[0;128];assert_eq!(limited.payload(&[7;128],&mut scratch),Err(StreamError::Limit));assert_eq!(limited.position(),before);assert!(!unfinished.finish(&limited,0));assert!(!unfinished.sealed);
 let mut stopped=StoredZipStream::new(1,4096).unwrap();stopped.begin("page.png".to_owned()).unwrap();let mut stopped_queue=QueueModel::new();frames(&mut stopped,&mut stopped_queue,ZipPhase::Local,4096);stopped.cancel();assert!(!stopped_queue.finish(&stopped,0));assert!(!stopped_queue.sealed);
 let mut queue=QueueModel::new();let source=vec![3;257*4096];let mut at=0;drain(&mut queue,&source,&mut at);while queue.ready.is_some(){queue.flush(false);}assert_eq!(queue.accepted.len(),257);assert_eq!(queue.slot_allocations,2);assert!(queue.retries>=257);
}
fn main(){let root=std::env::args_os().nth(1).unwrap();edges();run(Path::new(&root),7);run(Path::new(&root),4096)}
