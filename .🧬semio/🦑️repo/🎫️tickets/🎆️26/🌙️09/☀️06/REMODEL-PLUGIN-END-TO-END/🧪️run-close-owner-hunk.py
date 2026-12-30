from pathlib import Path
import json, sqlite3, subprocess, sys
root = Path(__file__).resolve().parent
source = Path.cwd() / "✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️reconstruction-session/🏃️run-job/🦀️.rs"
text = source.read_text(); start = text.index("    fn terminal_is_empty(&self) -> bool {", text.index("impl InteractiveJob for ReconstructionRunJob")); brace=text.index("{",start); depth=1; end=brace+1
while depth:
    depth += (text[end] == "{") - (text[end] == "}"); end += 1
actual=text[start:end]
harness = """
#[derive(Default)] struct Outbox;impl Outbox{fn terminal_is_empty(&self)->bool{true}}
enum RunPhase{Settled(Option<()>) }
struct ReconstructionRunJob{closing:bool,selected_owners_transferred:bool,remnant:Option<()>,phase:RunPhase,outbox:Outbox,engine:Option<()>,scene:Option<()>,observations:Vec<u8>,owed:Vec<u8>,reload:Option<()>,writer:Vec<u8>,base_tracks:Vec<u8>,stream_ids:Vec<u8>,frame_notes:Vec<u8>}
impl ReconstructionRunJob{ ACTUAL }
fn main(){let mut x=ReconstructionRunJob{closing:true,selected_owners_transferred:false,remnant:None,phase:RunPhase::Settled(None),outbox:Outbox,engine:None,scene:None,observations:vec![],owed:vec![],reload:None,writer:vec![],base_tracks:vec![],stream_ids:vec![],frame_notes:vec![]};match std::env::args().nth(1).unwrap().as_str(){"writer"=>x.writer.push(1),"base_tracks"=>x.base_tracks.push(1),"stream_ids"=>x.stream_ids.push(1),"frame_notes"=>x.frame_notes.push(1),"empty"=>{},_=>panic!()};let args:Vec<String>=std::env::args().collect();x.selected_owners_transferred=args[2]=="1";x.remnant=(args[3]=="1").then_some(());x.closing=args[4]=="1";println!("{}",x.terminal_is_empty());}
""".replace("ACTUAL",actual)
out=root / "🗑️generated/28";out.mkdir(parents=True,exist_ok=True);program=out / "run-close-owner-hunk.rs"; binary=out / "run-close-owner-hunk";program.write_text(harness)
subprocess.run([sys.argv[1],"--edition=2021","--crate-name","run_close_owner",str(program),"-o",str(binary)],check=True,timeout=12)
cases=json.loads((root / "🧫️run-close-owners.json").read_text())["cases"];db=sqlite3.connect(":memory:"); failures=[]
for case in cases:
    actual=subprocess.check_output([str(binary),case["owner"],str(int(case["transferred"])),str(int(case["remnant"])),str(int(case["closing"]))],text=True).strip()=="true"; oracle=bool(db.execute("select ? and ? and not ?",(case["closing"],case["transferred"],case["remnant"])).fetchone()[0]); assert oracle==case["terminal"]
    if actual!=oracle: failures.append(case["owner"])
print("false terminal owners:", failures)
if failures: raise SystemExit(1)
