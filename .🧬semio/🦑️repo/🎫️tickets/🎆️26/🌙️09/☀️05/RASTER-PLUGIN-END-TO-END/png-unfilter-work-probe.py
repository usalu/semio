# 🧮️ Count exact-source row-unfilter work triggered by a one-byte final arrival.
from pathlib import Path
root=Path(__file__).resolve().parents[7]
s=(root/"🧰️framework/🔨️modules/🔲️pixels/📷️png/📥️decode/🏃️batch/🦀️.rs").read_text()
a=s.index("    pub(super) fn row_arrived(") if "    pub(super) fn row_arrived(" in s else s.index("    fn row_arrived(")
b=s.index("\n    pub(super) fn checksum",a)
method=s[a:b].replace("pub(super) fn row_arrived", "fn row_arrived")
a=s.index("fn unfilter(");helper=s[a:];helper=helper.replace("    match bpp {", "    VISITED.store(row.len().saturating_sub(bpp), std::sync::atomic::Ordering::SeqCst);\n    match bpp {",1)
head=r"""
use std::sync::atomic::AtomicUsize;
static VISITED:AtomicUsize=AtomicUsize::new(0);
fn paeth(a:u8,b:u8,c:u8)->u8{let p=i32::from(a)+i32::from(b)-i32::from(c);let da=(p-i32::from(a)).abs();let db=(p-i32::from(b)).abs();let dc=(p-i32::from(c)).abs();if da<=db&&da<=dc{a}else if db<=dc{b}else{c}}
struct Job{row_at:Option<usize>,raw_bytes:usize,row_bytes:usize,row:usize,previous:Vec<u8>,current:Vec<u8>,filter:u8,bpp:usize,phase:&'static str,column:usize}
impl Job{fn checksum(&mut self,_:&[u8],_:std::ops::Range<usize>){}
"""
tail=r"""
}
fn main(){let n=131072;let mut job=Job{row_at:Some(n-1),raw_bytes:0,row_bytes:n,row:0,previous:vec![0;n],current:vec![1;n],filter:1,bpp:8,phase:"inflating",column:0};job.row_arrived(1);assert_eq!(job.raw_bytes,1);assert_eq!(VISITED.load(std::sync::atomic::Ordering::SeqCst),n-8);assert_eq!(job.phase,"pixels");println!("one-byte arrival triggers {} unfilter iterations",n-8);}
"""
(Path(__file__).parent/"🗑️generated/png-unfilter-work.rs").write_text(head+method+tail+helper)
