"""🧪 Exercise actual ownership transfer with neutral Draw shape fixtures."""
import hashlib
import json
from pathlib import Path
import re
import sys

ticket=Path(__file__).parent
prior=ticket/"make-draw-range-command-admission-test.py"
content=prior.read_text()
exec(compile(content[:content.index("suite = r")],str(prior),"exec"))
stage=Path(".cache/drov")
manifest=json.loads((stage/"stage.json").read_bytes())
files={}
for name,digest in manifest["bases"].items():
    path=Path(name)
    assert (hashlib.sha256(path.read_bytes()).hexdigest() if path.exists() else None)==digest
    files[name]=(stage/"tree"/path).read_text()
leaf,=[body for name,body in files.items() if "owned-command" in name]
leaf=re.sub(r"^\s*#\[derive\(Clone, Debug, PartialEq, semio_framework_value::ToValue.+\n\s*#\[dsl\(keyword = \$key\)\]", "", leaf, flags=re.M)
for action in ("Prepare","Commit","Retire"):
    assert any(f"{action}LayersRange" in body for name,body in files.items() if "/✏️editor/🦀️.rs" in name)
stubs=r'''
extern crate self as semio_plugin;
pub struct DrawingSnapshot;
pub struct DrawingMutation;
pub struct DrawingSession;
pub struct NoConfig;
pub struct NoConfigMutation;
pub struct ArtifactView<'a,T>(&'a T);
pub struct ConfigView<'a,T>(&'a T);
pub struct Emit<M,C>(M,C);
#[derive(Debug)]
pub struct Fault;
pub enum FaultOrigin{App}
pub struct FaultCode;
impl FaultCode{pub fn new(_: &str)->Self{Self}}
impl Fault{pub fn new(_:FaultOrigin,_:FaultCode,_:&str)->Self{Self}}
pub enum DrawingCommand{
 PrepareLayersRange(owned_range_command::prepare_layers_range::PrepareLayersRange),
 CommitLayersRange(owned_range_command::commit_layers_range::CommitLayersRange),
 RetireLayersRange(owned_range_command::retire_layers_range::RetireLayersRange),
 Ordinary,
}
'''
laws=r'''
#[cfg(test)] mod owned_tests {
use super::*;
fn address(value:&DslValue)->*const (String,DslValue){
 let DslValue::Object(entries)=value else{panic!("expected original object")};
 entries.as_ptr()
}
fn transfer(action:&str,value:DslValue){
 let at=address(&value);let mut original=Some(value);
 let owned=owned_range_command::take_from_action(action,&mut original).unwrap().unwrap();
 assert_eq!(address(owned_range_command::arguments(&owned).unwrap()),at);
 assert!(original.is_none());
 assert!(matches!((action, owned),
 ("prepareLayersRange",DrawingCommand::PrepareLayersRange(_)) |
 ("commitLayersRange",DrawingCommand::CommitLayersRange(_)) |
 ("retireLayersRange",DrawingCommand::RetireLayersRange(_))));
}
'''
valid={}
for item in case["cases"]:
    if item["allowed"]:
        valid.setdefault(item["action"],item["arguments"])
assert set(valid)=={"prepareLayersRange","commitLayersRange","retireLayersRange"}
for index,(action,item) in enumerate(valid.items()):
    laws+=f'#[test] fn original_command_{index}(){{transfer({text(action)},{dsl(item)});}}\n'
bad=dict(valid["prepareLayersRange"])
bad["authority"]=dict(bad["authority"], generation="01")
laws+=f'''
#[test] fn unknown_or_invalid_action_preserves_original_arguments() {{
 let mut original=Some({dsl(bad)});
 let at=address(original.as_ref().unwrap());
 assert!(owned_range_command::take_from_action("addLayer",&mut original).is_none());
 assert!(owned_range_command::take_from_action("prepareLayersRange",&mut original).unwrap().is_err());
 assert_eq!(address(original.as_ref().unwrap()),at);
}}
}}
'''
out=Path(sys.argv[1])
out.parent.mkdir(parents=True,exist_ok=True)
out.write_text(prefix+stubs+"\nmod range_command {\n"+source+"\n}\nmod owned_range_command {\n"+leaf+"\n}\n"+laws)
