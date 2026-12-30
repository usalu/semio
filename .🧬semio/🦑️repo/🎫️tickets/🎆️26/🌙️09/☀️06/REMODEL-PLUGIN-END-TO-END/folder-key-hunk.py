import json,pathlib,sqlite3,subprocess
root=pathlib.Path.cwd()
base=root/"🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/📦️archive/🛬️ingress"
ticket=root/".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
rows=json.loads((base/"🧪️tests/🧫️fixtures/📬️folder-load-wire/🗝️key.json").read_text())
db=sqlite3.connect(":memory:")
checks=[]
for r in rows:
 action=r["action"];i=int(r["instance"]);a=int(r["activation"]);l=int(r["lifetime"]);q=int(r["sequence"])
 valid=bool(db.execute("select ? > 0 and ? > 0 and ? < 4611686018427387904 and (case when ? in ('begin','begin-copy') then ?=0 and ?=0 else ?>0 and ?>0 end)",(i,q,q,action,a,l,a,l)).fetchone()[0]);assert valid==r["valid"],r
 kind={"begin":"Begin {seal,document:\"d\",schema:\"s\"}","begin-copy":"BeginCopy {seal,document:\"d\",schema:\"s\"}","page":"Page {offset:0,bytes:&[1]}","finish":"Finish","publish":"Publish","cancel":"Cancel"}[action]
 checks.append(f"{{ let key=FolderArchiveLoadKey{{instance:{i},activation:{a},lifetime:{l},sequence:{q}}}; let action=FolderArchiveLoadAction::{kind}; let request=FolderArchiveLoadRequest{{key,action}}; let result=request.encode(); assert_eq!(result.is_some(),{str(valid).lower()},\"row {len(checks)}\"); if let Some(bytes)=result {{ assert_eq!(FolderArchiveLoadRequest::decode(&bytes),Some(request)); }} }}")
source=(base/"📥️folder-load.rs").read_text()
rs="#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct DocumentArchiveIngressSeal { pub bytes: usize, pub sha256:[u8;32] }\npub const DOCUMENT_ARCHIVE_INGRESS_PAGE_BYTES:usize=4096;\nmod wire {\n"+source+"\n}\nfn main(){use wire::*; let seal=DocumentArchiveIngressSeal {bytes:6,sha256:[0;32]};"+"\n".join(checks)+"}\n"
out=ticket/"🗑️generated/folder-key-hunk";out.mkdir(parents=True,exist_ok=True)
rustc="/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc"
subprocess.run([rustc,"--edition=2021","-Awarnings","-","-o",str(out/"check")],input=rs,text=True,check=True,timeout=12)
subprocess.run([str(out/"check")],check=True,timeout=5)
print(f"{len(rows)} neutral key cases: SQLite and actual Rust wire module agree (seal and page constant mocked)")
