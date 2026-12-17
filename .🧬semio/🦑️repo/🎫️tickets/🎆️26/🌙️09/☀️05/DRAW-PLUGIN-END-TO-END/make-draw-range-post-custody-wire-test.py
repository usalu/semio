"""🧪 Exercise actual actor Ready handoff on the transferred completion."""
import json
from pathlib import Path
import sqlite3
import sys

ticket=Path(__file__).parent
prior=ticket/"make-draw-range-ready-receipt-test.py"
exec(compile(prior.read_text(),str(prior),"exec"))
out=Path(sys.argv[1])
body=out.read_text()
assert body.count(methods("drrc"))==1
body=body.replace(methods("drrc"),methods("drpt"))
start=body.index("use std::collections::BTreeMap;")
body=body[:start]+r'''
extern crate self as semio_plugin_decl_app;
extern crate self as semio_framework_actor;
pub mod typed_operation_page {pub const TYPED_OPERATION_RESULT_PAGE_BYTES:usize=4096;}
pub mod tool_contract {
    pub enum ArtifactQueryCompletion {
        PreparedTreeRange { original:Option<()>, operation:u64, generation:u64 },
        Wire(Vec<u8>),
    }
}
'''+body[start:]
point="    assert!(actor.prepared_tree_range_is_ready(view,&candidates,&receipt));"
assert body.count(point)==1
body=body.replace(point,point+r'''
    use tool_contract::ArtifactQueryCompletion;
    let mut completion=ArtifactQueryCompletion::PreparedTreeRange{original:Some(()),operation:77,generation:8};
    let mut wire=Some(vec![0,7,9]);
    let at=wire.as_ref().unwrap().as_ptr();
    TURN.with(|v|v.set((77,8,2,8192,false)));
    assert_eq!(actor.install_prepared_tree_range_wire(view,&candidates,&receipt,&mut completion,&mut wire,&mut cx),Ok(false));
    completion=ArtifactQueryCompletion::PreparedTreeRange{original:None,operation:77,generation:8};
    assert_eq!(actor.install_prepared_tree_range_wire(miss,&candidates,&receipt,&mut completion,&mut wire,&mut cx),Ok(false));
    assert_eq!(wire.as_ref().unwrap().as_ptr(),at);
    assert_eq!(actor.install_prepared_tree_range_wire(view,&candidates,&receipt,&mut completion,&mut wire,&mut cx),Ok(true));
    assert!(wire.is_none());
    let ArtifactQueryCompletion::Wire(bytes)=completion else{panic!("post-custody wire")};
    assert_eq!(bytes.as_ptr(),at);
''')
out.write_text(body)
db=sqlite3.connect(":memory:")
for original,lease,currency,ready in [(1,1,1,0),(0,0,1,0),(0,1,0,0),(0,1,1,1)]:
    assert db.execute("select not ?1 and ?2 and ?3",(original,lease,currency)).fetchone()[0]==ready
print("4 independent SQLite post-custody Ready cases")
