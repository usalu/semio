"""🧪 Exercise actual result protocol registration gates with a SQLite reference."""

import json
from pathlib import Path
import sqlite3
import sys


stage=Path(".cache/drproof")
paths=json.loads((stage/"stage.json").read_bytes())["bases"]
registry_path=next(path for path in paths if "window-kits" in path)
proof_path=next(path for path in paths if "🏛️reserved" in path)
registry=(stage/"tree"/registry_path).read_text()
proof=(stage/"tree"/proof_path).read_text()
lookup=registry[registry.index("    pub fn app_result_commands("):registry.index("    #[doc(hidden)]\n    pub async fn app_command(")]
validation=proof[proof.index("fn validate_tool_result_protocols("):proof.index("/// 🚪️ Admits each proof row only")]
assert "validate_tool_result_protocols(registry, registrations)?;" in proof
prefix = r'''
use std::collections::{BTreeMap,BTreeSet};
extern crate self as semio_framework;
extern crate self as semio_plugin_decl_app;
pub mod tool_contract{pub use super::ArtifactToolPublicationLane;}
#[derive(PartialEq,Eq)] pub enum ArtifactToolPublicationLane { QueryResult, Artifact }
#[derive(PartialEq,Eq)] pub enum ToolExecutionShape { Resumable, Bounded }
#[derive(PartialEq,Eq)] pub enum InteractiveJobClassification { Migrated, Unclassified }
#[derive(PartialEq,Eq)] pub enum ActionKind{View,Interaction}
pub enum FaultOrigin{Framework}
pub struct FaultCode;
impl FaultCode{fn new(_: &str)->Self{Self}}
pub struct Fault;
impl Fault{fn new(_: FaultOrigin,_:FaultCode,_:&str)->Self{Self}}
struct Execution{interactive_job:InteractiveJobClassification,result_protocol:Option<String>}
struct Semantics{execution:Execution}
struct CommandDefinition{id:String,kind:ActionKind,in_palette:bool,semantics:Semantics}
struct Def{commands:Vec<CommandDefinition>}
struct Native{definition:Def}
impl Native{fn definition(&self)->&Def{&self.definition}}
struct AppActionRegistry{native:Option<Native>,app_commands:BTreeMap<String,CommandDefinition>}
struct Contract{shape:ToolExecutionShape}
struct ArtifactToolRegistration{publication_lanes:&'static[ArtifactToolPublicationLane],contract:Contract}
impl AppActionRegistry{
'''
tail=r'''
fn make_command(marker:Option<&str>,id:&str,view:bool,palette:bool,migrated:bool)->CommandDefinition {
    CommandDefinition{id:id.into(),kind:if view{ActionKind::View}else{ActionKind::Interaction},in_palette:palette,
        semantics:Semantics{execution:Execution{result_protocol:marker.map(str::to_owned),interactive_job:if migrated{InteractiveJobClassification::Migrated}else{InteractiveJobClassification::Unclassified}}}}
}
fn check(marker:Option<&str>,id:&str,view:bool,palette:bool,migrated:bool,registered:bool,result_lane:bool,resumable:bool,native:bool)->bool {
    let commands=if native{vec![make_command(marker,id,view,palette,migrated)]}else{Vec::new()};
    let fallback=if native{BTreeMap::new()}else{BTreeMap::from([(id.into(),make_command(marker,id,view,palette,migrated))])};
    let registry=AppActionRegistry{native:native.then_some(Native{definition:Def{commands}}),app_commands:fallback};
    let mut rows=BTreeMap::new();
    if registered {
        let publication_lanes: &[_]=if result_lane { &[ArtifactToolPublicationLane::QueryResult] } else { &[ArtifactToolPublicationLane::Artifact] };
        let shape=if resumable {ToolExecutionShape::Resumable} else {ToolExecutionShape::Bounded};
        rows.insert(id.into(),ArtifactToolRegistration{publication_lanes,contract:Contract{shape}});
    }
    validate_tool_result_protocols(&registry,&rows).is_ok()
}
'''
db=sqlite3.connect(":memory:")
fixture=json.loads((Path(__file__).parent/"draw-range-result-registration-cases.json").read_bytes())
def code(value):
    return str(value).lower() if isinstance(value,bool) else json.dumps(value)
for case in fixture:
    row=case.copy()
    name=row.pop("name")
    expect=row.pop("allowed")
    args=[row[key] for key in ["marker","id","view","palette","migrated","registered","resultLane","resumable","native"]]
    result=db.execute("select case when ?1 is null then not (?6 and ?7) else ?1='tree-range-ready-v1' and ?2='prepareLayersRange' and ?3 and not ?4 and ?5 and ?6 and ?7 and ?8 end",args[:8]).fetchone()[0]
    assert bool(result)==expect,name
    args[0]="None" if args[0] is None else "Some("+code(args[0])+")"
    rustargs=", ".join([args[0]]+[code(x) for x in args[1:]])
    tail+=f"\n#[test]\nfn case_{name}(){{assert_eq!(check({rustargs}),{code(expect)});}}\n"
out=Path(sys.argv[1]);out.parent.mkdir(parents=True,exist_ok=True)
out.write_text(prefix+lookup+"}\n"+validation+tail)
print(len(fixture),"SQLite-backed native registration cases")
