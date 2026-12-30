from pathlib import Path
import re
import sqlite3
import subprocess
import sys
import tempfile

if sys.platform != "win32":
    import resource
    resource.setrlimit(resource.RLIMIT_CORE, (0, 0))

ticket=Path(__file__).parent
editor=Path(sys.argv[1])
source=(editor/"✍️authoring/🦀️.rs").read_text()
range_parser=re.search(r"^fn page_selection_ranges\([\s\S]+?^\}",source,re.M)[0]
selection_parser=re.search(r"^pub fn parse_page_selection\([\s\S]+?^\}",source,re.M)[0]
batch_parser=re.search(r"^pub fn parse_batch_page_selection\([\s\S]+?^\}",source,re.M)[0]
prelude=r'''
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};
struct RangeAllocator;
static DENY:AtomicUsize=AtomicUsize::new(0);
#[global_allocator]
static ALLOC:RangeAllocator=RangeAllocator;
unsafe impl GlobalAlloc for RangeAllocator{
    unsafe fn alloc(&self,layout:Layout)->*mut u8{
        let cut=DENY.load(Ordering::Relaxed);
        if cut!=0 && layout.size()>=cut{return std::ptr::null_mut()}
        unsafe{System.alloc(layout)}
    }
    unsafe fn dealloc(&self,p:*mut u8,layout:Layout){unsafe{System.dealloc(p,layout)}}
    unsafe fn realloc(&self,p:*mut u8,l:Layout,n:usize)->*mut u8{
        let cut=DENY.load(Ordering::Relaxed);
        if cut!=0 && n>=cut{return std::ptr::null_mut()}
        unsafe{System.realloc(p,l,n)}
    }
}
pub type Fault=String;
fn fault(detail:impl Into<String>)->Fault{detail.into()}
'''
main=r'''
fn main(){
    let oracle:&[usize]=&EXPECTED;
    assert_eq!(parse_page_selection("2-4,2,1",4).unwrap(),oracle);
    assert!(parse_page_selection("0",4).is_err());
    assert!(parse_page_selection("4-5",4).is_err());
    assert!(parse_page_selection(" , ",4).is_err());
    for range in ["1-151","1-63,1-67","1-151,1"]{
        DENY.store(512,Ordering::Relaxed);
        let got=parse_page_selection(range,200);
        DENY.store(0,Ordering::Relaxed);
        assert!(got.err().expect("capacity refusal").contains("memory"));
    }
    assert_eq!(parse_batch_page_selection("2-4,2,1",4).unwrap(),SORTED);
    let repeated = "1,".repeat(75);
    for input in ["1-151", repeated.as_str()] {
        DENY.store(512,Ordering::Relaxed);
        let got=parse_batch_page_selection(input,200);
        DENY.store(0,Ordering::Relaxed);
        assert!(got.err().expect("capacity refusal").contains("memory"));
    }
    let huge=format!("1-{}",usize::MAX);
    assert!(parse_page_selection(&huge,usize::MAX).is_err());
    assert!(parse_batch_page_selection(&huge,usize::MAX).is_err());
}
'''
db=sqlite3.connect(":memory:")
expected=[row[0] for row in db.execute("select 1 union all select 2 union all select 3 union all select 1 union all select 0")]
sorted_unique=[row[0] for row in db.execute("select distinct value from json_each(?) order by value", (str(expected),))]
unit="\n".join([prelude,range_parser,selection_parser,batch_parser,main.replace("EXPECTED",str(expected)).replace("SORTED",str(sorted_unique))])
with tempfile.TemporaryDirectory(prefix="finite-ranges-",dir=ticket/"🗑️generated") as d:
    work=Path(d)
    source=work/"select.rs"
    source.write_text(unit)
    out=work/("select.exe" if sys.platform=="win32" else "select")
    rustc=["rustup","run","nightly-2026-07-20","rustc","--edition=2021",str(source)]
    subprocess.run(rustc+["-O","-o",str(out)],check=True)
    subprocess.run([str(out)],check=True)
    subprocess.run(rustc+["--target","wasm32-wasip2","--crate-type=lib","--emit=metadata","-o",str(work/"select.rmeta")],check=True)
print("12 range cases cover SQLite order/repetition, malformed selections, first and later allocation refusal, and usize limit")
