import json
from pathlib import Path
import re
import sqlite3
import subprocess
import sys
import tempfile

ticket = Path(__file__).parent
editor = Path(sys.argv[1])
spread=(editor/"🔭️view/📖️spread/🦀️.rs").read_text()
view=(editor/"🔭️view/🦀️.rs").read_text()
viewport=(editor/"🧭️geometry/🧭️coordinates/🦀️.rs").read_text()
cases=json.loads((ticket/"pdf-page-sheet-column-cases.json").read_text())

def snippet(source,header,indent=""):
    return re.search(r"^"+indent+header+r"[\s\S]+?^"+indent+r"\}",source,re.M)[0]

arranged=snippet(spread,r"pub fn arranged\(","    ")
baseline=arranged.replace("pub fn arranged","fn baseline_arranged",1)
fast=re.search(r"^        if !layout.spread \{[\s\S]+?^        \}\n",baseline,re.M)
if fast:
    baseline=baseline[:fast.start()]+baseline[fast.end():]
parts = [
    re.search(r"^const PAGE_GAP: f64 = .*;$",view,re.M)[0],
    snippet(spread,r"pub fn row_of\("),snippet(spread,r"pub fn page_rects\("),snippet(spread,r"pub fn unplaced_viewport\("),
    snippet(spread,r"pub struct PageSheet"),"impl PageSheet {",arranged,baseline,"}",
    "#[derive(Clone,Copy)]",snippet(viewport,r"pub struct PageViewport"),snippet(viewport,r"impl PageViewport"),snippet(viewport,r"pub fn visible_page_box\("),
]
def rect_literal(r):
    return "["+",".join(repr(float(n)) for n in r)+"]"
db=sqlite3.connect(":memory:")
db.execute("create table size (ordinal integer, width real, height real)")
inputs=[]
for index,(media,crop,rotate,unit) in enumerate(cases):
    dims=db.execute("""
        with boxes as (select min(?1,?3) as left, min(?2,?4) as bottom,
                              max(?1,?3) as right, max(?2,?4) as top),
        cut as (select max(left,min(?5,?7)) as l,max(bottom,min(?6,?8)) as b,
                       min(right,max(?5,?7)) as r,min(top,max(?6,?8)) as t from boxes),
        visible as (select case when r>l and t>b then r-l else right-left end as w,
                           case when r>l and t>b then t-b else top-bottom end as h
                           from boxes cross join cut)
        select (case when abs(?9)%180=90 then h else w end)*case when ?10>0 then ?10 else 1 end,
               (case when abs(?9)%180=90 then w else h end)*case when ?10>0 then ?10 else 1 end from visible
        """, (*media,*(crop or media),rotate,unit)).fetchone()
    db.execute("insert into size values(?,?,?)",(index,*dims))
    optional=f"Some({rect_literal(crop)})" if crop is not None else "None"
    inputs.append(f"PdfPage{{media_box:{rect_literal(media)},crop_box:{optional},rotate:{rotate},user_unit:Some({float(unit)!r})}}")
gap=float(re.search(r"= ([0-9.]+);",parts[0])[1])
expected=[rect_literal(row) for row in db.execute("""
select 0.0, coalesce(sum(height+?) over(order by ordinal rows between unbounded preceding and 1 preceding),0.0),
       width,height from size order by ordinal
""",(gap,))]

prelude=r'''
use std::alloc::{GlobalAlloc, Layout, System};
use std::ops::Range;
use std::sync::atomic::{AtomicBool,AtomicUsize,Ordering};
struct ViewportAllocator;
static OBSERVE:AtomicBool=AtomicBool::new(false);
static LARGE:AtomicUsize=AtomicUsize::new(0);
#[global_allocator]
static ALLOC:ViewportAllocator=ViewportAllocator;
unsafe impl GlobalAlloc for ViewportAllocator {
    unsafe fn alloc(&self,l:Layout)->*mut u8 {
        if l.size()>=4096 && OBSERVE.load(Ordering::Relaxed) { LARGE.fetch_add(1,Ordering::Relaxed); }
        unsafe{System.alloc(l)}
    }
    unsafe fn dealloc(&self,p:*mut u8,l:Layout){unsafe{System.dealloc(p,l)}}
    unsafe fn realloc(&self,p:*mut u8,l:Layout,n:usize)->*mut u8 {
        if n>=4096 && OBSERVE.load(Ordering::Relaxed) { LARGE.fetch_add(1,Ordering::Relaxed); }
        unsafe{System.realloc(p,l,n)}
    }
}
#[derive(Clone,Copy)]
struct PageLayout {spread:bool,cover:bool}
impl PageLayout{ const COLUMN:Self=Self{spread:false,cover:false}; }
#[derive(Clone, Copy)]
struct PdfPage{media_box:[f64;4],crop_box:Option<[f64;4]>,rotate:i32,user_unit:Option<f64>}
struct PdfSnapshot { pages:Vec<PdfPage> }
'''
driver=r'''
fn main() {
    let source=PdfSnapshot{pages:vec![INPUTS]};
    let layout=PageSheet::arranged(&source,PageLayout::COLUMN);
    let shown=layout.viewports.iter().map(|view|view.clip_rect()).collect::<Vec<_>>();
    assert_eq!(shown, [EXPECTED]);
    for cover in [false,true] {
        let layout=PageLayout{spread:true,cover};
        let shown=PageSheet::arranged(&source,layout);
        let sizes=source.pages.iter().map(|page|{let [_,_,w,h]=unplaced_viewport(page).clip_rect();[w,h]}).collect::<Vec<_>>();
        assert_eq!(shown.viewports.iter().map(|view|view.clip_rect()).collect::<Vec<_>>(),page_rects(&sizes,layout));
    }
    assert!(PageSheet::arranged(&PdfSnapshot{pages:vec![]},PageLayout::COLUMN).viewports.is_empty());
    let large=PdfSnapshot{pages:(0..32768).map(|i|source.pages[i%source.pages.len()]).collect()};
    OBSERVE.store(true,Ordering::Relaxed);
    let layout=PageSheet::arranged(&large,PageLayout::COLUMN);
    OBSERVE.store(false,Ordering::Relaxed);
    assert_eq!(layout.viewports.len(),32768);
    assert_eq!(LARGE.load(Ordering::Relaxed),1,"column layout needs one large allocation");
    let operations=[PageSheet::baseline_arranged,PageSheet::arranged];
    let mut time=[0.0;2];
    let mut allocations=[0;2];
    for (index,arrange) in operations.into_iter().enumerate() {
        LARGE.store(0,Ordering::Relaxed);
        OBSERVE.store(true,Ordering::Relaxed);
        let sample=arrange(&large,PageLayout::COLUMN);
        OBSERVE.store(false,Ordering::Relaxed);
        allocations[index]=LARGE.load(Ordering::Relaxed);
        assert!(sample.viewports.iter().zip(&layout.viewports).all(|(x,y)|x.clip_rect()==y.clip_rect()));
        let mut ns=[0u128;11];
        for elapsed in &mut ns {
            let since=std::time::Instant::now();
            let rendered=arrange(std::hint::black_box(&large),PageLayout::COLUMN);
            std::hint::black_box(&rendered);
            *elapsed=since.elapsed().as_nanos();
        }
        ns.sort_unstable();
        time[index]=ns[ns.len()/2] as f64/1e6;
    }
    assert!(allocations[0] > 1);
    assert_eq!(allocations[1],1);
    println!("32768 layouts: {:.3}ms -> {:.3}ms; large allocations {} -> {}",time[0],time[1],allocations[0],allocations[1]);

}
'''
unit="\n".join([prelude,*parts,driver.replace("INPUTS",",\n".join(inputs)).replace("EXPECTED",",\n".join(expected))])
with tempfile.TemporaryDirectory(prefix="page-sheet-",dir=ticket/"🗑️generated") as d:
    work=Path(d)
    source=work/"sheet.rs"
    source.write_text(unit)
    out=work/("sheet.exe" if sys.platform=="win32" else "sheet")
    rustc=["rustup","run","nightly-2026-07-20","rustc","--edition=2021",str(source),"-Awarnings"]
    subprocess.run(rustc+["-O","-o",str(out)],check=True)
    subprocess.run([str(out)],check=True)
    subprocess.run(rustc+["--target","wasm32-wasip2","--crate-type=lib","--emit=metadata","-o",str(work/"sheet.rmeta")],check=True)
print("Actual viewport geometry matches SQLite and existing spreads; 32,768 column pages allocate one large buffer")
