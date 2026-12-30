const fs=require("fs"),{spawnSync}=require("child_process"),base=process.argv[2];const read=name=>fs.readFileSync(base+"/"+name,"utf8");
const region=(source,start,end)=>{const a=source.indexOf(start),b=source.indexOf(end,a+start.length);if(a<0||b<0) throw Error(start);return source.slice(a,b)};
const PNG="📤️export/🦀️.rs", PICTURE="🖼️page-picture/🦀️.rs", TEST="🧪️tests/🔬️unit/🧳️carry-export/🦀️.rs";
const exportSource=read(PNG), pictureSource=read(PICTURE);
const limits=region(exportSource,"pub const EXPORT_RESOLUTIONS","/// 🍰️ Pixels");
const png=region(exportSource,"fn png_page_dimensions(","/// 📸️ Page `page` as a PNG");
const raster=region(pictureSource,"#[derive(Clone, Copy)]\npub struct PageRasterDimensions","    /// 🖌️ Draws one canvas layer");
const stub=`
#![allow(dead_code)]
pub struct PdfSnapshot{ frames:Vec<[f64;4]> }
#[derive(Clone,Copy)] struct PageViewport([f64;4]);
impl PageViewport{fn clip_rect(&self)->[f64;4]{self.0}}
enum PageLayout{COLUMN}
struct PageSheet(Vec<[f64;4]>);
impl PageSheet{
 fn arranged(snapshot:&PdfSnapshot,_:PageLayout)->Self{Self(snapshot.frames.clone())}
 fn viewport(&self,page:usize)->Option<PageViewport>{self.0.get(page).copied().map(PageViewport)}
}
type Fault=String;
fn fault(error:impl Into<String>)->Fault{error.into()}
fn page_number(page:usize)->usize{page+1}
struct Picture{width:usize,height:usize,pixels:Vec<[f64;3]>}
struct Painted{objects:Vec<PaintedObject>}
struct PaintedObject{layers:Vec<Value>}
type Value=String;
fn painted_pages(_: &PdfSnapshot,sheet:&PageSheet,pages:&[usize],_:&str)->Vec<(PageViewport,Painted)>{pages.iter().filter_map(|&page|sheet.viewport(page).map(|view| (view,Painted{objects:Vec::new()}))).collect()}
struct OutputFile{name:String,mime_type:&'static str,bytes:Vec<u8>}
#[derive(Default)] struct OutputBundle;
impl OutputBundle{
 fn download(self,_:&str)->Result<Option<semio_plugin::app::ArtifactDownloadOutput>,Fault>{Ok(None)}
 fn push(&mut self,_:OutputFile)->Result<(),Fault>{Ok(())}
}
mod semio_plugin { pub struct Effect; pub mod app{pub struct ArtifactDownloadOutput;} }
mod semio_framework_pixels { pub fn encode_png(_: &Vec<u8>)->Result<Vec<u8>,String>{Ok(Vec::new())} }
fn pages_archive(_:bool)->&'static str{"pages.zip"}
fn download(_:String,_:&str,_:&[u8])->Result<semio_plugin::Effect,Fault>{Ok(semio_plugin::Effect)}
`;
const tail=`
fn draw(&mut self,_:&Value)->usize{0}
fn finish(self,_:f64)->Vec<u8>{Vec::new()}
}
`;
const cases=JSON.parse(read("🧪️tests/🔬️unit/🧳️carry-export/🧪️carry-export.json")).pngPreflight;
const float=value=>Number.isInteger(value)?value+".0":String(value);
const tests=cases.map(([name,w,h,dpi,allowed],i)=>`#[test] fn preflight_${i}() { let snapshot=PdfSnapshot{frames:vec![[0.0,0.0,${float(w)},${float(h)}]]}; assert_eq!(PngExport::new(&snapshot,vec![0],Some(${dpi})).is_ok(),${allowed},${JSON.stringify(name)}); }`);
const args=["run","nightly-2026-07-20","rustc","--crate-name","fixture","--edition=2021"];
function check(extra,input){const result=spawnSync("rustup",[...args,...extra],{input,encoding:"utf8"});if(result.error)throw result.error;if(result.status!==0)throw Error(result.stderr);}
check(["--test","-Zno-codegen","-"],[stub,limits,raster,tail,png,...tests].join("\n"));
for(const name of [PNG,PICTURE,TEST])check(["-Zparse-crate-root-only=yes",base+"/"+name]);
console.log("Pinned Rust type-checked the exact extracted PNG preflight, raster allocation and seven vectors, and parsed all updated Rust files.");
