from pathlib import Path
import json, re, sqlite3, subprocess, sys, tempfile

ticket = Path(__file__).parent
export = (Path(sys.argv[1]) / "📤️export/🦀️.rs").read_text()
expected_phase = sys.argv[2] if len(sys.argv) > 2 else "optimized"
text = export[export.index("pub fn export_text("):export.index("/// 🫥️ The words of page")]
if "fn page_text_fragments(" in export:
    start = export.index("fn page_text_fragments(")
    text = export[start:export.index("/// 🫥️ The words of page")]
worker = export[export.index("struct TextExport {"):export.index("struct SvgPrint {")]
if expected_phase == "baseline":
    baseline = (ticket / "text-export-output-prechange.rs").read_text()
    text, worker = baseline.split("struct TextExport {", 1)
    worker = "struct TextExport {" + worker
cases = json.loads((ticket / "text-export-output-cases.json").read_text())

def string(value):
    return json.dumps(value, ensure_ascii=False).replace("\\f",r"\u{c}")

neutral = []
with sqlite3.connect(":memory:") as sql:
    for case in cases:
        pages = ",".join("page(vec!["+",".join(f"({float(y)}, {float(size)}, {string(words)})" for y,size,words in page)+"])" for page in case["pages"])
        selected = json.dumps(case["selected"])
        expected = case["text"]
        (size,) = sql.execute("SELECT length(CAST(? AS BLOB))", (expected,)).fetchone()
        neutral.append(f"check(PdfSnapshot {{ pages: vec![{pages}] }}, &{selected}, {string(expected)}, {size});")

shim = r"""
use std::{alloc::{GlobalAlloc, Layout, System}, cell::RefCell, marker::PhantomData, sync::atomic::{AtomicBool,AtomicUsize,Ordering::Relaxed}};
struct Measure;
static ACTIVE:AtomicBool=AtomicBool::new(false);
static LARGE:AtomicUsize=AtomicUsize::new(0);
unsafe impl GlobalAlloc for Measure {
    unsafe fn alloc(&self, layout:Layout)->*mut u8 {
        if ACTIVE.load(Relaxed) && layout.size()>=256*1024 { LARGE.fetch_add(1,Relaxed); }
        unsafe {System.alloc(layout)}
    }
    unsafe fn dealloc(&self, ptr:*mut u8, layout:Layout) {unsafe {System.dealloc(ptr,layout)}}
}
#[global_allocator]
static ALLOC:Measure=Measure;
type Fault = &\x27static str;
fn fault(value:&\x27static str)->Fault{value}
struct PdfSnapshot { pages: Vec<PdfPage> }
struct PdfPage { values: RefCell<Vec<PageObject>>, take: bool }
#[derive(Clone)]
struct PageObject { text: String, quad: [(f64,f64);4], font_size:f64 }
struct FontMeasurements<\x27a>(PhantomData<&\x27a PdfSnapshot>);
impl<\x27a> FontMeasurements<\x27a>{ fn new(_: &\x27a PdfSnapshot)->Self{Self(PhantomData)} }
fn page_texts(_: &PdfSnapshot,_:usize,p:&PdfPage,_:&mut FontMeasurements<\x27_>,_:Option<&()>)->Vec<PageObject>{
    if p.take { std::mem::take(&mut *p.values.borrow_mut()) } else {p.values.borrow().clone()}
}
struct OutputFile { name:String, mime_type:&\x27static str, bytes:Vec<u8> }
fn page_number(i:usize)->usize{i+1}
fn page(values:Vec<(f64,f64,&str)>)->PdfPage{
    let values=values.into_iter().map(|(y,font_size,text)|PageObject{text:text.to_owned(),quad:[(0.0,y);4],font_size}).collect();
    PdfPage{values:RefCell::new(values),take:false}
}
fn check(snapshot:PdfSnapshot, picks:&[usize], text:&str, maximum:usize){
    let mut work=TextExport::new(picks.to_vec());
    for (i, _) in picks.iter().enumerate(){
        let output=work.advance(&snapshot,maximum).unwrap();
        assert_eq!(output.is_some(),i+1==picks.len());
        if let Some(file)=output {
            assert_eq!(file.bytes,text.as_bytes());
            assert_eq!(file.mime_type,"text/plain");
            assert_eq!(file.name,if let [page]=picks{format!("page-{}.txt",page+1)}else{"document.txt".into()});
        }
    }
    let mut refused=TextExport::new(picks.to_vec());
    for _ in 1..picks.len(){assert!(refused.advance(&snapshot,maximum-1).unwrap().is_none());}
    let saved=refused.body.clone();
    assert!(refused.advance(&snapshot,maximum-1).is_err());
    assert_eq!(refused.body,saved);
}
fn large(maximum:usize)->(usize,bool){
    let sample=PdfPage{values:RefCell::new(vec![PageObject{text:"x".repeat(512*1024),quad:[(0.0,0.0);4],font_size:10.0}]),take:true};
    let snapshot=PdfSnapshot{pages:vec![sample]};
    let mut work=TextExport::new(vec![0]);
    LARGE.store(0,Relaxed); ACTIVE.store(true,Relaxed);
    let output=work.advance(&snapshot,maximum);
    ACTIVE.store(false,Relaxed);
    if let Ok(Some(ref file))=output {
        assert_eq!(file.bytes.len(),512*1024+1);
        assert_eq!(file.bytes[512*1024],b\x27\n\x27);
    }
    (LARGE.load(Relaxed),output.is_ok())
}
fn main(){
    NEUTRAL
    let accepted=large(512*1024+1);
    let refused=large(512*1024);
    assert_eq!((accepted.1,refused.1),(true,false));
    println!("large output allocations accepted={} refused={}",accepted.0,refused.0);
    assert_eq!((accepted.0,refused.0),(1,0));
}
""".replace(r"\x27",chr(39)).replace("NEUTRAL", "\n".join(neutral))

with tempfile.TemporaryDirectory(prefix="text-export-output-",dir=ticket/"🗑️generated") as directory:
    out=Path(directory)
    src=out/"test.rs"
    src.write_text(shim+text+worker)
    rustc=["rustup","run","nightly-2026-07-20","rustc","--edition=2021","-Awarnings",str(src)]
    binary=out/("test.exe" if sys.platform=="win32" else "test")
    subprocess.run(rustc+["-o",str(binary)],check=True)
    result=subprocess.run([str(binary)],text=True,capture_output=True)
    print(result.stdout.strip())
    if expected_phase=="baseline":
        assert result.returncode!=0 and "large output allocations accepted=4 refused=3" in result.stdout and "(4, 3)" in result.stderr,result.stderr
        print("Old exact source preserved bytes but made three large output allocations before enforcing the known size bound")
    else:
        assert result.returncode==0,result.stderr
        subprocess.run(rustc+["--target","wasm32-wasip2","--crate-type=lib","--emit=metadata","-o",str(out/"proof.rmeta")],check=True)
        print("Mounted native output, independent UTF-8 byte lengths and one-short atomic controls passed; WASI metadata compiled")
