//! 🧪 Test-only outer types; TextExport, page_progress and SPG1 are extracted from selected source.
type Fault=String;fn fault(message:impl Into<String>)->Fault{message.into()}fn page_number(i:usize)->usize{i+1}
struct PdfPage{fragments:Vec<&'static str>}struct PdfSnapshot{pages:Vec<PdfPage>}struct FontMeasurements;impl FontMeasurements{fn new(_:&PdfSnapshot)->Self{Self}}
fn page_texts(_:&PdfSnapshot,_:usize,p:&PdfPage,_:&mut FontMeasurements,_:Option<&()>)->Vec<&'static str>{p.fragments.clone()}
fn page_text_fragments<'a>(p:&'a[&'static str])->impl Iterator<Item=&'static str>+'a {p.iter().copied()}
#[derive(Debug)]struct OutputFile{name:String,mime_type:&'static str,bytes:Vec<u8>}
struct PageRasterFinish(bool);impl PageRasterFinish{fn is_complete(&self)->bool{self.0}}
struct Pictures{completed:usize,total:usize,color:Option<PageRasterFinish>}impl Pictures{fn progress(&self)->(usize,usize){(self.completed,self.total)}}
struct Svg{completed:usize,total:usize}impl Svg{fn progress(&self)->(usize,usize){(self.completed,self.total)}}struct Print{source:Svg}
// @TEXT@
struct ExportWork{text:Option<TextExport>,pictures:Option<Pictures>,svg:Option<(Svg,())>,print:Option<Print>}
enum ArtifactCommandWorkStep { Progress { stage: &'static str, preview: &'static [u8] }, CompleteDownload { download: OutputFile, ephemeral: () } }
struct ArtifactOutputChunks; impl ArtifactOutputChunks { const MAXIMUM_TOTAL_BYTES: usize = 1024; }
fn paged_download(file: OutputFile) -> Result<OutputFile, Fault> { Ok(file) }
struct Cx { cancelled: bool } impl Cx { fn is_cancelled(&self) -> bool { self.cancelled } }
impl ExportWork{// @PRODUCER@
 fn selected_step(&mut self, snapshot: &PdfSnapshot, cx: &mut Cx) -> Result<ArtifactCommandWorkStep, Fault> {
  if cx.is_cancelled() { return Err(Fault::from("pdf-export-cancelled").into()); }
  // @TEXT_BRANCH@
  panic!("no text job")
 }
}
fn frame(work:&ExportWork)->Option<[u8;16]>{work.page_progress().and_then(ArtifactPageProgress::to_wire)}
fn main(){
 WIRE_ROWS
 let snapshot=PdfSnapshot{pages:vec![PdfPage{fragments:vec!["alpha"]},PdfPage{fragments:vec![]},PdfPage{fragments:vec!["gamma"]}]};let mut work=ExportWork{text:Some(TextExport::new(vec![0,1,2])),pictures:None,svg:None,print:None};
 for (done,wire) in [(0usize,FRAME_0),(1,FRAME_1),(2,FRAME_2)]{assert_eq!(frame(&work),Some(wire));let text=work.text.as_mut().unwrap();assert_eq!(text.progress(),(done,3));let result=text.advance(&snapshot,1024).unwrap();if done<2{assert!(result.is_none())}else{let file=result.unwrap();assert_eq!(file.name,"document.txt");assert_eq!(file.mime_type,"text/plain");assert_eq!(file.bytes,b"alpha\x0c\x0cgamma");}}
 assert_eq!(frame(&work),Some(PACKAGE_FRAME));assert_eq!(work.text.as_ref().unwrap().progress(),(3,3));
 let mut work=ExportWork{text:Some(TextExport::new(vec![0,1,2])),pictures:None,svg:None,print:None};let mut cx=Cx{cancelled:false};
 for expected in [FRAME_1,FRAME_2,PACKAGE_FRAME] { assert!(matches!(work.selected_step(&snapshot,&mut cx).unwrap(),ArtifactCommandWorkStep::Progress{..}));assert_eq!(frame(&work),Some(expected)); }
 cx.cancelled=true;assert!(work.selected_step(&snapshot,&mut cx).is_err());assert_eq!(work.text.as_ref().unwrap().body,"alpha\x0c\x0cgamma");
 cx.cancelled=false;match work.selected_step(&snapshot,&mut cx).unwrap(){ArtifactCommandWorkStep::CompleteDownload{download,..}=>assert_eq!(download.bytes,b"alpha\x0c\x0cgamma"),_=>panic!("expected download")};
 let mut rejected=TextExport::new(vec![0,1,2]);assert!(rejected.advance(&snapshot,5).unwrap().is_none());let saved=rejected.body.clone();assert!(rejected.advance(&snapshot,5).is_err());assert_eq!(rejected.progress(),(1,3));assert_eq!(rejected.body,saved);
 let empty=ExportWork{text:Some(TextExport::new(vec![])),pictures:None,svg:None,print:None};assert!(frame(&empty).is_none());
 let p=ExportWork{text:None,pictures:Some(Pictures{completed:0,total:2,color:Some(PageRasterFinish(false))}),svg:None,print:None};assert_eq!(frame(&p),Some(PNG_RENDER));
 let s=ExportWork{text:None,pictures:None,svg:Some((Svg{completed:2,total:2},())),print:None};assert_eq!(frame(&s),Some(SVG_PACKAGE));
 let p=ExportWork{text:None,pictures:None,svg:None,print:Some(Print{source:Svg{completed:2,total:2}})};assert!(frame(&p).is_none());
 println!("text progress 0/3 1/3 blank 2/3 and terminal plus PNG SVG Print controls");
}
