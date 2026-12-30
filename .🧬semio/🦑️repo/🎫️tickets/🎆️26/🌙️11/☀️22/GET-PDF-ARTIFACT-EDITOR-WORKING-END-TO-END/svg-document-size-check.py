import json
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import xml.etree.ElementTree as ET

ticket = Path(__file__).parent
page = Path(sys.argv[1])
export = (page / "📤️export/🦀️.rs").read_text()
catalog = (page.parent / "📄️document/🚨️faults/🦀️.rs").read_text()
fault_enum = re.search(r"^#\[derive[^\n]*\n(?:pub enum PdfFault \{[\s\S]+?^\})", catalog, re.M)[0]
messages = re.search(r"^impl PdfFault \{[\s\S]+?^\}", catalog, re.M)[0]
builder = re.search(r"^struct SvgDocument \{[\s\S]+?^\}", export, re.M)[0]
methods = re.search(r"^impl SvgDocument \{[\s\S]+?^\}", export, re.M)[0]
shim = r'''
use std::ops::Index;
pub type Fault = String;
fn fault(detail: impl Into<String>) -> Fault { detail.into() }
fn refuse(kind: PdfFault, detail: impl Into<String>) -> Fault {
    format!("{}\n{}\n{}\n{}",kind.code(),kind.english(),kind.german(),detail.into())
}
struct ArtifactOutputChunks;
impl ArtifactOutputChunks {const MAXIMUM_TOTAL_BYTES:usize=512;}
#[derive(Clone, Copy)]
struct PageViewport([f64;4]);
impl PageViewport{fn clip_rect(&self)->[f64;4]{self.0}}
struct PageSheet(Vec<PageViewport>);
impl PageSheet{fn viewports(&self)->&[PageViewport]{&self.0}}
struct PdfSnapshot(Vec<usize>);
#[derive(Clone)]
struct Value{id:String,svg:String}
impl Value{fn as_str(&self)->Option<&str>{Some(&self.id)}}
impl Index<&str> for Value{
    type Output=Value;
    fn index(&self,_:&str)->&Self::Output{self}
}
struct Painted{objects:Vec<PaintedObject>}
struct PaintedObject{layers:Vec<Value>}
fn painted_pages(snapshot:&PdfSnapshot,sheet:&PageSheet,selection:&[usize],_:&str)->Vec<(PageViewport,Painted)>{
    selection.iter().map(|&page|(sheet.0[page],Painted{objects:vec![PaintedObject{layers:vec![Value{
        id:format!("p{page}:image"),
        svg:format!("<image href=\"data:img,{}\"/>","a".repeat(snapshot.0[page])),
    }]}]})).collect()
}
fn page_paper_layer(id:String,_:[f64;4])->Value{Value{id,svg:"<rect/>".into()}}
fn svg_layer(layer:&Value, definitions:&mut String, next:&mut usize,_:usize)->Result<String,Fault>{
    if layer.id.contains("image"){
        *next+=1;
        definitions.push_str("<clipPath/>");
    }
    Ok(layer.svg.clone())
}
fn text_overlay(_: &PdfSnapshot, page:usize,_:PageViewport,_:usize)->Result<String,Fault>{Ok(format!("<text>{page}</text>"))}
fn main(){
    let mut args=std::env::args().skip(1);
    let allowed=args.next().unwrap()=="yes";
    let counts=args.map(|arg|arg.parse::<usize>().unwrap()).collect::<Vec<_>>();
    let sheet=PageSheet((0..counts.len()).map(|page|PageViewport([0.0,100.0*page as f64,60.0,100.0])).collect());
    let snapshot=PdfSnapshot(counts);
    let mut doc=SvgDocument::new(&sheet,0..sheet.0.len()).unwrap();
    for page in 0..sheet.0.len(){
        if let Err(failure)=doc.draw(&snapshot,&sheet,page){
            assert!(!allowed);
            assert!(failure.contains("size limit"));
            let lines = failure.lines().collect::<Vec<_>>();
            assert_eq!(lines[0], "stdio.pdf.svg-export-limit");
            assert_eq!(lines[1], "The SVG is too large to download as one file. Export individual pages.");
            assert_eq!(lines[2], "Die SVG-Datei ist zu groß für einen einzelnen Download. Exportieren Sie einzelne Seiten.");
            return
        }
    }
    assert!(allowed,"expected a per-page SVG download limit admission");
    let output=doc.finish().unwrap();
    assert!(output.len()<=ArtifactOutputChunks::MAXIMUM_TOTAL_BYTES);
    print!("{output}");
}
'''
cases=json.loads((ticket/"svg-document-size-cases.json").read_text())
with tempfile.TemporaryDirectory(prefix="svg-limit-",dir=ticket/"🗑️generated") as d:
    work = Path(d)
    source = work / "limit.rs"
    source.write_text("\n".join([shim,fault_enum,messages,builder,methods]))
    out = work / ("limit.exe" if sys.platform=="win32" else "limit")
    rustc = ["rustup","run","nightly-2026-07-20","rustc","--edition=2021",str(source),"-Awarnings"]
    subprocess.run(rustc+["-O","-o",str(out)],check=True)
    subprocess.run(rustc+["--target","wasm32-wasip2","--crate-type=lib","--emit=metadata","-o",str(work/"limit.rmeta")],check=True)
    for counts, allowed in cases:
        args=[str(out),"yes" if allowed else "no",*map(str,counts)]
        got = subprocess.run(args,capture_output=True,check=True).stdout
        if allowed:
            parsed=ET.fromstring(got)
            ns={"s":"http://www.w3.org/2000/svg"}
            assert len(parsed.findall("s:defs/s:clipPath",ns))==len(counts)
            assert [int(node.text) for node in parsed.findall("s:text",ns)]==list(range(len(counts)))
            assert [len(node.attrib["href"])-9 for node in parsed.findall("s:image",ns)]==counts
            assert len(got)<=512
            if counts == [309]:
                assert len(got) == 512
        else:
            assert got==b""
print(f"{len(cases)} independent XML and exact download-bound cases")
