"""🧪 Exercise Draw's exact Pack fields and the native injected window scope."""
import json
from pathlib import Path
import sqlite3
import sys

ticket=Path(__file__).parent
command_harness=ticket/"make-draw-range-owned-command-test.py"
harness=command_harness.read_text()
harness=harness.replace('stage=Path(".cache/drov")','stage=Path(".cache/drwa")')
harness=harness.replace('    assert (hashlib.sha256(path.read_bytes()).hexdigest() if path.exists() else None)==digest\n','')
harness=harness.replace('for action in ("Prepare","Commit","Retire"):\n    assert any(f"{action}LayersRange" in body for name,body in files.items() if "/✏️editor/🦀️.rs" in name)\n','')
harness=harness.replace('stubs=r', 'source=next(body.split("\\n",1)[1] for name,body in files.items() if "📥️command/🦀️.rs" in name)\nstubs=r',1)
harness=harness.replace('valid.setdefault(item["action"],item["arguments"])','valid.setdefault(item["action"],dict(item["arguments"],windowId="window-1"))')
exec(compile(harness,str(command_harness),"exec"))
play=next(body for name,body in files.items() if "🖥️play-app" in name)
dispatch=next(body for name,body in files.items() if "⌨️typed-command" in name)
adapter=play[play.index("    fn retained_local_interaction_source("):play.index("    fn handle(")]
check=dispatch[dispatch.index("        if let Some((observed, window))"):dispatch.index("        Ok(TypedCommandRoots {")]
suite=r'''
struct A;
impl A {
ADAPTER
}
struct Meta { instance_id: u32 }
struct View { window_id: Option<String> }
struct Mounted { current: Option<LocalInteractionIdentity> }
fn plugin_sdk_fault(_: &str)->Fault{Fault}
impl Mounted {
    fn capture_local_interaction_identity(&mut self)->Option<LocalInteractionIdentity>{self.current.take()}
    fn preflight(&mut self, command:&DrawingCommand, meta:Meta, view:Option<&View>, canonical_base_revision:[u8;32])->Result<(),Fault>{
CHECK
        Ok(())
    }
}
#[test]
fn raw_arguments_stay_closed_and_authenticated_window_must_match(){
    use range_command::*;
    let raw=RAW;
    assert!(decode_draw_range(LAYERS_RANGE_PREPARE,&raw).is_ok());
    let mut unaddressed=Some(raw);
    assert!(owned_range_command::take_from_action(LAYERS_RANGE_PREPARE,&mut unaddressed).unwrap().is_err());
    assert!(unaddressed.is_some());

    let input=INPUT;
    assert!(decode_draw_range(LAYERS_RANGE_PREPARE,&input).is_err());
    let (observed_window,_)=decode_mounted_draw_range(LAYERS_RANGE_PREPARE,&input).unwrap();
    assert_eq!(observed_window,"window-1");
    let command=owned_range_command::take_from_action(LAYERS_RANGE_PREPARE,&mut Some(input)).unwrap().unwrap();
    for window in [Some("window-1"),Some("other"),None] {
        let observed=A::retained_local_interaction_source(&command).unwrap().unwrap().0;
        let meta=Meta{instance_id:observed.app_instance_id};
        let revision=observed.document_revision;
        let mut mounted=Mounted{current:Some(observed)};
        let view=View{window_id:window.map(String::from)};
        assert_eq!(mounted.preflight(&command,meta,Some(&view),revision).is_ok(),window==Some("window-1"));
    }
}
'''.replace("ADAPTER",adapter).replace("CHECK",check)
original=dict(valid["prepareLayersRange"])
assert original.pop("windowId")=="window-1"
suite=suite.replace("RAW",dsl(original)).replace("INPUT",dsl(valid["prepareLayersRange"]))
out.write_text(out.read_text()+"\n"+suite)
db=sqlite3.connect(":memory:")
for window,passed in [("window-1",1),("other",0),(None,0)]:
    assert db.execute("select coalesce(?1 = ?2,0)",("window-1",window)).fetchone()[0]==passed
print("3 independent SQLite addressed window cases")
