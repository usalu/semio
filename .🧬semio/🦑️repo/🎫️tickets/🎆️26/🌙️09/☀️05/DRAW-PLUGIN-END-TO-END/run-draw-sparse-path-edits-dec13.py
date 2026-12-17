"""🧪 Run sparse node movement against real Draw geometry and independent fixture values."""
from copy import deepcopy
from fractions import Fraction
from hashlib import sha256
import json
from pathlib import Path
import subprocess
from zipfile import ZipFile

ticket=Path(__file__).parent.resolve()
root=ticket/"🗑️generated"
source=root/"draw-sparse-path-edits-dec13.zip"
with ZipFile(source) as archive:
    member,=(name for name in archive.namelist() if name.startswith("tree/"))
    body=archive.read(member).decode()
assert sha256(body.encode()).hexdigest()=="37ba13e791e3228bdb130ba013581aec3cdaa850fc796f7134e8cc29b0d248ef"
geometry=body[body.index("fn path_point_masks("):]
assert geometry.rstrip().endswith("}).collect()\n}")
fixture=json.loads((ticket/"draw-sparse-path-edits-dec13.json").read_text())
path=fixture["path"]
a,b,c,d,_,_=map(Fraction,fixture["matrix"])
x,y=map(Fraction,fixture["worldDelta"])
local=((d*x-c*y)/(a*d-b*c), (a*y-b*x)/(a*d-b*c))

def oracle(points):
    affected=set()
    for target in points:
        index=target["index"]
        point=target["point"]
        segment=path[index]
        if point=="Anchor":
            affected.add((index,"to"))
            if segment["kind"]=="quad": affected.add((index,"ctrl"))
            if segment["kind"]=="cubic": affected.add((index,"ctrl2"))
            if index+1<len(path):
                for key in ("ctrl1","ctrl"):
                    if key in path[index+1]:
                        affected.add((index+1,key))
        else:
            affected.add((index,"ctrl" if "ctrl" in segment else {"Control1":"ctrl1","Control2":"ctrl2"}[point]))
    shifted=deepcopy(path)
    for index,key in affected:
        shifted[index][key]=[float(Fraction(value)+delta) for value,delta in zip(path[index][key], local)]
    return [{"index":index,"segment":shifted[index]} for index in sorted({i for i,_ in affected})]

def array(values):
    return "["+", ".join(str(float(value)) for value in values)+"]"

def segment(row):
    fields=[]
    for name,value in row.items():
        if name=="kind":
            continue
        if name=="largeArc":
            name="large_arc"
        item=array(value) if isinstance(value,list) else json.dumps(value) if isinstance(value,bool) else str(float(value))
        fields.append(f"{name}: {item}")
    return "PathSegment::"+row["kind"].title() + (" { "+", ".join(fields)+" }" if fields else "")

cases=[]
for row in fixture["cases"]:
    expect=row.get("edits")
    if expect is not None:
        assert expect==oracle(row["points"]), row["name"]
        result="Ok(vec!["+", ".join(f"({item['index']},{segment(item['segment'])})" for item in expect)+"])"
    else:
        result=f"Err({json.dumps(row['error'])})"
    points="["+", ".join(f"PathPointRef {{ index: {point['index']}, point: PathPoint::{point['point']} }}" for point in row["points"])+"]"
    cases.append(f'    assert_case({json.dumps(row["name"])}, &path, &{points}, matrix, delta, {result});')
harness="""
use semio_s_artifact_draw_drawing_geometry::{editing::{PathPoint, PathPointRef, translate_world_path_points as baseline}, inverse};
use semio_s_artifact_draw_drawing_model::PathSegment;
use std::hint::black_box;
use std::time::Instant;

mod staged {
    use super::{PathPoint, PathPointRef, PathSegment};
    GEOMETRY
}

fn assert_case(name: &str, path: &[PathSegment], points: &[PathPointRef], matrix: [f64;6], delta: [f64;2],
              expected: Result<Vec<(usize,PathSegment)>, &'static str>) {
    let edits = staged::translate_world_path_segment_edits(path, points, matrix, delta);
    assert_eq!(&edits, &expected, "{name}");
    let assembled=edits.map(|edits| {
        let mut result=path.to_vec();
        for (index,segment) in edits { result[index]=segment; }
        result
    });
    let prior=baseline(path,points,matrix,delta);
    assert_eq!(assembled, prior, "{name}");
    assert_eq!(staged::translate_world_path_points(path,points,matrix,delta),prior,"full {name}");
}

fn main() {
    let path=vec![PATH];
    let matrix=MATRIX;
    let delta=DELTA;
    CASES
    let points=[PathPointRef{index:0,point:PathPoint::Anchor}];
    assert_case("missing contour", &path[1..], &points, matrix, delta, Err("A contour must start with a move"));
    let malformed = [PathSegment::Line{to:[0.0,0.0]},PathSegment::Move{to:[f64::INFINITY,0.0]}];
    assert_case("invalid geometry takes precedence", &malformed, &points, matrix, delta, Err("Invalid path geometry"));
    assert_case("singular", &path, &points, [0.0;6], delta, Err("Cannot move points through a singular transform"));
    assert_case("non-finite origin", &path, &points, [2.0,0.0,1.0,3.0,f64::NAN,0.0], delta, Err("Cannot move points by a nonfinite displacement"));
    assert_case("non-finite world displacement", &path, &points, matrix, [f64::INFINITY,0.0], Err("Cannot move points by a nonfinite displacement"));

    let mut long=vec![PathSegment::Move{to:[0.0,0.0]}];
    long.extend((1..32768).map(|i| PathSegment::Line{to:[i as f64,1.0]}));
    let points=[PathPointRef {index:16000, point:PathPoint::Anchor}];
    let mut best=[u128::MAX;2];
    for _ in 0..15 {
        let t=Instant::now();
        black_box(baseline(black_box(&long),&points,matrix,delta).unwrap());
        best[0]=best[0].min(t.elapsed().as_micros());
        let t=Instant::now();
        let edits=staged::translate_world_path_segment_edits(black_box(&long),&points,matrix,delta).unwrap();
        assert_eq!(edits.len(),1);
        black_box(edits);
        best[1]=best[1].min(t.elapsed().as_micros());
    }
    println!("13 parity cases; {} segments, one edit, complete_us={}, sparse_us={}",long.len(),best[0],best[1]);
}
""".replace("GEOMETRY",geometry).replace("PATH",", ".join(map(segment,path))).replace("MATRIX",array(fixture["matrix"])).replace("DELTA",array(fixture["worldDelta"])).replace("CASES","\n".join(cases))
out=root/"spg"
out.mkdir(exist_ok=True)
entry=out/"w.rs"
entry.write_text(harness)
response=root/"pc/semio_s_artifact_draw_drawing_scene_mounted.rsp"
args=["--edition=2024","-A","warnings","-O","-C","debuginfo=0","-C","strip=debuginfo",str(entry),"-o",str(out/"w")]
prefixes=("semio_s_artifact_draw_drawing_geometry=","semio_s_artifact_draw_drawing_model=")
tokens=response.read_text().splitlines()
for flag,value in zip(tokens,tokens[1:]):
    if flag=="-L" or flag=="--extern" and value.startswith(prefixes):
        args.extend((flag,value))
response=out/"w.rsp"
response.write_text("\n".join(args))
subprocess.run(["repo","tools","exec","--light","rustc","--","@"+str(response)],check=True)
subprocess.run([str(out/"w")],check=True)
