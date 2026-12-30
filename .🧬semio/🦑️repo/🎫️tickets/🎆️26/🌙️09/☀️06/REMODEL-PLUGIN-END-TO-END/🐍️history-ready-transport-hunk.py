from pathlib import Path
import json, sqlite3, subprocess, sys
root=Path.cwd(); ticket=root/".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
base=root/"🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history"
source=(base/"🛬️decode/🗂️file/🦀️.rs").read_text().splitlines(); wrapper=(base/"🦀️.rs").read_text().splitlines()
ready=next(x for x in source if "pub fn take_ready_into(" in x)
metadata=next(x for x in source if x.startswith("fn metadata()"))
i=next(i for i,x in enumerate(wrapper) if "if turn.should_yield() || turn.is_cancelled() || grant.maximum_items == 0" in x)
gate="\n".join(wrapper[i:i+4]); assert "return Ok(RetainedHistorySourceStep::Blocked)" in gate
rows=json.loads((ticket/"🧫️history-ready-transport.json").read_text())["cases"]
db=sqlite3.connect(":memory:")
for r in rows:
 result=db.execute("SELECT CASE WHEN ? OR ?=0 OR ?=0 THEN 'blocked' WHEN NOT ? THEN 'refused' ELSE 'moved-without-proof' END",(r['cancel'],r['items'],r['depth'],r['work'])).fetchone()[0]
 assert result==r['result'],r
bo=lambda v:str(v).lower()
cases="\n".join('check(%s,%d,%d,%s,"%s");'%(bo(r['cancel']),r['items'],r['depth'],bo(r['work']),r['result']) for r in rows)
program="""#[derive(Clone,Copy,Default)] struct RetainedCloneProgress{copied_items:usize,copied_bytes:usize}
#[derive(Clone,Copy)] struct RetainedCloneGrant{maximum_items:usize,maximum_depth:usize}
struct RetainedAllocationEffect<'a> {grant:RetainedCloneGrant,work:bool,marker:std::marker::PhantomData<&'a ()>} impl RetainedAllocationEffect<'_> {fn grant(&self)->RetainedCloneGrant{self.grant}}
#[derive(Default)] struct Partial{doc_id:Option<u8>,schema:Option<u8>,edits:Option<u8>,transitions:Option<u8>,conflicts:Option<u8>,composition:Option<u8>,viewer_line:Option<u8>,viewer_checkpoint:Option<u8>,pending_edit:Option<u8>,pending_transition:Option<u8>,pending_conflict:Option<u8>,pending_identity:Option<u8>,old_identity:Option<u8>,child_fault:Option<u8>}
struct HistoryLog{doc_id:u8,schema:u8,edits:u8,transitions:u8,conflicts:u8,composition:Option<u8>,viewer_line:Option<u8>,viewer_checkpoint:Option<u8>}
type RetainedHistoryOpMetaFault=(); fn fault(_: &str){};
""".replace("{};","{}") + metadata + """
struct Decoder{last_work:u128,partial:Option<Partial>,closed:bool,receipt:Option<RetainedCloneProgress>}
impl Decoder{fn is_ready(&self)->bool{!self.closed} fn pay(&mut self,e:&mut RetainedAllocationEffect)->Result<(),()>{if e.work{Ok(())}else{Err(())}} fn publish(&mut self,_:RetainedCloneGrant,p:RetainedCloneProgress)->Result<(),()>{self.receipt=Some(p);Ok(())}
"""+ready+"""}
struct Turn{cancel:bool} impl Turn{fn should_yield(&self)->bool{false} fn is_cancelled(&self)->bool{self.cancel}}
#[derive(PartialEq,Debug)] enum RetainedHistorySourceStep{Blocked,Progress}
struct Wrapper{last_block:&'static str} impl Wrapper{fn run(&mut self,turn:&Turn,grant:RetainedCloneGrant,owner:&mut Decoder,out:&mut Option<HistoryLog>,effect:&mut RetainedAllocationEffect)->Result<RetainedHistorySourceStep,()>{
"""+gate+"""
 if owner.take_ready_into(out,effect)?{Ok(RetainedHistorySourceStep::Progress)}else{Ok(RetainedHistorySourceStep::Blocked)} }}
fn check(cancel:bool,items:usize,depth:usize,work:bool,expected:&str){let mut owner=Decoder{last_work:0,partial:Some(Partial{doc_id:Some(1),schema:Some(2),edits:Some(3),transitions:Some(4),conflicts:Some(5),..Default::default()}),closed:false,receipt:None};let mut out=None;let g=RetainedCloneGrant{maximum_items:items,maximum_depth:depth};let mut e=RetainedAllocationEffect{grant:g,work,marker:std::marker::PhantomData};let result=Wrapper{last_block:""}.run(&Turn{cancel},g,&mut owner,&mut out,&mut e);let got=match result{Err(())=>"refused",Ok(RetainedHistorySourceStep::Blocked)=>"blocked",Ok(RetainedHistorySourceStep::Progress)=>"moved-without-proof"};assert_eq!(got,expected);if got=="moved-without-proof"{assert!(owner.closed);assert!(out.is_some());let r=owner.receipt.unwrap();assert_eq!((r.copied_items,r.copied_bytes),(1,0));}else{assert!(!owner.closed);assert!(owner.partial.is_some());assert!(out.is_none());assert!(owner.receipt.is_none());}}
fn main(){
"""+cases+"""println!("5 exact ready-transfer and outer cancellation gate vectors passed; no source proof is transported");}
"""
out=ticket/"🗑️generated/28";out.mkdir(parents=True,exist_ok=True);path=out/"history-ready-transport-hunk.rs";path.write_text(program)
subprocess.run([sys.argv[1],"--edition=2024",str(path),"-o",str(out/"history-ready-transport-hunk")],check=True,timeout=12)
subprocess.run([str(out/"history-ready-transport-hunk")],check=True,timeout=5)
print("SQLite independent neutral vectors: 5 passed")

if "--require-proof" in sys.argv:
    assert not any(row["headlessProofRequired"] and row["result"] == "moved-without-proof" for row in rows), "RED: successful ready transfer has no paid source-bound headless proof"
