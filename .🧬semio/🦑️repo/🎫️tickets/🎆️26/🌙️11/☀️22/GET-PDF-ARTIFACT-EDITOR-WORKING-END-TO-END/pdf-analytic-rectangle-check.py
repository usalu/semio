import json
from pathlib import Path
import math
import re
import sqlite3
import subprocess
import sys
import tempfile

ticket = Path(__file__).parent
page = Path(sys.argv[1])
raster = (page / "🖼️page-picture/🦀️.rs").read_text()
cases = json.loads((ticket / "pdf-analytic-rectangle-cases.json").read_text())
width, height = cases["size"]

def exact(pattern):
    return re.search(pattern + r"[\s\S]+?^\}", raster, re.M)[0]

mask_impl = exact(r"^impl Mask \{").replace("        match &self.coverage {", "        SAMPLES.fetch_add(1, Ordering::Relaxed);\n        match &self.coverage {", 1)
parts = [
    re.search(r"^const SUBROWS:.*;", raster, re.M)[0],
    exact(r"^struct Mask \{"),
    mask_impl,
    exact(r"^struct Picture \{"),
    exact(r"^impl Picture \{"),
    exact(r"^struct BlendSpan \{"),
    exact(r"^impl BlendSpan \{"),
    exact(r"^fn mask_intersects\("),
]
if "enum MaskCoverage" in raster:
    parts.extend(exact(pattern) for pattern in [r"^enum MaskCoverage \{", r"^struct RectCoverage \{", r"^impl RectCoverage \{"])
else:
    parts.append(exact(r"^fn rect_coverage\("))

commands = []
with sqlite3.connect(":memory:") as db:
    for x0, y0, x1, y1 in cases["rectangles"]:
        pixels = db.execute("""
        with recursive xs(i) as (select 0 union all select i+1 from xs where i+1 < ?1),
            ys(j) as (select 0 union all select j+1 from ys where j+1 < ?2),
            subrow(offset) as (values (0.125), (0.375), (0.625), (0.875))
        select max(0.0, min(i+1, ?5)-max(i, ?3)) *
          (select count(*) / 4.0 from subrow where j+offset >= ?4 and j+offset < ?6)
        from ys cross join xs order by j,i
        """, (width,height,x0,y0,x1,y1)).fetchall()
        coords = [float(n) for n in (x0,y0,x1,y1)]
        values = [float(value) for (value,) in pixels]
        commands.append(f'expect({width}, {height}, {coords}, &{values});')
commands.append('expect_clip_frontier();')
commands.append(f'expect_no_allocation({cases["allocation"][0]}, {cases["allocation"][1]});')
prelude = r'''
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicBool, Ordering};
struct GeometryAllocator;
static SAMPLES: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static DENY: AtomicBool = AtomicBool::new(false);
#[global_allocator]
static ALLOC: GeometryAllocator = GeometryAllocator;
unsafe impl GlobalAlloc for GeometryAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if DENY.load(Ordering::Relaxed) { std::ptr::null_mut() } else { unsafe {System.alloc(layout)} }
    }
    unsafe fn dealloc(&self, p: *mut u8, layout: Layout) { unsafe {System.dealloc(p, layout)} }
}
type Point = (f64,f64);
type Contour = Vec<Point>;
#[derive(Debug)]
enum PageRasterError { Capacity }
fn expect(width: usize, height: usize, [left, top, right, bottom]: [f64;4], expected: &[f64]) {
    let edge = (left, (top+bottom)/2.0);
    let corners = [(left,top),(right,top),(right,bottom),(left,bottom)];
    let picture=Picture{width,height,pixels:vec![]};
    let generic = vec![corners[0], corners[1], corners[2], corners[3], edge];
    let dense = picture.coverage(&[generic], false).unwrap();
    let mut canvases: Vec<Vec<[f64;3]>> = Vec::new();
    for variant in [vec![corners[0], corners[1], corners[2], corners[3]], vec![corners[1], corners[0], corners[3], corners[2], corners[1]]] {
        let mask = picture.coverage(&[variant], true).unwrap();
        for (index, wanted) in expected.iter().enumerate() {
            let (x,y)=(index%width,index/width);
            assert!((mask.at(x,y)-wanted).abs()<4e-15, "independent area at {x},{y}");
            assert_eq!(mask.at(x,y).to_bits(), dense.at(x,y).to_bits(), "dense area at {x},{y}");
        }
        let base = vec![[0.64, 0.39, 0.19]; width*height];
        let paint = |x,y| Some([0.85, 0.21, 0.74, (x+y) as f64/31.0]);
        let mut canvas=Picture{width,height,pixels:base.clone()};
        let mut baseline=Picture{width,height,pixels:base};
        let mut span=BlendSpan::new();
        while !span.advance(&mut canvas, &mask, std::slice::from_ref(&dense), true, 3, paint).1 {}
        baseline.blend(&dense, std::slice::from_ref(&dense), true, paint);
        assert!(canvas.pixels.iter().zip(baseline.pixels).all(|(a,b)| a.map(f64::to_bits)==b.map(f64::to_bits)));
        assert_eq!(mask_intersects(&mask,std::slice::from_ref(&dense)), expected.iter().any(|area| *area>0.0));
        canvases.push(canvas.pixels);
    }
    assert_eq!(canvases[0],canvases[1]);
}
fn expect_clip_frontier() {
    let picture=Picture{width:128,height:127,pixels:vec![]};
    let rect=|x: f64,y: f64,right: f64,bottom: f64| {
        picture.coverage(&[vec![(x,y),(right,y),(right,bottom),(x,bottom)]],false).unwrap()
    };
    let fill=rect(1.0,1.0,126.0,115.0);
    let at_bottom=rect(100.0,110.0,128.0,126.0);
    let horizontal_gap=rect(127.0,110.0,128.0,125.0);
    let no_subrow=rect(30.0,32.01,80.0,32.07);
    let fractional=rect(5.0,10.7,21.5,10.99);
    for (clip, yes) in [(at_bottom,true),(horizontal_gap,false),(no_subrow,false),(fractional,true)] {
        SAMPLES.store(0,Ordering::Relaxed);
        assert_eq!(mask_intersects(&fill,std::slice::from_ref(&clip)),yes);
        assert_eq!(SAMPLES.load(Ordering::Relaxed),0,"analytic intersection should avoid visiting cells");
    }
    let tiny = rect(0.0,0.0,f64::from_bits(1),15.0);
    let covering = rect(0.0,0.0,5.0,15.0);
    assert!(!mask_intersects(&covering, std::slice::from_ref(&tiny)));
    let dense = picture.coverage(&[vec![(60.0,60.0),(126.0,60.0),(60.0,126.0)]], false).unwrap();
    let clip=rect(123.0,123.0,127.0,127.0);
    SAMPLES.store(0,Ordering::Relaxed);
    assert!(!mask_intersects(&fill,&[dense,clip]));
    assert!(SAMPLES.load(Ordering::Relaxed) <= 27, "mixed intersection only visits the common extent");
}
fn expect_no_allocation(width:usize, height:usize) {
    let picture = Picture { width,height,pixels:vec![] };
    let shape = vec![(0.0,0.0),(width as f64,0.0),(width as f64,height as f64),(0.0,height as f64)];
    DENY.store(true,Ordering::Relaxed);
    let coverage = picture.coverage(std::slice::from_ref(&shape),false);
    DENY.store(false,Ordering::Relaxed);
    let coverage = coverage.expect("a full-page rectangle must not allocate a dense mask");
    assert_eq!(coverage.at(width-1,height-1),1.0);
    assert_eq!(coverage.at(width,height-1),0.0);
}
'''
unit = "\n".join([prelude, *parts, "fn main() {", *commands, "}"])
with tempfile.TemporaryDirectory(prefix="rect-mask-", dir=ticket / "🗑️generated") as directory:
    work = Path(directory)
    source = work / "rect_mask.rs"
    source.write_text(unit)
    out = work / ("rect.exe" if sys.platform=="win32" else "rect")
    compiler = ["rustup", "run", "nightly-2026-07-20", "rustc", "--edition=2021", "-Awarnings", str(source)]
    subprocess.run(compiler + ["-O", "-o", str(out)], check=True)
    subprocess.run([str(out)], check=True)
    subprocess.run(compiler + ["--target", "wasm32-wasip2", "--crate-type=lib", "--emit=metadata", "-o", str(work / "rect.rmeta")], check=True)

print(f'{len(cases["rectangles"])} geometry cases matched SQLite and dense mask compositing; {math.prod(cases["allocation"]):,} rectangle samples with allocator disabled')
