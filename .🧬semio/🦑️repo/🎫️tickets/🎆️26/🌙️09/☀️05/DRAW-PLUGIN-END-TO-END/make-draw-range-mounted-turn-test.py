"""🧪 Exercise actor adoption by a later exchange of the same mounted operation."""
from pathlib import Path
import sqlite3
import sys

ticket=Path(__file__).parent
prior=ticket/"make-draw-range-adopt-selection-test.py"
exec(compile(prior.read_text(),str(prior),"exec"))
out=Path(sys.argv[1])
body=out.read_text()
assert body.count(methods("drad"))==1
body=body.replace(methods("drad"),methods("drtb"))
body=body.replace("use std::collections::BTreeMap;",r'''
#[derive(Clone, Copy)]
pub struct Operation { pub operation:(u64,), pub generation:(u64,) }
fn test_mounted(operation:u64,generation:u64)->Operation{Operation{operation:(operation,),generation:(generation,)}}
use std::collections::BTreeMap;''',1)
body=body.replace("begin_prepared_tree_range(view,&observed,&mut candidates", "begin_prepared_tree_range(view,&observed,test_mounted(77,8),&mut candidates")
body=body.replace("begin_prepared_tree_range(view,&raw.source,&mut candidates", "begin_prepared_tree_range(view,&raw.source,test_mounted(77,8),&mut candidates")
body=body.replace('adopt_prepared_tree_range_completion(view,"window-1",lease','adopt_prepared_tree_range_completion(view,"window-1",test_mounted(77,8),lease')
body=body.replace('adopt_prepared_tree_range_completion(view,"window-2",lease','adopt_prepared_tree_range_completion(view,"window-2",test_mounted(77,8),lease')
body=body.replace('install_prepared_tree_range_wire(view,&candidates,&receipt,&mut completion','install_prepared_tree_range_wire(view,&candidates,&receipt,test_mounted(77,8),&mut completion')
body=body.replace('install_prepared_tree_range_wire(miss,&candidates,&receipt,&mut completion','install_prepared_tree_range_wire(miss,&candidates,&receipt,test_mounted(77,8),&mut completion')
point='    let (receipt,window)=actor.adopt_prepared_tree_range_completion'
assert body.count(point)==1
body=body.replace(point,'''    TURN.with(|v|v.set((121,21,2,8192,false)));
    assert!(actor.adopt_prepared_tree_range_completion(view,"window-1",test_mounted(78,8),lease,&mut candidates,&mut original,&mut mutations,&mut cx).unwrap().is_none());
    assert!(matches!(original,ArtifactQueryCompletion::PreparedTreeRange{original:Some(_),..}));
'''+point)
point="    assert_eq!(actor.install_prepared_tree_range_wire(view,&candidates,&receipt,test_mounted(77,8),&mut completion,&mut wire,&mut cx),Ok(true));"
assert body.count(point)==1
body=body.replace(point,'''    TURN.with(|v|v.set((122,22,2,8192,false)));
    assert_eq!(actor.install_prepared_tree_range_wire(view,&candidates,&receipt,test_mounted(77,9),&mut completion,&mut wire,&mut cx),Ok(false));
'''+point)
out.write_text(body)
db=sqlite3.connect(":memory:")
for mounted,receipt,pump,accepted in [(77,77,121,1),(77,77,77,1),(76,77,77,0)]:
    assert db.execute("select ?1 = ?2", (mounted,receipt)).fetchone()[0]==accepted
print("3 independent SQLite mounted-operation custody cases")
