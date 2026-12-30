#![allow(dead_code)]
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

struct Probe;
static LARGE: AtomicUsize = AtomicUsize::new(0);
#[global_allocator]
static ALLOC: Probe = Probe;
unsafe impl GlobalAlloc for Probe {
 unsafe fn alloc(&self, layout:Layout)->*mut u8{
  if layout.size()>=32768{LARGE.fetch_add(1,Relaxed);}
  unsafe{System.alloc(layout)}
 }
 unsafe fn dealloc(&self, ptr:*mut u8, layout:Layout){unsafe{System.dealloc(ptr,layout)}}
}
const SOURCE_VIEW_MAXIMUM_BYTES:usize=256*1024;
enum DslValue {String(String),Bytes(Vec<u8>),Object(Vec<(String,DslValue)>),Array(Vec<DslValue>),Null}
trait ToValue {fn to_value(&self)->DslValue;}
impl ToValue for (){fn to_value(&self)->DslValue{DslValue::Null}}
enum PdfImageBody {Samples{packed:Vec<u8>},Artifact{reference:()}}
struct Image{body:PdfImageBody}
struct Attachment{data:Vec<u8>}
enum PdfObject{Stream{data:Vec<u8>},Str(Vec<u8>),Null}
struct Indirect{value:PdfObject}
fn bytes_field(name:&str,bytes:Vec<u8>)->DslValue{
 DslValue::Object(vec![(name.to_owned(),DslValue::Bytes(bytes))])
}
impl ToValue for Image{
 fn to_value(&self)->DslValue{match &self.body{
  PdfImageBody::Samples{packed}=>bytes_field("packed",packed.clone()),
  PdfImageBody::Artifact{..}=>DslValue::Null,
 }}
}
impl ToValue for Attachment{
 fn to_value(&self)->DslValue{bytes_field("data",self.data.clone())}
}
impl ToValue for Indirect{
 fn to_value(&self)->DslValue{match &self.value{
  PdfObject::Stream{data}=>bytes_field("data",data.clone().to_vec()),
  PdfObject::Str(bytes)=>bytes_field("value",bytes.clone()),
  PdfObject::Null=>DslValue::Null,
 }}
}
#[derive(Default)]
struct PdfSnapshot{
 pages:Vec<()>,fonts:Vec<()>,images:Vec<Image>,forms:Vec<()>,ext_g_states:Vec<()>,
 shadings:Vec<()>,patterns:Vec<()>,color_spaces:Vec<()>,properties:Vec<()>,outlines:Vec<()>,
 named_destinations:Vec<()>,page_labels:Vec<()>,embedded_files:Vec<Attachment>,
 output_intents:Vec<()>,acro_form:Option<()>,metadata:Option<()>,objects:Vec<Indirect>,
 trailer:Vec<()>,catalog_extra:Vec<()>,admitted_stream_roles:Vec<()>,
}
fn case(name:&str,limit:usize,[image,attachment,stream]:[usize;3],too_large:bool,independent:usize){
 let mut pdf=PdfSnapshot::default();
 if image>0{pdf.images.push(Image{body:PdfImageBody::Samples{packed:vec![0;image]}});}
 if attachment>0{pdf.embedded_files.push(Attachment{data:vec![1;attachment]});}
 if stream>0{pdf.objects.push(Indirect{value:PdfObject::Stream{data:vec![255;stream]}});}
 let measure=|check:fn(&PdfSnapshot,usize)->bool|{
  let before=LARGE.load(Relaxed);
  let result=std::hint::black_box(check(std::hint::black_box(&pdf),limit));
  (result,LARGE.load(Relaxed)-before)
 };
 let old=measure(baseline::source_exceeds);
 let new=measure(source_exceeds);
 assert_eq!((old.0,new.0),(too_large,too_large),"{name}");
 if name=="small"{assert!(independent<limit);}
 if too_large{assert!(old.1>0,"{name} old {old:?}"); assert_eq!(new.1,0,"{name} new {new:?}");}
 if !matches!(name,"small"|"combined"){assert!(independent>limit);}
 println!("{name}: old/new payload allocations {}/{}; independent compact JSON bytes {independent}",old.1,new.1);
}
