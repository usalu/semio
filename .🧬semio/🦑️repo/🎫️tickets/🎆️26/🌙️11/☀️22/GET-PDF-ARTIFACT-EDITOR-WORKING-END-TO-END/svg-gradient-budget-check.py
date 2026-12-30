from pathlib import Path
import subprocess,tempfile,sys,hashlib,xml.etree.ElementTree as ET
root=Path(__file__).parent
for p in (root/'🗑️generated'/'oracle-venv').glob('lib/python*/site-packages'):sys.path.insert(0,str(p))
import fitz
p=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/📤️export/🦀️.rs")
live=p.read_text();mounted='--mounted' in sys.argv;candidate=live if mounted else (root/'🗑️generated'/'svg-gradient-budget.rs').read_text()
def piece(s,a,b):
 assert s.count(a)==1 and s.count(b)==1,(a,b)
 return s[s.index(a):s.index(b)]
old_rgb=(root/'svg-rgb-prebound.rs').read_text();assert hashlib.sha256(old_rgb.encode()).hexdigest()=='c2bb253a52924399ceb8fbf62c17859e473fd3aaa3f0afbc809a37c760fbed68'
functions=piece(candidate,'fn number(', 'struct SvgColor')+old_rgb.replace('fn rgb(', 'fn old_rgb(')+piece(candidate,'struct SvgColor', 'struct SvgPoint')
buffer=piece(live,'#[derive(Default)]\nstruct SvgBuffer', '/// 🫥️ The visible words')
helper=piece(candidate,'fn svg_gradient(', 'struct SvgGlyphPoint' if 'struct SvgGlyphPoint' in candidate else '/// 🖌️ One canvas layer')
old_clip=(root/'svg-clips-pregradient-snippet.rs').read_text();assert hashlib.sha256(old_clip.encode()).hexdigest()=='b6f25d43782859adc027da55cf651d15e1775b71d6cf0e18e377897fa8d36b66'
assert old_clip == piece(candidate,'fn svg_clips(', 'fn svg_gradient(')
assert 'svg_gradient(fill, stops, id, maximum)?' in candidate
assert candidate.count('let (color, alpha) = rgb(&fill["color"]);')==1
assert candidate.count('let (color, alpha) = rgb(&stroke["color"]);')==1
assert candidate.count('let (color, alpha) = rgb(&stop["color"]);')==1
old_lines=(root/'svg-gradient-prebound-snippet.rs').read_text();assert hashlib.sha256(old_lines.encode()).hexdigest()=='67e1e7fa55226d047a1181163e8eeb717862fd73809599b6ab710a7df63ba83d'
old='fn old_gradient(fill:&Value,stops:&[Value],next:&mut usize)->String {let mut definitions=String::new();\n'+old_lines.replace('rgb(', 'old_rgb(')+'\ndefinitions}\n'
start=candidate.index('        let id = next.checked_add(1)',candidate.index('fn svg_layer('));end=candidate.index('        paint.push_str(',start)
apply='fn apply_gradient(fill:&Value,stops:&[Value],next:&mut usize,definitions:&mut String,maximum:usize)->Result<(),Fault>{\n'+candidate[start:end]+'\nOk(())}\n'
prefix=(root/'svg-path-write-driver.rs').read_text().split('// @ACTUAL@')[0]
prefix=prefix.replace('fn index(&self,k:&str)->&Value{','fn index(&self,k:&str)->&Value{if k=="color" { COLORS.fetch_add(1,Ordering::Relaxed); }')
stub="""
static COLORS:AtomicUsize=AtomicUsize::new(0);
#[derive(Debug,PartialEq)] struct Fault(&'static str);
enum PdfFault{SvgExportLimit}
fn refuse(_:PdfFault,_:&str)->Fault{Fault("limit")}
fn fault(_:&str)->Fault{Fault("memory")}
"""
test=r"""
fn n(x:f64)->Value{Value::Number(x)}fn a(v:Vec<Value>)->Value{Value::Array(v)}fn o(v:Vec<(&'static str,Value)>)->Value{Value::Object(v)}
fn stop(offset:f64,r:f64,g:f64,b:f64)->Value{o(vec![("offset",n(offset)),("color",a(vec![n(r),n(g),n(b),n(1.)]))])}
fn main(){
 let fill=o(vec![("x1",n(0.)),("y1",n(0.)),("x2",n(100.)),("y2",n(0.))]);let stops=vec![stop(0.,1.,0.,0.),stop(1.,0.,0.,1.)];let mut id=7;
 let old=old_gradient(&fill,&stops,&mut id);let candidate=svg_gradient(&fill,&stops,7,old.len()).unwrap();assert_eq!(candidate,old);assert_eq!(svg_gradient(&fill,&stops,7,old.len()-1).unwrap_err(),Fault("limit"));
 let mut saved="prior".to_string();let mut saved_id=6;assert_eq!(apply_gradient(&fill,&stops,&mut saved_id,&mut saved,old.len()-1).unwrap_err(),Fault("limit"));assert_eq!(saved,"prior");assert_eq!(saved_id,6);apply_gradient(&fill,&stops,&mut saved_id,&mut saved,old.len()).unwrap();assert_eq!(saved_id,7);assert_eq!(saved,format!("prior{old}"));
 let colors=vec![a(vec![n(-1.),n(0.5),n(2.),n(0.25)]),a(vec![n(f64::NAN),n(0.003),n(0.999)]),a(vec![])];for color in &colors{let (old_color,old_alpha)=old_rgb(color);let (new_color,new_alpha)=rgb(color);let old_fill=format!(" fill=\"{old_color}\" fill-opacity=\"{old_alpha}\"");let old_stroke=format!(" stroke=\"{old_color}\" stroke-opacity=\"{old_alpha}\"");let new_fill=format!(" fill=\"{new_color}\" fill-opacity=\"{new_alpha}\"");let new_stroke=format!(" stroke=\"{new_color}\" stroke-opacity=\"{new_alpha}\"");assert_eq!(old_fill,new_fill);assert_eq!(old_stroke,new_stroke);let mut out=String::with_capacity(256);CALLS.store(0,Ordering::Relaxed);ENABLED.store(true,Ordering::Relaxed);std::fmt::write(&mut out,format_args!("{new_color}")).unwrap();ENABLED.store(false,Ordering::Relaxed);assert_eq!(CALLS.load(Ordering::Relaxed),0);assert_eq!(out,old_color);}
 let strange=vec![stop(-0.,-1.,2.,f64::NAN),stop(1.5,0.5,1.1,-3.)];assert_eq!(old_gradient(&fill,&strange,&mut id),svg_gradient(&fill,&strange,7,10000).unwrap());
 let many=(0..100_000).map(|_|stop(0.,1.,0.,0.)).collect::<Vec<_>>();let end_first=old.find("/>").unwrap()+2;COLORS.store(0,Ordering::Relaxed);assert_eq!(svg_gradient(&fill,&many,7,end_first-1).unwrap_err(),Fault("limit"));assert_eq!(COLORS.load(Ordering::Relaxed),1);
 let xml=format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"100\" height=\"10\"><defs>{candidate}</defs><rect width=\"100\" height=\"10\" fill=\"url(#g7)\"/></svg>");std::fs::write(std::env::args_os().nth(1).unwrap(),xml).unwrap();println!("gradient exact={} one-short rejects; first stop refused before 99999 later stops",old.len());
}
"""
with tempfile.TemporaryDirectory(prefix='svg-gradient-budget-',dir=root/'🗑️generated') as d:
 d=Path(d);source=d/'main.rs';exe=d/'test';out=d/'gradient.svg';source.write_text(prefix+stub+functions+buffer+old+helper+apply+test);subprocess.run(['rustup','run','nightly-2026-07-20','rustc','--edition=2021','-C','opt-level=2','-A','warnings',str(source),'-o',str(exe)],check=True);subprocess.run([str(exe),str(out)],check=True)
 (root/'🗑️generated'/'svg-gradient-candidate.svg').write_bytes(out.read_bytes())
 doc=fitz.open(stream=out.read_bytes(),filetype='svg');pdf=fitz.open(stream=doc.convert_to_pdf(),filetype='pdf');pix=pdf[0].get_pixmap(alpha=False)
 def rgb(x):return tuple(pix.samples[(5*pix.width+x)*pix.n:(5*pix.width+x)*pix.n+3])
 left,right=rgb(10),rgb(90);tree=ET.parse(out);ns={'s':'http://www.w3.org/2000/svg'};gradient=tree.getroot().find('s:defs/s:linearGradient',ns);assert gradient.attrib['x2']=='100';assert [item.attrib['stop-color'] for item in gradient]==['#ff0000','#0000ff'];print('MuPDF gradient pixels',left,right,'(renderer control: black); XML independently confirms stop colors')
