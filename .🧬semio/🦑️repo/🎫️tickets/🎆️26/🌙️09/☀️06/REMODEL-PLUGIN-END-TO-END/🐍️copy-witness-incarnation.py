from pathlib import Path
import json,sqlite3,subprocess
root=Path.cwd();ticket=root/".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
rows=json.loads((root/"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document/🧪️tests/🚪️public/copy-incarnation.json").read_text())
source=(root/"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document/🗄️document-archive-load/🦀️.rs").read_text()
a=source.index("pub struct ArchiveCopyRoot {");b=source.index("\n\n#[doc(hidden)]",a);code=source[a:b]
new="destination_incarnation" in code
ctor='ArchiveCopyRoot::new("source","target",7,2)' if new else 'ArchiveCopyRoot::new("source","target",7)'
checks=[]
for row in rows:
 args=f'"{row["id"]}",{row["generation"]}'+(f',{row["incarnation"]}' if new else '')
 checks.append(f'assert_eq!(root.matches_destination({args}),{str(row["allowed"]).lower()});')
program='mod store{pub const MEMBER_OPEN_IDENTITY_BYTES:usize=256;}\n'+code+'\nfn main(){let root='+ctor+'.unwrap();'+''.join(checks)+'}'
out=ticket/'🗑️generated/28/copy-incarnation';out.mkdir(parents=True,exist_ok=True)
rustc=Path.home()/'.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc'
subprocess.run([str(rustc),'--edition=2021','-Awarnings','-','-o',str(out/'check')],input=program,text=True,check=True,timeout=12)
subprocess.run([str(out/'check')],check=True,timeout=5)
db=sqlite3.connect(':memory:')
for row in rows:
 observed=db.execute('select ? = ? and ? = ? and ? = ?', (row['id'],'target',row['generation'],7,row['incarnation'],2)).fetchone()[0]
 assert bool(observed)==row['allowed']
staging=(root/'🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📄️docs/🦠️envelope/📥️staging/🪜️maintenance-ladder/🦀️.rs').read_text()
assert 'ArchiveCopyRoot::capture(&target.id, stores.store.generation_now(), child_composition.document_incarnation)' in staging
assert 'root.matches_destination(&stores.store.envelope().id, stores.store.generation_now(), child_composition.document_incarnation)' in staging
print('actual root, wired incarnation, and SQLite witness agree on all cases')
