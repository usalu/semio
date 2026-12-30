# 🧪️ Drive exact source span and scheduler with independent PNG fixture rows.
import json
from pathlib import Path
root=Path(__file__).resolve().parents[7]
base=root/"🧰️framework/🔨️modules/🔲️pixels/📷️png/📥️decode/🏃️batch"
s=(base/"🦀️.rs").read_text();i=s.index("    fn filter_batch(");j=s.index("    fn pixel_batch(",i);methods=s[i:j].replace("pub(super) fn filter_span","fn filter_span")
i=s.index("fn unfilter_range(");j=s.index('#[cfg(test)] #[path=',i);helpers=s[i:j].replace("#[cfg(test)]\n","")
a=s.index("    pub(super) fn row_arrived(") if "    pub(super) fn row_arrived(" in s else s.index("    fn row_arrived(");b=s.index("\n    pub(super) fn checksum",a);arrival=s[a:b].replace("pub(super) fn row_arrived","fn row_arrived")
fixture=json.loads((base/"🧪️tests/png-filters.json").read_text())
head="""use std::convert::TryFrom;
const RUN:usize=32768;
struct InflateRunBudget{actions:usize,copy_bytes:usize,work:u64}
#[derive(Default)]struct Batch{items:usize,copy_bytes:usize,work:u64}
struct Job{phase:&'static str,row_bytes:usize,column:usize,row:usize,previous:Vec<u8>,current:Vec<u8>,filter:u8,bpp:usize,row_at:Option<usize>,raw_bytes:usize}
fn paeth(a:u8,b:u8,c:u8)->u8{let p=i32::from(a)+i32::from(b)-i32::from(c);let da=(p-i32::from(a)).abs();let db=(p-i32::from(b)).abs();let dc=(p-i32::from(c)).abs();if da<=db&&da<=dc{a}else if db<=dc{b}else{c}}
impl Job{fn checksum(&mut self,_:&[u8],_:std::ops::Range<usize>){}
"""
body='}\n'+helpers+'\nfn main(){\n'
for row in fixture["rows"]:
 encoded=",".join(map(str,row["encoded"]));expected=",".join(map(str,row["decoded"]));previous=",".join(map(str,row["previous"] or [0]*len(row["encoded"])));first=0 if row["previous"] is None else 1
 body+=f'for chunk in 1..=16{{{{let mut job=Job{{{{phase:"filtering",row_bytes:16,column:0,row:{first},previous:vec![{previous}],current:vec![{encoded}],filter:{row["filter"]},bpp:4,row_at:Some(15),raw_bytes:0}}}};let before=job.current.clone();job.phase="inflating";job.row_arrived(1);assert_eq!(job.phase,"filtering");assert_eq!(job.current,before);let paused=job.filter_batch(InflateRunBudget{{{{actions:1,copy_bytes:32,work:0}}}},&mut||true);assert_eq!(paused.work,0);assert_eq!(job.column,0);let paused=job.filter_batch(InflateRunBudget{{{{actions:1,copy_bytes:32,work:16}}}},&mut||false);assert_eq!(paused.work,0);while job.phase=="filtering"{{{{let batch=job.filter_batch(InflateRunBudget{{{{actions:1,copy_bytes:32,work:chunk}}}},&mut||true);assert!(batch.work>0&&batch.work<=chunk);assert_eq!(batch.items,1);assert_eq!(batch.copy_bytes,32);}}}}assert_eq!(job.column,0);assert_eq!(job.current,vec![{expected}]);}}}}\n'.replace("{{", "{").replace("}}", "}")
body+="for bpp in [1,2,3,4,6,8]{for filter in 0..=4{for present in [false,true]{for len in 1..=65{let initial:Vec<u8>=(0..len).map(|i|((i*37+11)%256) as u8).collect();let old:Vec<u8>=(0..len).map(|i|((i*13+71)%256) as u8).collect();let previous=present.then_some(old.as_slice());let mut expected=initial.clone();unfilter(filter,&mut expected,previous,bpp);for chunk in [1,2,3,7,32]{let mut actual=initial.clone();let mut at=0;while at<len{let end=(at+chunk).min(len);unfilter_range(filter,&mut actual,previous,bpp,at,end);at=end;}assert_eq!(actual,expected);}}}}}println!(\"bounded filter oracle and grants agree\");}\n"
(Path(__file__).parent/"🗑️generated/png-filter-span.rs").write_text(head+methods+arrival+body)
