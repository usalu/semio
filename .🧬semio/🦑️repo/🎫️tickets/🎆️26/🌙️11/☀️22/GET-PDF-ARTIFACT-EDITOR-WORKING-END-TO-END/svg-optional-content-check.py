import json
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import xml.etree.ElementTree as ET

ticket=Path(__file__).parent
editor=Path(sys.argv[1])
export=(editor/"📤️export/🦀️.rs").read_text()
layers=(editor/"🧅️layers/🦀️.rs").read_text()
def snippet(source,header,indent=""):
    return re.search(r"^"+indent+header+r"[\s\S]+?^"+indent+r"\}",source,re.M)[0]
collector = ([snippet(export,r"struct PageTexts"),snippet(export,r"impl(?:<[^>]+>)? PageTexts")] if "struct PageTexts" in export
             else [snippet(export,r"fn text_objects(?:<[^>]+>)?\(")])
prelude=r'''
use std::collections::HashSet;
#[derive(Clone,Copy,PartialEq,Eq)]
enum ObjectKind{Annotation,Image,Text,Form}
#[derive(Clone)]
struct PageObject { kind:ObjectKind,text:String,ctm:[f64;6],quad:[(f64,f64);4],font_size:f64,start:usize,end:usize }
enum PdfOp {
    BeginMarkedContent {},
    BeginMarkedContentWithProperties {tag:String,properties:String},
    EndMarkedContent,
    Other,
}
trait PdfProgram {fn iter(&self)->std::slice::Iter<'_,PdfOp>;}
impl PdfProgram for Vec<PdfOp>{fn iter(&self)->std::slice::Iter<'_,PdfOp>{self.as_slice().iter()}}
struct PdfAnnotation{optional_content:Option<String>}
struct PdfImage{optional_content:Option<String>}
struct PdfPage { content:Vec<PdfOp>, objects:Vec<PageObject>, annotations:Vec<PdfAnnotation> }
struct PdfForm { content:Vec<PdfOp>, objects:Vec<PageObject>, optional_content:Option<String> }
pub struct PdfSnapshot { pages:Vec<PdfPage>, forms:Vec<PdfForm> }
impl PdfSnapshot{
    fn form(&self,id:&str)->Option<&PdfForm>{self.forms.get(id.parse::<usize>().ok()?)}
    fn image(&self,_:&str)->Option<&PdfImage>{None}
}
struct FontMeasurements<'a>(std::marker::PhantomData<&'a PdfSnapshot>);
impl<'a> FontMeasurements<'a>{fn new(_:&'a PdfSnapshot)->Self{Self(Default::default())}}
fn page_objects(_: &PdfSnapshot,_:usize,page:&PdfPage,_:&mut FontMeasurements<'_>)->Vec<PageObject>{page.objects.clone()}
fn form_objects(_: &PdfSnapshot,form:&PdfForm,_:&PageObject,_:[f64;6],_:&mut FontMeasurements<'_>)->Vec<PageObject>{form.objects.clone()}
#[derive(Clone,Copy)]
struct PageViewport;
impl PageViewport{fn point(self,x:f64,y:f64)->(f64,f64){(x,y)}}
fn escaped(text:&str)->&str{text}

struct Layers{properties:Vec<String>}
impl Layers{
    fn new(_: &PdfSnapshot,_:&str)->Self{Self {properties:vec!["Hide".into(),"Show".into()]}}
    fn hides_any(&self)->bool{true}
    fn marked(&self,group:&str)->Option<bool>{Some(self.shows(group))}
    fn shows(&self,group:&str)->bool{group!="Hide"}
    HIDDEN
    HIDES
}

fn item(kind:ObjectKind,text:&str,at:usize)->PageObject{
    PageObject{kind,text:text.into(),end:at,start:at,ctm:[0.0;6],font_size:10.0,quad:[(0.0,0.0),(14.0,0.0),(14.0,10.0),(0.0,10.0)]}
}
fn marked(group:&str)->PdfOp{PdfOp::BeginMarkedContentWithProperties {tag:"OC".into(),properties:group.into()}}
fn fixture()->PdfSnapshot{
    use PdfOp::{Other,EndMarkedContent};
    let forms=vec![
        PdfForm{optional_content:None,content:vec![Other,marked("Hide"),Other,EndMarkedContent],
            objects:vec![item(ObjectKind::Text,"FORMPUBLIC",0),item(ObjectKind::Text,"FORMPRIVATE",2)]},
        PdfForm{optional_content:Some("Hide".into()),content:vec![Other],objects:vec![item(ObjectKind::Text,"XOBJECTPRIVATE",0)]},
    ];
    let page=PdfPage{annotations:Vec::new(),
        content:vec![Other,marked("Hide"),Other,EndMarkedContent,marked("Show"),Other,EndMarkedContent,Other,Other],
        objects:vec![item(ObjectKind::Text,"PAGEPUBLIC",0),item(ObjectKind::Text,"PAGEPRIVATE",2),item(ObjectKind::Text,"GROUppUBLIC",5),
                     item(ObjectKind::Form,"0",7),item(ObjectKind::Form,"1",8)]};
    PdfSnapshot {pages:vec![page],forms}
}
fn main(){
   let snapshot=fixture();
   let output=std::env::args().nth(1).unwrap();
   if output=="svg" {print!("<svg>{}</svg>",text_overlay(&snapshot,0,PageViewport));}
   else {print!("{}",export_text(&snapshot,0..1));}
}
'''
prelude=prelude.replace("HIDDEN",snippet(layers,r"pub fn hidden_operators\(","    ")).replace("HIDES",snippet(layers,r"pub fn hides\(","    "))
fragments = [snippet(export,r"fn page_text_fragments\(")] if "fn page_text_fragments(" in export else []
buffer = []
buffer_name = "SvgBuffer" if "struct SvgBuffer" in export else "SvgTextBuffer"
if "struct " + buffer_name in export:
    prelude=prelude.replace("text_overlay(&snapshot,0,PageViewport)", "text_overlay(&snapshot,0,PageViewport,1024*1024).unwrap()")
    buffer = ["type Fault = String;\nenum PdfFault { SvgExportLimit }\nfn fault(message: &str) -> Fault { message.into() }\nfn refuse(_: PdfFault, message: &str) -> Fault { message.into() }",
        "#[derive(Default)]\n"+snippet(export,r"struct " + buffer_name), snippet(export,r"impl std::fmt::Write for " + buffer_name)]
visitors = [snippet(export,r"fn visit_page_texts(?:<[^>]+>)?\(")] if "fn visit_page_texts" in export else []
parts=[prelude,*collector,*visitors,*fragments,*buffer,snippet(export,r"fn page_texts(?:<[^>]+>)?\("),snippet(export,r"fn text_overlay\("),snippet(export,r"pub fn export_text\(")]
with tempfile.TemporaryDirectory(prefix="svg-optional-",dir=ticket/"🗑️generated") as directory:
    work=Path(directory)
    source=work/"optional.rs"
    source.write_text("\n".join(parts))
    result=work/("optional.exe" if sys.platform=="win32" else "optional")
    compiler=["rustup","run","nightly-2026-07-20","rustc","--edition=2021",str(source),"-Awarnings"]
    subprocess.run(compiler+["-O","-o",str(result)],check=True)
    subprocess.run(compiler+["--target","wasm32-wasip2","--crate-type=lib","--emit=metadata","-o",str(work/"optional.rmeta")],check=True)
    receipt=json.loads(subprocess.run([sys.executable,str(ticket/"svg-optional-content-oracle.py"),"fixture",str(work/"layers.pdf")],
                                     capture_output=True,check=True,text=True).stdout)
    actual=ET.fromstring(subprocess.run([str(result),"svg"],capture_output=True,check=True).stdout)
    assert sorted(text.text for text in actual.findall("text"))==receipt["visibleWords"],[text.text for text in actual.findall("text")]
    raw=subprocess.run([str(result),"text"],capture_output=True,check=True,text=True).stdout.split()
    assert sorted(raw)==receipt["allWords"],raw
print("Mounted SVG overlay excludes hidden page, nested form and XObject text; raw text and independent PDF oracles pass")
