from pathlib import Path
import json, sqlite3, subprocess
root=Path(__file__).parent
base=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/✏️editor/🎮️commands')
source=(base/'🦀️.rs').read_text()
a=source.index('macro_rules! tools {');b=source.index('/// 🪪️ The static id of `action`.',a)
production=source[a:b]
assert 'window_transient: window_write(&session)' in source
rows=json.loads((base/'🧪️tests/lanes.json').read_text())
gate=Path('🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs').read_text()
expression='(!ephemeral.window_transient.is_empty() && !publication_lanes.contains(&ArtifactToolPublicationLane::WindowTransient))'
assert expression in gate
pre='''#[derive(Clone,Copy,Debug,PartialEq,Eq)] enum ArtifactToolPublicationLane { Artifact, Transient, WindowTransient, Interaction, HostOnly }
#[derive(Clone,Copy)] struct ArtifactToolPublicationContract { tool_id: &'static str, lanes: &'static [ArtifactToolPublicationLane] }
mod semio_s_artifact_stdio_contract { pub mod editing { pub const SET_SNAPSHOT_VALUE_ACTION_ID:&str="snapshot-set"; pub const INSERT_SNAPSHOT_VALUE_ACTION_ID:&str="snapshot-insert"; pub const REMOVE_SNAPSHOT_VALUE_ACTION_ID:&str="snapshot-remove"; pub const MOVE_SNAPSHOT_VALUE_ACTION_ID:&str="snapshot-move"; pub const RENAME_SNAPSHOT_KEY_ACTION_ID:&str="snapshot-rename"; pub const REPLACE_SNAPSHOT_SOURCE_ACTION_ID:&str="snapshot-replace"; } }
'''
code=[pre,'struct Ephemeral { window_transient: Vec<u8> }',production,'#[test] fn lanes() {','for contract in PUBLICATION_CONTRACTS { assert!(contract.lanes.contains(&ArtifactToolPublicationLane::WindowTransient), "{}", contract.tool_id); assert!(!contract.lanes.contains(&ArtifactToolPublicationLane::Transient)); } assert_eq!(PUBLICATION_CONTRACTS.len(),TOOL_IDS.len()); println!("contract-count:{}",PUBLICATION_CONTRACTS.len());']
db=sqlite3.connect(':memory:');db.execute('create table contracts(id text primary key, artifact integer)')
for row in rows:
    db.execute('insert into contracts values(?,?)',(row['id'],row['artifact']))
    expected=str(row['artifact']).lower()
    code.append('let row=PUBLICATION_CONTRACTS.iter().find(|c|c.tool_id=='+json.dumps(row['id'])+').unwrap(); let artifact=row.lanes.contains(&ArtifactToolPublicationLane::Artifact); assert_eq!(artifact,'+expected+'); println!("lane-case:{}:{}",row.tool_id,u8::from(artifact));')
assert db.execute('select count(*) from contracts where artifact=1').fetchone()[0]==4
assert db.execute('select count(*) from contracts where artifact=0').fetchone()[0]==4
code.append('let ephemeral=Ephemeral{window_transient:vec![1]}; let publication_lanes=DOCUMENT_LANES; assert!(!'+expression+'); let publication_lanes=&[ArtifactToolPublicationLane::Transient]; assert!('+expression+');')
code.append('}')
out=root/'🗑️generated';out.mkdir(exist_ok=True)
src=out/'dwg-lanes.rs';binary=out/'dwg-lanes';src.write_text('\n'.join(code))
subprocess.run(['rustc','--edition=2021','--test',str(src),'-o',str(binary)],check=True)
result=subprocess.run([str(binary.resolve()),'--nocapture'],check=True,text=True,capture_output=True)
actual={}
for line in result.stdout.splitlines():
    marker='lane-case:'
    if marker in line:
        name,value=line.split(marker,1)[1].split(':')
        actual[name]=int(value)
assert actual==dict(db.execute('select id,artifact from contracts'))
print(result.stdout)
print(f'all production command lanes and {len(rows)} artifact cases match SQLite')
