"""🧪 Emit an exact staged Editor sparse frame for a browser paint witness."""
from hashlib import sha256
import json
import sys
from pathlib import Path
from zipfile import ZipFile

ticket=Path(__file__).parent.resolve()
root=ticket/"🗑️generated"
source=root/"draw-editor-sparse-frame-producer-dec13.zip"
with ZipFile(source) as archive:
    member,=(name for name in archive.namelist() if name.startswith("tree/"))
    canvas=archive.read(member).decode()
assert sha256(canvas.encode()).hexdigest()=="3890c691e638371b3b35b6d04e6bb305c13ea4096d66e1644b222fff705799a1"
encode=canvas[canvas.index("fn canvas_segment_edits("):canvas.index("pub fn render(")]
if "--source-address-fusion" in sys.argv:
    source=root/"draw-editor-source-address-fusion-dec13.zip"
    assert sha256(source.read_bytes()).hexdigest()=="ea0d82b36468c5919ac90a18f593c38c48aa30a1410da5b7a9046ffa2bd4628e"
    with ZipFile(source) as archive:
        member,=(name for name in archive.namelist() if name.startswith("tree/✏️s/") and "/✏️editor/" in name and name.endswith("/🖼️canvas/🦀️.rs"))
        current=archive.read(member).decode()
    assert sha256(current.encode()).hexdigest()=="4fe5e6ff3ce5bcf177924de2b8654da904d21ae1271fd81fe6cbc70068a3ca39"
    assert current[current.index("fn canvas_segment_edits("):current.index("pub fn render(")]==encode

original=ticket/"run-draw-sparse-path-edits-dec13.py"
body=original.read_text().replace('out=root/"spg"','out=root/"spw"')
body=body.replace('"semio_s_artifact_draw_drawing_geometry=","semio_s_artifact_draw_drawing_model="',
    '"semio_s_artifact_draw_drawing_geometry=","semio_s_artifact_draw_drawing_model=","semio_framework_value=","semio_framework_pack_json="')
body=body.replace('use std::hint::black_box;','use std::hint::black_box;\nuse semio_framework_value::{DslValue, ToValue};\nENCODER')
marker='harness="""'
assert body.count(marker)==1
emit=r"""
    let source = [
        PathSegment::Move {to:[-20.0,-20.0]},
        PathSegment::Line {to:[-6.0,-20.0]},
        PathSegment::Line {to:[-6.0,-6.0]},
        PathSegment::Line {to:[-20.0,-6.0]},
        PathSegment::Close,
    ];
    let points = [
        PathPointRef {index:1, point:PathPoint::Anchor},
        PathPointRef {index:2, point:PathPoint::Anchor},
    ];
    let edits = staged::translate_world_path_segment_edits(&source,&points,[1.,0.,0.,1.,0.,0.],[8.,0.]).unwrap();
    assert_eq!(edits.len(),2);
    let digest=std::env::args().nth(1).unwrap().parse::<u64>().unwrap();
    let patch=DslValue::object([("id".into(),"shape".to_value()),("segmentEdits".into(),canvas_segment_edits(&edits))]);
    println!("{}",canvas_frame(digest,vec![],vec![patch],vec![]));
    let mut large = vec![PathSegment::Move {to:[0.0,0.0]}];
    large.extend((1..32768).map(|index|PathSegment::Line {to:[f64::from(index),0.0]}));
    let point = [PathPointRef {index:32767,point:PathPoint::Anchor}];
    let sparse=staged::translate_world_path_segment_edits(&large,&point,[1.,0.,0.,1.,0.,0.],[8.,0.]).unwrap();
    let mut complete=large;
    complete[sparse[0].0]=sparse[0].1.clone();
    let patch = |kind: &str, value| DslValue::object([("id".into(),"shape".to_value()),(kind.into(),value)]);
    let wire = |patch| canvas_frame(digest,vec![],vec![patch],vec![]).len();
    let sparse_bytes=wire(patch("segmentEdits",canvas_segment_edits(&sparse)));
    let full_bytes=wire(patch("segments",complete.to_value()));
    assert!(sparse_bytes<300 && full_bytes>1_000_000);
    println!("32768-segment wire payload, one edit: complete={full_bytes} bytes sparse={sparse_bytes} bytes");

"""
cubic="--cubic" in sys.argv
if cubic:
    receipt_bytes=(root/"editor-native-node-command-receipt-dec13.json").read_bytes()
    receipt=json.loads(receipt_bytes)
    assert receipt=={"id":"curve","target":{"index":1,"point":"control1"},"world":[20,10],
                     "from":[10,20],"to":[20,30],"committed":1,"cancelled":0}
    body=body.replace('out=root/"spw"','out=root/"spc"')
    emit=r"""
    let source = [
        PathSegment::Move {to:[0.0,0.0]},
        PathSegment::Cubic {ctrl1:FROM,ctrl2:[30.0,20.0],to:[40.0,0.0]},
    ];
    let points = [PathPointRef {index:INDEX, point:PathPoint::Control1}];
    let edits = staged::translate_world_path_segment_edits(&source,&points,[2.,0.,0.,1.,-29.,-20.],WORLD).unwrap();
    assert_eq!(edits,[(
        INDEX, PathSegment::Cubic {ctrl1:TO,ctrl2:[30.0,20.0],to:[40.0,0.0]},
    )]);
    let digest=std::env::args().nth(1).unwrap().parse::<u64>().unwrap();
    let patch=DslValue::object([("id".into(),"curve".to_value()),("segmentEdits".into(),canvas_segment_edits(&edits))]);
    println!("{}",canvas_frame(digest,vec![],vec![patch],vec![]));
"""
    for symbol,value in (("FROM",receipt["from"]),("WORLD",receipt["world"]),("TO",receipt["to"])):
        emit=emit.replace(symbol,json.dumps([float(number) for number in value]))
    emit=emit.replace("INDEX",str(receipt["target"]["index"]))
marker='fn main() {'
assert body.count(marker)==1
body=body.replace(marker,marker+emit)
body=body.replace('.replace("CASES","\\n".join(cases))','.replace("CASES","\\n".join(cases)).replace("ENCODER",frame_encoder)')
marker='subprocess.run([str(out/"w")],check=True)'
assert body.count(marker)==1
body=body.replace(marker,'print(checked_emission(subprocess.check_output([str(out/"w"),str(frame_digest)],text=True)))')

raw_file=root/"editor-pair-same-id-pixels-input-dec13.json"
assert sha256(raw_file.read_bytes()).hexdigest()=="25c5f74b00567adf93cfc53dde4f949814c2641662cb569f795e383cda4602ea"
raw=json.loads(raw_file.read_text())
layers=json.loads(raw["old"][0])
assert raw["old"][0]==raw["new"][0]
if cubic:
    layers.append(dict(id="curve",role="layer",groups=[],transform=[2,0,0,1,-29,-20],opacity=1,visible=True,
        fill={"kind":"solid","color":[1,0,0,1]},
        segments=[{"kind":"move","to":[0,0]},
                  {"kind":"cubic","ctrl1":receipt["from"],"ctrl2":[30,20],"to":[40,0]}]))
    from fractions import Fraction
    def projected_curve_y(x,control):
        low,high=Fraction(0),Fraction(1)
        for _ in range(32):
            t=(low+high)/2
            s=1-t
            projected_x=3+2*(3*s*s*t*control[0]+3*s*t*t*30+t*t*t*40)
            if projected_x<x: low=t
            else: high=t
        return 12+3*s*s*t*control[1]+3*s*t*t*20

    sample_x,sample_y=43,29
    for edge in (sample_x,sample_x+1):
        assert projected_curve_y(edge,receipt["from"])<sample_y-1
        assert projected_curve_y(edge,receipt["to"])>sample_y+1
    raw["pixel"]=[sample_x,sample_y]
    raw["commandReceiptSha256"]=sha256(receipt_bytes).hexdigest()
else:
    layers.append(dict(id="shape", role="layer",groups=[],transform=[1,0,0,1,0,0],opacity=1,visible=True,
        fill={"kind":"solid","color":[1,0,0,1]},
        segments=[{"kind":"move","to":[-20,-20]},{"kind":"line","to":[-6,-20]},{"kind":"line","to":[-6,-6]},
                  {"kind":"line","to":[-20,-6]},{"kind":"close"}]))
base=json.dumps(layers,ensure_ascii=False,separators=(",",":"))
digest=0xcbf29ce484222325
for byte in base.encode():
    digest=((digest^byte)*0x100000001b3)&0xffffffffffffffff
raw["old"][0]=raw["new"][0]=base

def checked_emission(output):
    frame=output.splitlines()[0]
    changed=json.loads(frame)
    if cubic:
        assert changed=={
            "kind":"canvas-frame-v1", "baseHash":f"{digest:016x}", "leading":[], "trailing":[],
            "patches":[{"id":"curve","segmentEdits":[
                {"index":receipt["target"]["index"],"segment":{"kind":"cubic","ctrl1":receipt["to"],"ctrl2":[30,20],"to":[40,0]}},
            ]}],
        },changed
    else:
        assert changed=={
            "kind":"canvas-frame-v1", "baseHash":f"{digest:016x}", "leading":[], "trailing":[],
            "patches":[{"id":"shape","segmentEdits":[
                {"index":1,"segment":{"kind":"line","to":[2,-20]}},
                {"index":2,"segment":{"kind":"line","to":[2,-6]}},
            ]}],
        },changed
    raw["sparseFrame"]=frame
    out=root/("editor-cubic-drag-frame-dec13.json" if cubic else "editor-sparse-native-frame-input-dec13.json")
    out.write_text(json.dumps(raw,ensure_ascii=False)+"\n")
    return json.dumps({"input":sha256(out.read_bytes()).hexdigest(),"frame":sha256(frame.encode()).hexdigest(),
                       "sparseBytes":len(frame.encode()),"base":changed["baseHash"],"assertions":output.splitlines()[1:]})

exec(compile(body,str(original),"exec"),{"__file__":str(original),"__name__":"__main__",
                                        "frame_encoder":encode,"frame_digest":digest,"checked_emission":checked_emission})
