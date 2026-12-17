"""🧪 Exercise both mounted source checks and the exact Prepare variant adapter."""
import json
from pathlib import Path
import sqlite3
import sys
import zipfile

out=Path(sys.argv[1])
prior=Path(__file__).with_name("make-draw-range-owned-command-test.py")
exec(compile(prior.read_text(),str(prior),"exec"))
stage=Path(".cache/drfa")
bases=json.loads((stage/"stage.json").read_bytes())["bases"]
with zipfile.ZipFile(sys.argv[2]) as peer:
    cut=json.loads(peer.read("manifest.json"))
for name,base in bases.items():
    assert base is not None and name in cut["live"]
    assert hashlib.sha256(Path(name).read_bytes()).hexdigest()==cut["live"][name]
    with zipfile.ZipFile(sys.argv[2]) as peer:
        assert hashlib.sha256(peer.read("peer/"+base)).hexdigest()==base
def staged(suffix):
    key,=[key for key in bases if key.endswith(suffix)]
    return (stage/"tree"/key).read_text()
play=staged("🖥️play-app/🦀️.rs")
guard=staged("⌨️typed-command/🦀️.rs")
adapter=play[play.index("    fn retained_local_interaction_source("):play.index("    fn handle(")]
check=guard[guard.index("        if let Some(observed) = A::retained_local_interaction_source"):guard.index("        Ok(TypedCommandRoots {")]
assert check and adapter
input_data=valid["prepareLayersRange"]
suite=r'''
struct A;
impl A {
ADAPTER
}
struct Meta {instance_id:u32}
struct Mounted {current:Option<LocalInteractionIdentity>}
fn plugin_sdk_fault(_: &str)->Fault{Fault}
impl Mounted {
    fn capture_local_interaction_identity(&mut self)->Option<LocalInteractionIdentity>{self.current.take()}
    fn preflight(&mut self, command:&DrawingCommand, meta:Meta, canonical_base_revision:[u8;32])->Result<(),Fault>{
CHECK
        Ok(())
    }
}
#[test]
fn the_actual_prepare_case_reuses_the_original_source_authority(){
    let mut args=Some(INPUT);
    let command=owned_range_command::take_from_action("prepareLayersRange",&mut args).unwrap().unwrap();
    let expected=A::retained_local_interaction_source(&command).unwrap().unwrap();
    for state in 0..7 {
        let mut current=A::retained_local_interaction_source(&command).unwrap();
        let mut meta=Meta{instance_id:expected.app_instance_id};
        let mut captured_doc=expected.document_revision;
        match state {
            1=>current.as_mut().unwrap().topology_revision[31]^=1,
            2=>current.as_mut().unwrap().revision[31]^=1,
            3=>current.as_mut().unwrap().generation-=1,
            4=>captured_doc[31]^=1,
            5=>meta.instance_id+=1,
            6=>current=None,
            _=>{},
        }
        let mut mounted=Mounted{current};
        assert_eq!(mounted.preflight(&command,meta,captured_doc).is_ok(),state==0);
    }
    let mut mounted=Mounted{current:None};
    assert!(mounted.preflight(&DrawingCommand::Ordinary,Meta{instance_id:47},[0;32]).is_ok());
}
'''.replace("ADAPTER",adapter).replace("CHECK",check).replace("INPUT",dsl(input_data))
out.write_text(out.read_text()+"\n"+suite)
db=sqlite3.connect(":memory:")
for index in range(7):
    mounted=[4,5,6,7,9,10]
    observed=mounted.copy()
    if index: mounted[index-1]+=1
    assert bool(db.execute("select (?1,?2,?3,?4,?5,?6)=(?7,?8,?9,?10,?11,?12)",mounted+observed).fetchone()[0])==(index==0)
print("7 independent SQLite factory source cases")
