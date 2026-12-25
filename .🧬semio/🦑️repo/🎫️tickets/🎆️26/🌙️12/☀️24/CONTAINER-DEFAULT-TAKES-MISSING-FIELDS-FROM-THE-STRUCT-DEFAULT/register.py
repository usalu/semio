"""🧪️ Usage: register.py on|off; mounts or unmounts the container default tests, refusing when a mount is not in the expected state."""
import sys
R='/Users/ueli/Documents/semio/';V=R+'🧰️framework/🔨️modules/🌱️value/'
MOUNT='#[cfg(test)]\n#[path = "🧪️tests/🦀️.rs"]\nmod tests;\n'
D=V+'✨️derive/📦️packages/🦀️rust/Cargo.toml';N=V+'🛬️decode/🧳️owned/🧪️tests/📖️public/🦀️.rs'
SUN=R+'🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits/🌍️world3d/☀️sun/🦀️.rs'
REM=R+'✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/⚙️reconstruction-params/🦀️.rs'
DAG=R+'✏️s/🔌️plugins/🕸️dag/🗿️artifacts/🕸️dag/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config/🧪️tests/🔬️unit/🦀️.rs'
DAGTEST='''
/// 🌱️ A partly written camera keeps the authored zoom, exactly as serde reads it.
#[test]
fn a_partly_written_config_keeps_the_authored_zoom() {
    for input in [serde_json::json!({}), serde_json::json!({ "cameraX": 4.0 }), serde_json::json!({ "cameraZoom": 0.0 })] {
        let oracle = serde_json::from_value::<DagConfig>(input.clone()).expect("serde container default");
        assert_eq!(<DagConfig as semio_framework_value::FromValue>::from_value(semio_framework_value::DslValue::from(&input)).expect("plain"), oracle);
    }
}
'''
E=[(D,'[[test]]\nname = "flatten_with_skip"','[[test]]\nname = "container_default"\npath = "../../🧪️tests/🌱️container-default/🦀️.rs"\n\n[[test]]\nname = "flatten_with_skip"'),
(N,'RetireOwned,NativeReceive,ToValue};','RetireOwned,NativeReceive,ToValue,FromValue};'),
(N,'intrinsic::{ToValue,NativeEncodeControl,ValueShape};','intrinsic::{ToValue,FromValue,DecodedValue,ValueEdit,NativeEncodeControl,ValueShape};'),
(N,'#[path="../🦀️.rs"]mod fields;\n','#[path="../🦀️.rs"]mod fields;\n#[path="../🌱️container-default/🦀️.rs"]mod container_default;\n')]
TAIL=[(SUN,MOUNT),(REM,MOUNT),(DAG,DAGTEST)]
on=sys.argv[1]=='on';out={}
get=lambda p:out.get(p) or open(p).read()
for p,off,new in E:
    s=get(p);old,to=(off,new) if on else (new,off)
    assert s.count(old)==1 and (not on or s.count(new)==0),p
    out[p]=s.replace(old,to)
for p,t in TAIL:
    s=get(p);assert s.endswith(t)!=on,p
    out[p]=s+t if on else s[:-len(t)]
for p,s in out.items(): open(p,'w').write(s)
print(sys.argv[1],len(out),'files')
