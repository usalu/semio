"""🧪 Compare live bounded anchor coordinates with SQLite and XML name parsing."""
from pathlib import Path
import json
import shutil
import sqlite3
import subprocess
import tempfile
import xml.dom.minidom as xml

ticket=Path(__file__).parent
repo=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx")
vocabulary=next(repo.rglob("🗣️vocabulary/🦀️.rs"))
source=vocabulary.read_text()
begin=source.index("fn column_letter_in(")
end=source.index("\n}",begin)+2
columns=source[begin:end]
names=(vocabulary.parent/"🏷️qualified-names/🦀️.rs").read_text()
names=names[names.index("#[derive(Clone, Copy, Debug, Default)]"):names.index("/// 🧭️ Incremental last-declaration")]
cases=json.loads((ticket/"xlsx-array-anchor-lexemes-law.json").read_text())
support=r'''
extern crate self as semio_framework_value;
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
struct Probe;
static ALLOCS:AtomicUsize=AtomicUsize::new(0);
static FAIL_NEXT:AtomicBool=AtomicBool::new(false);
static RELEASED:AtomicUsize=AtomicUsize::new(0);
#[global_allocator] static ALLOCATOR:Probe=Probe;
unsafe impl GlobalAlloc for Probe {
 unsafe fn alloc(&self,l:Layout)->*mut u8 { ALLOCS.fetch_add(1,Ordering::Relaxed); if FAIL_NEXT.swap(false,Ordering::Relaxed){return std::ptr::null_mut()} unsafe {System.alloc(l)} }
 unsafe fn dealloc(&self,p:*mut u8,l:Layout) { RELEASED.fetch_add(l.size(),Ordering::Relaxed); unsafe {System.dealloc(p,l)} }
}
#[derive(Clone,Copy,Default)]
pub struct RetirementDemand{pub copy_bytes:usize,pub capacity_bytes:usize,pub release_bytes:usize,pub depth:usize}
#[derive(Clone,Copy)] pub struct Grant{pub maximum_items:usize,pub maximum_copy_bytes:usize,pub maximum_capacity_bytes:usize,pub maximum_release_bytes:usize}
pub mod retained_clone{use super::*;pub fn retained_clone_grant_admits(g:Grant,d:RetirementDemand)->bool{g.maximum_items>=1&&g.maximum_copy_bytes>=d.copy_bytes&&g.maximum_capacity_bytes>=d.capacity_bytes&&g.maximum_release_bytes>=d.release_bytes}}
pub struct RetainedAllocationEffect<'a>{grant:Grant, fuel:usize, work:usize, actual:Option<usize>, _marker:std::marker::PhantomData<&'a()>}
impl RetainedAllocationEffect<'_>{
 fn new(items:usize,copy:usize,fuel:usize)->Self{Self{grant:Grant{maximum_items:items,maximum_copy_bytes:copy,maximum_capacity_bytes:usize::MAX,maximum_release_bytes:usize::MAX},fuel,work:0,actual:None,_marker:std::marker::PhantomData}}
 pub fn grant(&self)->Grant{self.grant}
 pub fn actual(&mut self)->&mut Option<usize>{&mut self.actual}
 pub fn performed(&mut self, work:u64)->Result<bool,ValueError>{if self.fuel<work as usize{return Ok(false);} self.work+=work as usize;self.fuel-=work as usize;Ok(true)}
}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct RetainedCloneProgress{pub copied_items:usize,pub copied_bytes:usize,pub retained_capacity_bytes:usize,pub released_bytes:usize}
pub enum RetainedCloneStep{Progress(RetainedCloneProgress),Complete(RetainedCloneProgress)}
impl RetainedCloneStep{fn progress(self)->RetainedCloneProgress{match self{Self::Progress(p)|Self::Complete(p)=>p}}}
#[derive(Debug)] pub struct ValueError(&'static str,RetainedCloneProgress);
impl ValueError{pub fn invariant(error:&'static str)->Self{Self(error,Default::default())}pub fn with_retained_progress(self,p:RetainedCloneProgress)->Self{Self(self.0,p)}}
const XLSX_MAX_COLUMN:u32=16_383;
const XLSX_MAX_ROW:u32=1_048_576;
'''
def rstring(value):
    return json.dumps(value,ensure_ascii=False)
emit=[]
with sqlite3.connect(":memory:") as sql:
    def coordinate(row,col):
        return sql.execute("""WITH RECURSIVE d(index_value,letters) AS (VALUES(?1,'') UNION ALL SELECT index_value/26-1,char(65+index_value%26)||letters FROM d WHERE index_value>=0) SELECT letters||printf('%d',?2) FROM d WHERE index_value<0""",(col,row)).fetchone()[0]
    for case in cases:
        r,c,rr,cc=case["bounds"]
        first=coordinate(r,c)
        last=coordinate(rr,cc)
        expected=first if first==last else f"{first}:{last}"
        parent=case["prefix"]+":"+case["parent"] if case["prefix"] else case["parent"]
        source_xml=f'<{parent} xmlns:{case["prefix"]}="urn:worksheet"/>' if case["prefix"] else f'<{parent}/>'
        parsed=xml.parseString(source_xml).documentElement
        assert parsed.localName==case["parent"]
        expected_prefix=parsed.prefix or ""
        emit.append(f'''{{
          let before=ALLOCS.load(Ordering::Relaxed);
          let location=ArrayAnchorCoordinates::new({r},{c},{rr},{cc}).unwrap();
          assert_eq!(location.reference(),{rstring(first)});
          assert_eq!(location.range(),{rstring(expected)});
          assert_eq!(ALLOCS.load(Ordering::Relaxed),before);
          let parent={rstring(parent)};
          let mut scan=ArrayAnchorNameCursor::new(parent);
          let demand=ArrayAnchorNameCursor::step_demand();
          for (items,copy,fuel) in [(0,demand.copy_bytes,1),(1,demand.copy_bytes-1,1),(1,demand.copy_bytes,0)] {{
            let mut effect=RetainedAllocationEffect::new(items,copy,fuel);
            assert_eq!(scan.advance(parent,&mut effect).unwrap().progress(),RetainedCloneProgress::default());
            assert_eq!(effect.work,0);
          }}
          assert!(scan.prefix(parent).is_none());
          let mut spent=0;
          while scan.prefix(parent).is_none(){{
            let mut effect=RetainedAllocationEffect::new(1,demand.copy_bytes,1);
            let step=scan.advance(parent,&mut effect).unwrap();
            let ready=matches!(step,RetainedCloneStep::Complete(_));
            assert_eq!(effect.work,1);
            assert_eq!(step.progress().copied_bytes,demand.copy_bytes);
            assert_eq!(ready,scan.prefix(parent).is_some());
            spent+=effect.work;
            assert!(spent<=parent.len());
          }}
          assert_eq!(scan.prefix(parent).unwrap(),{rstring(expected_prefix)});
          assert_eq!(spent,if {rstring(expected_prefix)}.is_empty(){{parent.len()}}else{{{rstring(expected_prefix)}.len()+1}});
          assert_eq!(ALLOCS.load(Ordering::Relaxed),before);
          for (kind,local) in [(ArrayAnchorXmlName::Cell,"c"),(ArrayAnchorXmlName::Formula,"f"),(ArrayAnchorXmlName::Row,"row")] {{
            let expected=if {rstring(expected_prefix)}.is_empty(){{local.to_owned()}}else{{format!("{{}}:{{local}}",{rstring(expected_prefix)})}};
            for cut in [0,1,2,7,expected.chars().count()+1,usize::MAX] {{
              let parts=kind.parts(scan.prefix(parent).unwrap());
              let mut text=ArrayAnchorText::new(parts).unwrap();
              let before=ALLOCS.load(Ordering::Relaxed);
              let mut reserved=0;
              for _ in 0..cut {{
                let Some(demand)=text.demand(parts) else{{break}};
                let mut short=RetainedAllocationEffect::new(1,demand.copy_bytes-1,1);
                assert_eq!(text.advance(parts,&mut short).unwrap().progress(),RetainedCloneProgress::default());
                assert_eq!(short.work,0);
                if demand.capacity_bytes>0{{
                  let mut small=RetainedAllocationEffect::new(1,demand.copy_bytes,1);
                  small.grant.maximum_capacity_bytes=demand.capacity_bytes-1;
                  assert_eq!(text.advance(parts,&mut small).unwrap().progress(),RetainedCloneProgress::default());
                }}
                let mut effect=RetainedAllocationEffect::new(1,demand.copy_bytes,1);
                effect.grant.maximum_capacity_bytes=demand.capacity_bytes;
                let receipt=text.advance(parts,&mut effect).unwrap().progress();
                reserved+=receipt.retained_capacity_bytes;
                assert_eq!(effect.work,1);
                assert_eq!(effect.actual,if demand.capacity_bytes>0{{Some(demand.capacity_bytes)}}else{{None}});
              }}
              assert_eq!(ALLOCS.load(Ordering::Relaxed)-before,usize::from(reserved>0));
              if cut==usize::MAX{{
                let mut output=None;
                let d=ArrayAnchorText::transfer_demand();
                let mut denied=RetainedAllocationEffect::new(1,d.copy_bytes-1,1);
                assert_eq!(text.take(&mut output,&mut denied).unwrap().progress(),RetainedCloneProgress::default());
                assert!(output.is_none());
                let mut effect=RetainedAllocationEffect::new(1,d.copy_bytes,1);
                text.take(&mut output,&mut effect).unwrap();
                assert_eq!(output.as_deref(),Some(expected.as_str()));
                assert_eq!(output.unwrap().capacity(),reserved);
              }}else{{
                let demand=text.close_demand();
                if demand.release_bytes>0{{
                  let mut short=RetainedAllocationEffect::new(1,demand.copy_bytes,1);
                  short.grant.maximum_release_bytes=demand.release_bytes-1;
                  assert_eq!(text.close(&mut short).unwrap().progress(),RetainedCloneProgress::default());
                }}
                let mut effect=RetainedAllocationEffect::new(1,demand.copy_bytes,1);
                let before_release=RELEASED.load(Ordering::Relaxed);
                assert_eq!(text.close(&mut effect).unwrap().progress().released_bytes,reserved);
                assert_eq!(RELEASED.load(Ordering::Relaxed)-before_release,reserved);
              }}
            }}
          }}

        }}''')
faults=r'''
let parts=["XFD1048576","",""];
 let mut text=ArrayAnchorText::new(parts).unwrap();
let demand=text.demand(parts).unwrap();
let mut occupied=RetainedAllocationEffect::new(1,demand.copy_bytes,1);
occupied.actual=Some(0);
assert!(text.advance(parts,&mut occupied).is_err());
assert_eq!(occupied.work,0);
let mut effect=RetainedAllocationEffect::new(1,demand.copy_bytes,1);
FAIL_NEXT.store(true,Ordering::Relaxed);
let Err(failure)=text.advance(parts,&mut effect) else{panic!("injected allocation failure was never observed")};
assert_eq!(failure.0,"array XML text allocation failed");
assert_eq!(effect.actual,Some(0));
assert_eq!(failure.1.retained_capacity_bytes,0);
assert_eq!(failure.1.copied_items,1);
assert!(text.demand(parts).is_none());
assert!(text.advance(parts,&mut effect).is_err());
let close=text.close_demand();
let mut return_effect=RetainedAllocationEffect::new(1,close.copy_bytes,1);
assert_eq!(text.close(&mut return_effect).unwrap().progress().released_bytes,0);
for invalid in ["s:root",":row",""] {
 let mut scan=ArrayAnchorNameCursor::new(invalid);
 loop{if matches!(scan.advance(invalid,&mut RetainedAllocationEffect::new(1,usize::MAX,1)).unwrap(),RetainedCloneStep::Complete(_)){break}}
 assert!(scan.prefix(invalid).is_none());
}
'''
child=vocabulary.parent/"array-anchor-lexemes.rs"
with tempfile.TemporaryDirectory(prefix="anchor-lexemes-",dir=ticket/"🗑️generated") as work:
    place=Path(work)
    code=place/"law.rs"
    exe=place/("law.exe" if __import__("sys").platform=="win32" else "law")
    code.write_text(support+columns+'\nmod qualified_names{\n'+names+'}\n'+f'#[path="{child.resolve()}"] mod lexemes;\n'+'use lexemes::*;\nfn main(){\n'+"\n".join(emit)+faults+'\nassert!(ArrayAnchorCoordinates::new(0,0,1,1).is_err());assert!(ArrayAnchorCoordinates::new(1,0,1048576,16384).is_err());\n}\n')
    subprocess.run([shutil.which("rustc"),"--edition=2021","-Awarnings",str(code),"-o",str(exe)],check=True,timeout=30)
    subprocess.run([str(exe)],check=True,timeout=10)
print(f"Verified {len(emit)} live anchor lexeme cases, exact prefix and text grants, one allocation per completed field, paid close, and allocator refusal.")
