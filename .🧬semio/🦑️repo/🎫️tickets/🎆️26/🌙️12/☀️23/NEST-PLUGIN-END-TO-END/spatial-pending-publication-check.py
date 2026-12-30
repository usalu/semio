from pathlib import Path
import json, sqlite3, subprocess, tempfile
root=Path("✏️s/🔌️plugins/🪺️nest/🗿️artifacts/🧊️3d")
job=next(root.glob("**/🪺️nest/🏃️job/🦀️.rs"));source=job.read_text()
fixture=json.loads((job.parent/"pending-publication.json").read_text())
def block(marker):
 start=source.index(marker);brace=source.index("{",start);depth=1;end=brace+1
 while depth:
  depth+=(source[end]=="{")-(source[end]=="}");end+=1
 return source[start:end]
pending=block("fn pending_source(");view=block("fn view(")
start=source.index("fn publish(");branch_start=source.index("if pending {",start);brace=source.index("{",branch_start);depth=1;end=brace+1
while depth:
 depth+=(source[end]=="{")-(source[end]=="}");end+=1
branch=source[branch_start:end]
with sqlite3.connect(":memory:") as db:
 db.execute("create table flags(target integer, pending integer, restate integer)")
 db.executemany("insert into flags values(?,?,?)",[(a,b,c) for a in (0,1) for b in (0,1) for c in (0,1)])
 cases=list(db.execute("select target,pending,restate,(target or pending),(target or pending or restate) from flags order by target,pending,restate"))
program=r"""
#[derive(Default)] struct Nest3dRunView { source_revision:Option<[u8;32]>,phase:String,live:Vec<u32>,best:Vec<u32> }
#[derive(Clone,Copy)] struct Identity {base_revision:[u8;32]}
struct Writer {identity:Identity,provisional:usize}
impl Writer {fn identity(&self)->Identity {self.identity} fn retract_to(&mut self, n:usize){self.provisional=n;}}
struct Session {pending:bool}
impl Session {fn has_pending_base(&self)->bool {self.pending}}
struct Cache;
impl Cache {fn view(&mut self,_:&Session)->Nest3dRunView {Nest3dRunView {phase:"old".into(),live:vec![1],best:vec![1],..Default::default()}}}
struct Job {target_rebind:bool,session:Session,cache:Cache,writer:Writer,ops:Vec<u8>,restate:bool,restating:bool}
impl Job {
PENDING
VIEW
fn fence(&mut self) {let pending=self.pending_source(); BRANCH}
}
fn main(){ CASES }
""".replace("PENDING",pending).replace("VIEW",view).replace("BRANCH",branch)
cases_r=[]
for target,pending,restate,expected,expected_restate in cases:
 cases_r.append(f'''{{let mut j=Job{{target_rebind:{str(bool(target)).lower()},session:Session{{pending:{str(bool(pending)).lower()}}},cache:Cache,writer:Writer{{identity:Identity{{base_revision:[{fixture["nextRevisionByte"]};32]}},provisional:3}},ops:vec![1,2],restate:{str(bool(restate)).lower()},restating:false}};
 let v=j.view();assert_eq!(j.pending_source(),{str(bool(expected)).lower()});assert_eq!(v.source_revision,Some([{fixture["nextRevisionByte"]};32]));
 if {str(bool(expected)).lower()} {{assert_eq!(v.phase,"{fixture["expectedPhase"]}");assert!(v.live.is_empty() && v.best.is_empty());}} else {{assert_eq!(v.phase,"old");assert_eq!(v.live,vec![1]);}}
 j.fence();assert_eq!(j.restate,{str(bool(expected_restate)).lower()});if {str(bool(expected)).lower()} {{assert_eq!(j.writer.provisional,0);assert!(j.ops.is_empty() && j.restating);}} else {{assert_eq!(j.writer.provisional,3);}} }}''')
program=program.replace("CASES","\n".join(cases_r))
generated=Path(__file__).parent/"🗑️generated";generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as d:
 src=Path(d)/"main.rs";out=Path(d)/"check";src.write_text(program)
 subprocess.run(["rustup","run","stable","rustc","--edition=2021",str(src),"-o",str(out)],check=True);subprocess.run([str(out)],check=True)
print("Actual pending-source, preview and publication fence match SQLite truth table")
