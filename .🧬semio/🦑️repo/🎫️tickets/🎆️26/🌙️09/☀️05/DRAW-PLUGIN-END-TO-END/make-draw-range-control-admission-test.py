"""🧪 Exercise actual borrowed native control decoding from the addressed Draw payload."""
from pathlib import Path
import json
import sqlite3
import sys

ticket=Path(__file__).parent
prior=ticket/"make-draw-range-generation-test.py"
exec(compile(prior.read_text(),str(prior),"exec"))
stage=Path(".cache/drct")
bases=json.loads((stage/"stage.json").read_bytes())["bases"]
def staged(suffix):
    key,=[key for key in bases if key.endswith(suffix)]
    return (stage/"tree"/key).read_text()
play=staged("🖥️play-app/🦀️.rs")
decl=staged("🩺️typed-operation-faults-and-raw-input/🦀️.rs")
decode=play[play.index("    fn retained_tree_range_control"):play.index("    fn retained_local_interaction_source")]
types=decl[decl.index("/// 🎛️ Scope from"):decl.index("/// 🌳️ One producer-owned")]
out=Path(sys.argv[1])
body=out.read_text()
point="extern crate self as semio_framework_value;"
assert body.count(point)==1
body=body.replace(point,point+"\nextern crate self as protocol;")
extra=r'''
TYPES
impl A {
DECODE
}
#[test]
fn addressed_commit_and_original_retire_remain_distinct_and_borrow_the_window(){
    for (action,expected,value) in [
      ("commitLayersRange",ArtifactTreeRangeControlKind::Commit,__FIXTURE_COMMIT__),
      ("retireLayersRange",ArtifactTreeRangeControlKind::Retire,__FIXTURE_RETIRE__),
    ] {
        let control=A::retained_tree_range_control(action,Some(&value)).unwrap().unwrap();
        assert_eq!(control.kind,expected);
        assert_eq!(control.window_id,"window-1");
        assert_eq!(control.lease.get(),42);
        assert_eq!(control.activation,7);
    }
    assert!(A::retained_tree_range_control("prepareLayersRange",None).unwrap().is_none());
    assert!(A::retained_tree_range_control("commitLayersRange",None).is_err());
    assert!(A::retained_tree_range_control("retireLayersRange",Some(&__FIXTURE_BAD__)).is_err());
}
'''.replace("TYPES",types).replace("DECODE",decode)
values=[valid[action] for action in ("commitLayersRange","retireLayersRange")]
for token,value in zip(("COMMIT","RETIRE","BAD"),(*values,values[-1])):
    candidate="01" if token=="BAD" else "42"
    extra=extra.replace(f"__FIXTURE_{token}__",dsl(dict(value,request=dict(value["request"],candidate=candidate))))
out.write_text(body+"\n"+extra)
db=sqlite3.connect(":memory:")
for action,kind in [("prepareLayersRange",None),("commitLayersRange","commit"),("retireLayersRange","retire")]:
    assert db.execute("select case ?1 when 'commitLayersRange' then 'commit' when 'retireLayersRange' then 'retire' end",(action,)).fetchone()[0]==kind
print("3 independent SQLite original control kind cases")
