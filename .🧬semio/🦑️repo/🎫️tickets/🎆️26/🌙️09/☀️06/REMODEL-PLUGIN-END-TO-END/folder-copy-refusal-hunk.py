import json,pathlib,sqlite3,subprocess
root=pathlib.Path.cwd()
ticket=root/".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
path=root/"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🚪️lifetime/📥️folder-load.rs"
text=path.read_text();start=text.index("        if request.key.instance != live.instance_id || matches!(request.action, Action::BeginCopy { .. })");end=text.index("\n",start);guard=text[start:end].strip()
assert guard=="if request.key.instance != live.instance_id || matches!(request.action, Action::BeginCopy { .. }) { return Ok(Reply::Refused); }"
rows=json.loads((ticket/"folder-copy-refusal.json").read_text());db=sqlite3.connect(":memory:");lines=[]
for r in rows:
 expected=bool(db.execute("select (?1 != ?2) or (?3 = 'begin-copy')",(r["instance"],r["live"],r["action"])).fetchone()[0]);assert expected==r["refused"],r
 action={"begin-copy":"BeginCopy {}","begin":"Begin {}","page":"Page {}"}[r["action"]];lines.append(f"{{ let mut count=0;let mut state={str(r['existing']).lower()};let result=probe(Live{{instance_id:{r['live']}}},Request{{key:Key{{instance:{r['instance']}}},action:Action::{action}}},&mut count,&mut state);assert_eq!(result==Reply::Refused,{str(expected).lower()});assert_eq!(count,{0 if expected else 1});assert_eq!(state,{str(r['existing'] if expected else False).lower()}); }}")
rs="#[derive(PartialEq,Debug)] enum Reply{Refused,Continued} enum Action{BeginCopy{},Begin{},Page{}} struct Key{instance:u32} struct Request{key:Key,action:Action} struct Live{instance_id:u32} fn probe(live:Live,request:Request,count:&mut u32,state:&mut bool)->Result<Reply,()> {"+guard+"*count+=1;*state=false;Ok(Reply::Continued)} fn main(){"+"\n".join(lines).replace("let result=probe(","let result=probe(").replace("},&mut count,&mut state);assert_eq!(result==Reply::Refused","},&mut count,&mut state).unwrap();assert_eq!(result==Reply::Refused")+"}\n"
out=ticket/"🗑️generated/folder-copy-refusal";out.mkdir(parents=True,exist_ok=True)
rustc="/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc"
subprocess.run([rustc,"--edition=2021","-Awarnings","-","-o",str(out/"check")],input=rs,text=True,check=True,timeout=12);subprocess.run([str(out/"check")],check=True,timeout=5);print(f"{len(rows)} guard vectors match SQLite; actual source guard extracted, runtime body mocked")
