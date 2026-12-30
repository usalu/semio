from pathlib import Path
import json
import re
import subprocess
import sys
import tempfile
import xml.etree.ElementTree as ET

ticket = Path(__file__).parent
page = Path(sys.argv[1])
raster = (page / "📤️export/🦀️.rs").read_text()
cases = json.loads((ticket / "svg-clip-stack-cases.json").read_text())

helper = re.search(r"^fn clip_svg_layers\([\s\S]+?^\}", raster, re.M)
if helper:
    implementation = helper[0]
else:
    loop = re.search(r"^    for clip in clips \{[\s\S]+?^    \}", raster, re.M)[0]
    implementation = "fn clip_svg_layers(mut drawn:String, clips:Vec<String>, definitions:&mut String, next:&mut usize) -> Result<String,Fault> {\n" + loop + "\n    Ok(drawn)\n}"

driver = r'''

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};
struct MeasuredAllocator;
static LARGE_SIZE: AtomicUsize = AtomicUsize::new(0);
static LARGE_CALLS: AtomicUsize = AtomicUsize::new(0);
static REFUSE_LARGE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
#[global_allocator]
static TEST_ALLOCATOR: MeasuredAllocator = MeasuredAllocator;
unsafe impl GlobalAlloc for MeasuredAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        count(layout.size());
        if REFUSE_LARGE.load(Ordering::Relaxed) && layout.size()>=524288 {return std::ptr::null_mut()}
        unsafe {System.alloc(layout)}
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) { unsafe {System.dealloc(ptr,layout)} }
    unsafe fn realloc(&self, ptr: *mut u8, old: Layout, size: usize) -> *mut u8 {
        count(size);
        unsafe {System.realloc(ptr,old,size)}
    }
}
fn count(size:usize) {
    let threshold = LARGE_SIZE.load(Ordering::Relaxed);
    if threshold>0 && size>=threshold { LARGE_CALLS.fetch_add(1,Ordering::Relaxed); }
}
pub type Fault = String;
fn fault(detail: impl Into<String>) -> Fault { detail.into() }
fn main() {
    let args = std::env::args().skip(1).map(|x|x.parse::<usize>().unwrap()).collect::<Vec<_>>();
    let (mut clip_id, count) = (args[0], args[1]);
    let clips = (0..count).map(|i| format!("<rect x=\"{i}\" y=\"0\" width=\"4\" height=\"5\"/>")).collect();
    let mut defs = String::new();
    let payload = if args[2]==0 {"tests".into()} else {"A".repeat(args[2])};
    let layer = format!("<image href=\"data:image/png;base64,{payload}\" width=\"20\" height=\"30\"/>");
    LARGE_SIZE.store(args[2],Ordering::Relaxed);
    REFUSE_LARGE.store(args.get(3)==Some(&1),Ordering::Relaxed);
    let clipped = clip_svg_layers(layer, clips, &mut defs, &mut clip_id);
    REFUSE_LARGE.store(false,Ordering::Relaxed);
    LARGE_SIZE.store(0,Ordering::Relaxed);
    if args.get(3)==Some(&1) {
        assert!(clipped.is_err());
        assert_eq!(clip_id,args[0]);
        assert!(defs.is_empty());
        return;
    }
    let clipped = clipped.unwrap();
    assert_eq!(LARGE_CALLS.load(Ordering::Relaxed),usize::from(args[2]>0),"only one complete layer allocation");
    assert_eq!(clip_id,args[0]+args[1]);
    print!("<svg><defs>{defs}</defs>{clipped}</svg>");
}
'''
with tempfile.TemporaryDirectory(prefix="svg-clip-stack-",dir=ticket/"🗑️generated") as d:
    work = Path(d)
    source = work / "stack.rs"
    source.write_text(implementation + driver)
    out = work / ("stack.exe" if sys.platform=="win32" else "stack")
    rustc = ["rustup","run","nightly-2026-07-20","rustc","--edition=2021",str(source),"-Awarnings"]
    subprocess.run(rustc+["-O","-o",str(out)],check=True)
    subprocess.run(rustc+["--target","wasm32-wasip2","--crate-type=lib","--emit=metadata","-o",str(work/"stack.rmeta")],check=True)
    for first, count, body in cases:
        readback = subprocess.run([str(out),str(first),str(count),str(body)],check=True,capture_output=True).stdout
        svg = ET.fromstring(readback)
        assert [node.attrib["id"] for node in svg.find("defs")] == [f"c{key}" for key in range(first+1,first+count+1)]
        assert [node[0].attrib["x"] for node in svg.find("defs")] == [str(i) for i in range(count)]
        child = svg[1]
        for clip_id in range(first+count,first,-1):
            assert child.tag == "g" and len(child) == 1
            assert child.attrib["clip-path"] == f"url(#c{clip_id})"
            child = child[0]
        assert child.tag == "image" and child.attrib["href"] == "data:image/png;base64," + ("A"*body if body else "tests")
    subprocess.run([str(out),"4096","128","524288","1"],check=True)
print(f"{len(cases)} independent XML clip orders and stable image payloads")
