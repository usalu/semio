const a=require('node:assert/strict'),f=require('node:fs'),p=require('node:path');
const {spawnSync}=require('node:child_process');
const exp=f.readFileSync(p.join(process.argv[2],'📤️export','🦀️.rs'),'utf8');
const faults=f.readFileSync(p.join(process.argv[3],'✏️editor','📄️document','🚨️faults','🦀️.rs'),'utf8');
const page=f.readFileSync(p.join(process.argv[2],'🖼️page-picture','🦀️.rs'),'utf8');
const definition=(code,pattern)=>{const part=code.match(pattern)?.[0];a.ok(part,pattern);return part};
const pngImpl = exp.slice(exp.indexOf('impl PngExport {'), exp.indexOf('fn png_export_raster_fault'));
const methods=['take_bundle','fail_raster','advance'].map(name=>definition(pngImpl,
    new RegExp('^    (?:pub )?fn '+name+'\\b[\\s\\S]+?^    \\}', 'm')));
const imageBudget=exp.match(/^const PNG_IMAGE_STEP_CELLS: usize = [\d_]+;/m)?.[0]??'';
const colorBudget=exp.match(/^const PNG_COLOR_STEP_PIXELS: usize = [\d_]+;/m)?.[0]??'';
const staged=pngImpl.includes('prepare_export_layer') || exp.includes('prepare_export_layer');
const stagedDecode=exp.includes('PendingPageImage::Decode');
const pendingType=exp.match(/^enum PendingPageImage \{[\s\S]+?^}/m)?.[0]??'';
const declarations=[
    definition(faults,/^pub enum PdfFault \{[\s\S]+?^\}/m),
    definition(faults,/^    pub const ALL:[\s\S]+?^    \];/m),
    ...['code','english','german'].map(name=>definition(faults,new RegExp('^    pub const fn '+name+'\\b[\\s\\S]+?^    \\}', 'm'))),
    definition(page,/^pub enum PageRasterError \{[\s\S]+?^\}/m),
    definition(exp,/^fn png_export_raster_fault\([\s\S]+?^\}/m),
    definition(exp,/^fn page_output_name\([\s\S]+?^\}/m),
    definition(exp,/^struct PageDraft \{[\s\S]+?^\}/m),
    definition(exp,/^impl PageDraft \{[\s\S]+?^\}/m),
    definition(exp,/^pub struct PngExport \{[\s\S]+?^\}/m),
];
const [enums,all,code,english,german,rasterError,exportFault,name,draft,draftImpl,exportStruct]=declarations;
const source=[`
#![allow(dead_code)]
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize,Ordering::Relaxed};
${imageBudget}
${colorBudget}
static REFUSE:AtomicUsize=AtomicUsize::new(0);
static STARTED:AtomicUsize=AtomicUsize::new(0);
static PAINTED:AtomicUsize=AtomicUsize::new(0);
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
`,enums,'impl PdfFault {',all,code,english,german,'}','#[derive(Clone,Copy,Debug,PartialEq,Eq)]',rasterError,`
#[derive(Debug,PartialEq,Eq)]
struct Fault(Option<PdfFault>);
fn fault(_:impl std::fmt::Display)->Fault {Fault(None)}
fn refuse(kind:PdfFault,_:&str)->Fault {Fault(Some(kind))}
fn page_number(i:usize)->usize{i+1}
struct PdfSnapshot;
struct PageSheet;
impl PageSheet {fn viewport(&self,_:usize)->Option<usize>{Some(0)}}
struct PaintedObject {layers:Vec<usize>}
struct Painted {objects:Arc<Vec<PaintedObject>>}
fn painted_pages(_: &PdfSnapshot,_:&PageSheet,_:&[usize],_:&str)->Vec<(usize,Painted)> {
    vec![(0,Painted{objects:Arc::new(vec![PaintedObject{layers:vec![0]}])})]
}
fn png_page_dimensions(_:usize,_:usize,_:u32)->Result<(),Fault>{Ok(())}
struct PageRaster;
struct PageImagePaint(usize);
struct PageImageGeometry;
impl PageImageGeometry {fn with_image(self,image:PageImagePaint)->PageImagePaint{image}}
impl PageImagePaint {fn advance(&mut self,_:&mut PageRaster,budget:usize)->(usize,bool) {
    let spent=self.0.min(budget);self.0-=spent;PAINTED.fetch_add(spent,Relaxed);(spent,self.0==0)
}}
impl PageRaster {
    fn new(_:(),_:Option<()>,_:bool)->Option<Self>{(REFUSE.load(Relaxed)!=1).then_some(Self)}
    fn draw_export(&mut self,_:&usize)->Result<usize,PageRasterError> {
        match REFUSE.load(Relaxed) {2=>Err(PageRasterError::Capacity),4=>Err(PageRasterError::ImageUnsupported),5=>Err(PageRasterError::Complexity),_=>Ok(1)}
    }
    fn prepare_export_layer(&mut self,layer:&usize)->Result<(usize,Option<${stagedDecode?'PageImageGeometry':'PageImagePaint'}>),PageRasterError> {
        let count=self.draw_export(layer)?;
        if *layer==1 {STARTED.fetch_add(1,Relaxed);Ok((0,Some(${stagedDecode?'PageImageGeometry':'PageImagePaint(9)'})))}
        else {Ok((count,None))}
    }
    fn decode_png_layer(_: &usize)->Result<PageImagePaint,PageRasterError> {Ok(PageImagePaint(9))}
    fn begin_finish(self,_:f64)->Option<PageRasterFinish> {(REFUSE.load(Relaxed)!=3).then_some(PageRasterFinish)}
}
struct PageRasterFinish;
impl PageRasterFinish {fn advance(&mut self,pixels:usize)->bool {pixels>0} fn into_image(self)->Option<semio_framework_pixels::RasterImage>{Some(())}}
mod semio_framework_pixels {pub type RasterImage=();pub fn encode_png(_: &RasterImage)->Result<Vec<u8>, &'static str> {Ok(vec![137])}}
mod semio_plugin {pub type Effect=usize;pub mod app{pub type ArtifactDownloadOutput=usize;}}
fn pages_archive(_:bool)->usize{0}
fn download(_:String,_:&str,_:&[u8])->Result<semio_plugin::Effect,Fault>{Ok(9)}
struct OutputFile{name:String,mime_type:&'static str,bytes:Vec<u8>}
struct OutputBundle(usize);
impl OutputBundle {
    fn download(self,_:usize)->Result<Option<usize>,Fault>{Ok(Some(self.0))}
    fn push(&mut self,_:OutputFile)->Result<(),Fault>{self.0+=1;Ok(())}
}
`,exportFault,name,pendingType,draft,draftImpl,exportStruct,'impl PngExport {',...methods,'}',`
fn sample()->PngExport {
    PngExport{sheet:PageSheet,pages:vec![0],resolution:72,next:0,names:Default::default(),draft:None,color:None,
      effects:vec![1],bundle:Some(OutputBundle(1)),failure:None}
}
fn main(){
   let mut draft=PageDraft{raster:PageRaster,objects:Arc::new(vec![PaintedObject{layers:vec![1]}]),object:0,layer:0${staged?',image:None':''}};
   assert_eq!(draft.draw(3),Ok(false),"the image must yield before a whole layer is finished");
   assert_eq!(PAINTED.load(Relaxed),0);
   assert_eq!(draft.draw(3),Ok(false),"decoding must yield before compositing starts");
   assert_eq!(PAINTED.load(Relaxed),0);
   while !draft.draw(3).unwrap() {}
   assert_eq!(STARTED.load(Relaxed),1);
   assert_eq!(PAINTED.load(Relaxed),9);
   let capacity=PdfFault::PngExportCapacity;
   let image=PdfFault::PngExportImageUnsupported;
   let complexity=PdfFault::PngExportComplexity;
   assert!(PdfFault::ALL.contains(&complexity));
   assert_eq!(complexity.code(),"stdio.pdf.png-export-complexity");
   assert!(complexity.english().contains("dashed stroke") && complexity.german().contains("gestrichelte Kontur"));
   assert!(PdfFault::ALL.contains(&capacity));
   assert_eq!(capacity.code(),"stdio.pdf.png-export-capacity");
   assert!(capacity.english().contains("memory") && capacity.german().contains("Speicher"));
   assert_ne!(capacity.code(),image.code());
   for (refusal,expected) in [(1,capacity),(2,capacity),(3,capacity),(4,image),(5,complexity)] {
     let mut export=sample();
     REFUSE.store(refusal,Relaxed);
     if refusal!=1 {assert_eq!(export.advance(&PdfSnapshot,4),Ok(None));}
     assert_eq!(export.advance(&PdfSnapshot,4),Err(Fault(Some(expected))));
     REFUSE.store(0,Relaxed);
     assert!(export.effects.is_empty() && export.bundle.is_none() && export.draft.is_none() && export.color.is_none());
     assert_eq!(export.advance(&PdfSnapshot,4),Err(Fault(Some(expected))));
     assert_eq!(export.take_bundle(false),Err(Fault(Some(expected))));
   }
   let mut export=sample();
   assert_eq!(export.advance(&PdfSnapshot,4),Ok(None));
   assert_eq!(export.advance(&PdfSnapshot,4),Ok(None));
   assert_eq!(export.advance(&PdfSnapshot,4),Ok(Some(vec![1])));
   assert_eq!(export.take_bundle(false),Ok(Some(2)));
}
`].join('\n');
const generated=p.join(__dirname,'🗑️generated'), src=p.join(generated,'raster-export-failure.rs');
const out=p.join(generated,process.platform==='win32'?'raster-export-failure.exe':'raster-export-failure');
f.writeFileSync(src,source);
a.equal(spawnSync('rustup',['run','nightly-2026-07-20','rustc','--edition=2021',src,'-o',out],{stdio:'inherit'}).status,0);
a.equal(spawnSync(out,[],{stdio:'inherit'}).status,0);
console.log('real export failure routing kept capacity localized, invalid image distinct, and old partial output hidden');
