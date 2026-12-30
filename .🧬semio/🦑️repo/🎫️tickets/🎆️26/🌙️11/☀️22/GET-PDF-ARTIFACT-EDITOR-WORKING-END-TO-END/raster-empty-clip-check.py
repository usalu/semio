from pathlib import Path
import subprocess,tempfile,re,sys
root=Path(__file__).parent
for p in (root/'🗑️generated'/'oracle-venv').glob('lib/python*/site-packages'):sys.path.insert(0,str(p))
from PIL import Image,ImageDraw,ImageChops
p=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page")
s=(p/'🖼️page-picture/🦀️.rs').read_text();export=(p/'📤️export/🦀️.rs').read_text();assert 'painted.max(1)' in export
old=(root/'🗑️generated/raster-empty-clip-old.rs').read_text();fast=(root/'🗑️generated/raster-empty-clip-fast.rs').read_text();narrow=(root/'🗑️generated/raster-empty-clip-narrow.rs').read_text();assert old==re.search(r'^    fn prepare_layer<S>\([\s\S]+?^    \}',s,re.M)[0]
types=s[s.index('struct Mask {'):s.index('impl Picture {')];rect=re.search(r'^impl RectCoverage \{[\s\S]+?^\}',s,re.M)[0];subrows=re.search(r'^const SUBROWS: usize = \d+;',s,re.M)[0]
coverage=re.search(r'^    fn coverage\([\s\S]+?^    \}',s,re.M)[0];blend=re.search(r'^    fn blend\([\s\S]+?^    \}',s,re.M)[0];span=s[s.index('struct BlendSpan {'):s.index('impl RectCoverage')];intersects=re.search(r'^fn image_intersects\([\s\S]+?^\}',s,re.M)[0]
mask_intersects=s[s.index('fn mask_intersects('):s.index('struct Picture {')]
prefix=(root/'svg-path-write-driver.rs').read_text().split('// @ACTUAL@')[0].removeprefix('//! 🧪 Test-only Value model and allocation observer; serializer bodies are extracted separately.\n')
stub=r"""
impl Value{fn is_object(&self)->bool{matches!(self,Self::Object(_))}}
impl PartialEq<&str> for Value{fn eq(&self,s:&&str)->bool{self.as_str()==Some(*s)}}
const PDF_IDENTITY_MATRIX:[f64;6]=[1.,0.,0.,1.,0.,0.];
static SHAPES:AtomicUsize=AtomicUsize::new(0);static GLYPHS:AtomicUsize=AtomicUsize::new(0);static STOPS:AtomicUsize=AtomicUsize::new(0);static CLIPS:AtomicUsize=AtomicUsize::new(0);static DECODES:AtomicUsize=AtomicUsize::new(0);
fn numbers<const N:usize>(_:&Value)->Option<[f64;N]>{None}fn apply(_:[f64;6],x:f64,y:f64)->Point{(x,y)}fn invert(m:[f64;6])->Option<[f64;6]>{Some(m)}
fn color(v:&Value)->Option<[f64;4]>{if v.is_array(){Some([1.,0.,0.,1.])}else{None}}
fn stops(v:&Value)->Vec<(f64,[f64;4])>{STOPS.fetch_add(1,Ordering::Relaxed);if v["stops"].is_array(){vec![(0.,[1.,0.,0.,1.])]}else{Vec::new()}}fn along(_:&[(f64,[f64;4])],_:f64)->[f64;4]{[1.,0.,0.,1.]}
fn contours(_:&Value,_:&dyn Fn(f64,f64)->Point)->Result<Vec<Contour>,PageRasterError>{SHAPES.fetch_add(1,Ordering::Relaxed);Ok(vec![vec![(0.,0.),(10.,0.),(10.,10.),(0.,10.)]])}
fn glyph_segments(_:&Value)->Vec<Value>{GLYPHS.fetch_add(1,Ordering::Relaxed);Vec::new()}fn word_bars(_:&Value,_:&dyn Fn(f64,f64)->Point,_:[f64;6])->Vec<Contour>{Vec::new()}
struct Pen;impl Pen{fn of(_:&Value,_:f64)->Self{Self}fn outline(&self,v:Vec<Contour>,_:[f64;4])->Result<Vec<Contour>,PageRasterError>{Ok(v)}}
struct PageRaster{picture:Picture,left:f64,top:f64,scale:f64,scale_x:f64,scale_y:f64,glyphs:bool}
struct PageImageGeometry{mask:Mask,clips:Vec<Mask>,inverse:[f64;6],origin:[f64;2],scale:[f64;2],size:[f64;2],opacity:f64,multiply:bool,span:BlendSpan}
fn square(x:f64,y:f64,w:f64,h:f64)->Contour{vec![(x,y),(x+w,y),(x+w,y+h),(x,y+h)]}
fn clipping(p:&Picture,layer:&Value,_:&dyn Fn(f64,f64)->Point)->Result<Vec<Mask>,PageRasterError>{CLIPS.fetch_add(1,Ordering::Relaxed);match layer["clipCase"].as_str().unwrap_or(""){"bad"=>Err(PageRasterError::Capacity),"disjoint"=>Ok(vec![p.coverage(&[square(0.,0.,4.,4.)],false)?,p.coverage(&[square(8.,8.,4.,4.)],false)?]),"partial"=>Ok(vec![p.coverage(&[square(5.,0.,7.,12.)],false)?]),_=>Ok(Vec::new())}}
"""
test=r"""
fn object(v:Vec<(&'static str,Value)>)->Value{Value::Object(v)}fn layer(case:&'static str)->Value{object(vec![("clipCase",Value::String(case)),("segments",Value::Array(vec![])),("fill",object(vec![("color",Value::Array(vec![]))]))])}
fn raster()->PageRaster{PageRaster{picture:Picture{width:12,height:12,pixels:vec![[1.;3];144]},left:0.,top:0.,scale:1.,scale_x:1.,scale_y:1.,glyphs:false}}
fn no_decode(_:Option<&str>)->Result<Option<()>,PageRasterError>{DECODES.fetch_add(1,Ordering::Relaxed);Err(PageRasterError::ImageUnsupported)}
fn main(){
 let mut a=raster();let mut b=raster();SHAPES.store(0,Ordering::Relaxed);let old=a.prepare_layer(&layer("disjoint"),true,no_decode).unwrap().0;let old_shapes=SHAPES.load(Ordering::Relaxed);SHAPES.store(0,Ordering::Relaxed);let new=b.prepare_layer_fast(&layer("disjoint"),true,no_decode).unwrap().0;assert_eq!((old,new),(100,0));assert_eq!((old_shapes,SHAPES.load(Ordering::Relaxed)),(1,0));assert_eq!(a.picture.pixels,b.picture.pixels);assert!(a.picture.pixels.iter().all(|p|*p==[1.;3]));
 let text=object(vec![("clipCase",Value::String("disjoint")),("text",object(vec![("content",Value::String("A"))])),("fill",object(vec![("color",Value::Array(vec![]))]))]);for mode in [false,true] {let mut r=raster();r.glyphs=true;GLYPHS.store(0,Ordering::Relaxed);let result=if mode{r.prepare_layer_fast(&text,true,no_decode)}else{r.prepare_layer(&text,true,no_decode)}.unwrap();assert_eq!(result.0,if mode{0}else{100});assert_eq!(GLYPHS.load(Ordering::Relaxed),if mode{0}else{1});}
 let gradient=object(vec![("clipCase",Value::String("disjoint")),("segments",Value::Array(vec![])),("fill",object(vec![("stops",Value::Array(vec![]))]))]);for mode in [false,true] {let mut r=raster();STOPS.store(0,Ordering::Relaxed);let result=if mode{r.prepare_layer_fast(&gradient,true,no_decode)}else{r.prepare_layer(&gradient,true,no_decode)}.unwrap();assert_eq!(result.0,if mode{0}else{100});assert_eq!(STOPS.load(Ordering::Relaxed),if mode{0}else{1});}
 let mut a=raster();let mut b=raster();let old=a.prepare_layer(&layer("partial"),true,no_decode).unwrap().0;let new=b.prepare_layer_fast(&layer("partial"),true,no_decode).unwrap().0;assert_eq!((old,new),(100,100));assert_eq!(a.picture.pixels,b.picture.pixels);let bits=a.picture.pixels.iter().map(|p|if *p==[1.,0.,0.] {'1'} else {'0'}).collect::<String>();println!("partial={bits}");
 for mode in [false,true] {let mut r=raster();SHAPES.store(0,Ordering::Relaxed);let result=if mode{r.prepare_layer_fast(&layer("bad"),true,no_decode)}else{r.prepare_layer(&layer("bad"),true,no_decode)};assert!(matches!(result,Err(PageRasterError::Capacity)));assert_eq!(SHAPES.load(Ordering::Relaxed),0);}
 let image=object(vec![("clipCase",Value::String("disjoint")),("image",object(vec![("src",Value::String("data:image/jpeg;base64,bad"))])),("width",Value::Number(10.)),("height",Value::Number(10.))]);for mode in [false,true] {let mut r=raster();DECODES.store(0,Ordering::Relaxed);let result=if mode{r.prepare_layer_fast(&image,true,no_decode)}else{r.prepare_layer(&image,true,no_decode)}.unwrap();assert_eq!(result.0,0);assert!(result.1.is_none());assert_eq!(DECODES.load(Ordering::Relaxed),0);}
 let image=object(vec![("image",object(vec![("src",Value::String("data:image/jpeg;base64,bad"))])),("width",Value::Number(10.)),("height",Value::Number(10.))]);for mode in [false,true] {let mut r=raster();r.left = -20.0;DECODES.store(0,Ordering::Relaxed);let result=if mode{r.prepare_layer_fast(&image,true,no_decode)}else{r.prepare_layer(&image,true,no_decode)}.unwrap();assert!(result.1.is_none());assert_eq!(DECODES.load(Ordering::Relaxed),0);}
 let image=object(vec![("image",object(vec![("src",Value::String("data:image/jpeg;base64,bad"))])),("width",Value::Number(10.)),("height",Value::Number(10.))]);for mode in [false,true] {let mut r=raster();let result=if mode{r.prepare_layer_fast(&image,true,no_decode)}else{r.prepare_layer(&image,true,no_decode)};assert!(matches!(result,Err(PageRasterError::ImageUnsupported)));}
 let skipped=object(vec![("clipCase",Value::String("disjoint")),("image",object(vec![("src",Value::String("data:image/jpeg;base64,bad"))])),("width",Value::Number(10.)),("height",Value::Number(10.)),("fill",object(vec![("stops",Value::Array(vec![]))]))]);
 for mode in [false,true] {let mut r=raster();STOPS.store(0,Ordering::Relaxed);DECODES.store(0,Ordering::Relaxed);let result=if mode{r.prepare_layer_narrow(&skipped,true,no_decode)}else{r.prepare_layer(&skipped,true,no_decode)}.unwrap();assert_eq!(result.0,0);assert!(result.1.is_none());assert_eq!(DECODES.load(Ordering::Relaxed),0);assert_eq!(STOPS.load(Ordering::Relaxed),if mode{0}else{1});}
 let mut r=raster();assert!(matches!(r.prepare_layer_narrow(&layer("bad"),true,no_decode),Err(PageRasterError::Capacity)));
 let mut r=raster();assert_eq!(r.prepare_layer_narrow(&layer("disjoint"),true,no_decode).unwrap().0,100);
 assert_eq!(100usize.max(1),100);assert_eq!(0usize.max(1),1);println!("invisible old visited=100 fast visited=0; PageDraft charges 100 versus 1");
}
"""
with tempfile.TemporaryDirectory(prefix='raster-empty-clip-',dir=root/'🗑️generated') as d:
 d=Path(d);rs=d/'main.rs';exe=d/'test';rs.write_text('type Point=(f64,f64);type Contour=Vec<Point>;\n'+prefix+subrows+types+rect+span+intersects+stub+'\nimpl Picture {\n'+coverage+blend+'\n}\n'+'\nimpl PageRaster {\n'+old+fast+narrow+'\n}\n'+test);subprocess.run(['rustup','run','nightly-2026-07-20','rustc','--edition=2021','-C','opt-level=1','-A','warnings',str(rs),'-o',str(exe)],check=True);out=subprocess.run([str(exe)],check=True,capture_output=True,text=True).stdout;print(out.strip());bits=next(x.removeprefix('partial=') for x in out.splitlines() if x.startswith('partial='))
 shape=Image.new('L',(12,12));ImageDraw.Draw(shape).rectangle((0,0,9,9),fill=255);clip=Image.new('L',(12,12));ImageDraw.Draw(clip).rectangle((5,0,11,11),fill=255);expected=''.join('1' if v else '0' for v in ImageChops.multiply(shape,clip).get_flattened_data());assert bits==expected;print('Pillow independently confirms partial aligned clipped pixels')
