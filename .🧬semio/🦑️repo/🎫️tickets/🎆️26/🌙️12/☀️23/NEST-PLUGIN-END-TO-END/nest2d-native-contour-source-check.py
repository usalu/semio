from pathlib import Path
import json, sqlite3, subprocess, tempfile

root = Path.cwd()
nest = root / "✏️s/🔌️plugins/🪺️nest"
engine = nest / "⚙️engine"
geometry = engine / "🔷️geometry"
subset = next((nest/"🗿️artifacts").glob("*2d/*standards/*1/*subsets/*any"))
conversion = (subset/"🧬️schema/💡️inferences/🔄️conversion/🦀️.rs").read_text()
fixture_path = subset/"🧬️schema/💡️inferences/🔄️conversion/🧪️tests/🧫️fixtures/native-contour.json"
fixture = json.loads(fixture_path.read_text())
with sqlite3.connect(":memory:") as db:
    db.execute("create table segment (seq integer, kind text, x real, y real)")
    for i, segment in enumerate(fixture["segments"]):
        kind, data = next(iter(segment.items()))
        db.execute("insert into segment values (?,?,?,?)", (i, kind, *data["to"]))
    assert db.execute("select kind from segment order by seq").fetchall() == [("Line",),("Arc",),("Cubic",),("Line",)]
    assert db.execute("select x,y from segment order by seq desc limit 1").fetchone() == tuple(fixture["start"])

def block(source, marker):
    start = source.index(marker); brace = source.index("{", start); depth, end = 1, brace + 1
    while depth:
        depth += (source[end] == "{") - (source[end] == "}"); end += 1
    return source[start:end]

def point(value): return "["+",".join(str(float(n)) for n in value)+"]"
segments=[]
for segment in fixture["segments"]:
    kind, data = next(iter(segment.items()))
    if kind == "Line": segments.append("Nest2dSegment::Line(Line{to:"+point(data["to"])+"})")
    elif kind == "Arc": segments.append("Nest2dSegment::Arc(Arc{to:"+point(data["to"])+",bulge:"+str(float(data["bulge"]))+"})")
    else: segments.append("Nest2dSegment::Cubic(Cubic{to:"+point(data["to"])+",control1:"+point(data["control1"])+",control2:"+point(data["control2"])+"})")
path = lambda p: json.dumps(str(p.resolve()), ensure_ascii=False)
source = r"""
extern crate self as semio_s_plugin_nest_foundation;
extern crate self as semio_s_plugin_nest_engine;
#[path = TRIG] pub mod trig;
#[path = PROBLEM] pub mod problem;
#[path = SHAPE] pub mod shape;
pub mod planar { pub use crate::shape; pub use crate::problem::{Contour,Edge}; }
use planar::{Contour,Edge};
use shape::ContourSource;
use std::cell::Cell;
#[derive(Clone,Copy,Debug)] struct Line { to:[f64;2] }
#[derive(Clone,Copy,Debug)] struct Arc { to:[f64;2], bulge:f64 }
#[derive(Clone,Copy,Debug)] struct Cubic { to:[f64;2], control1:[f64;2], control2:[f64;2] }
#[derive(Clone,Copy,Debug)] enum Nest2dSegment { Line(Line),Arc(Arc),Cubic(Cubic) }
#[derive(Clone,Debug)] struct Nest2dContour { start:[f64;2], segments:Vec<Nest2dSegment> }
ENGINE_EDGE
#[derive(Clone,Copy)] SOURCE_STRUCT
SOURCE_IMPL
SOURCE_TRAIT
ENGINE_CONTOUR
struct Counted<'a> { source:DocumentContourSource<'a>, calls:&'a Cell<usize> }
impl ContourSource for Counted<'_> { fn start(&self)->[f64;2]{self.source.start()} fn edge(&self,i:usize)->Option<Edge>{self.calls.set(self.calls.get()+1);self.source.edge(i)} }
fn run<S:ContourSource>(source:S, checked:bool, budget:usize)->Option<(Vec<[f64;2]>,bool)>{ let mut c=if checked{shape::FlattenCursor::checked(source,0.1)}else{shape::FlattenCursor::display(source,0.5)};while c.advance(budget)==shape::FlattenStatus::Pending{} c.finish() }
fn main(){
 let native=Nest2dContour{start:START,segments:vec![SEGMENTS]};let engine=engine_contour(&native);let adapter=DocumentContourSource::new(&native);
 assert_eq!(adapter.start(),native.start);for (i,edge) in engine.edges.iter().enumerate(){assert_eq!(adapter.edge(i),Some(*edge));}assert_eq!(adapter.edge(engine.edges.len()),None);
 let expected=shape::flatten(&engine,0.5);assert_eq!(shape::flatten(adapter,0.5),expected);
 for budget in [1,2,7] {assert_eq!(run(DocumentContourSource::new(&native),false,budget),Some(expected.clone()));assert_eq!(run(DocumentContourSource::new(&native),true,budget),run(&engine,true,budget));}
 let reads=Cell::new(0);let mut c=shape::FlattenCursor::display(Counted{source:adapter,calls:&reads},0.5);assert_eq!(reads.get(),0);c.advance(0);assert_eq!(reads.get(),0);c.advance(1);assert_eq!(reads.get(),1);drop(c);assert_eq!(reads.get(),1);
 let mut open=native.clone();open.segments.pop();assert_eq!(shape::flatten(DocumentContourSource::new(&open),0.5),shape::flatten(&engine_contour(&open),0.5));
 let huge=Nest2dContour{start:[0.,0.],segments:vec![Nest2dSegment::Arc(Arc{to:[200000000.,0.],bulge:1.})]};assert!(run(DocumentContourSource::new(&huge),true,1).is_none());
 println!("Actual borrowed adapter matches native segment map, batch, stepped, refusal and abandonment");
}
"""
source=source.replace("TRIG",path(engine/"🏛️foundation/📐️trig/🦀️.rs")).replace("PROBLEM",path(geometry/"🧩️problem/🦀️.rs")).replace("SHAPE",path(geometry/"📐️shape/🦀️.rs"))
source=source.replace("ENGINE_EDGE",block(conversion,"fn engine_edge("))
source=source.replace("SOURCE_STRUCT",block(conversion,"pub struct DocumentContourSource"))
source=source.replace("SOURCE_IMPL",block(conversion,"impl<'a> DocumentContourSource"))
source=source.replace("SOURCE_TRAIT",block(conversion,"impl semio_s_plugin_nest_engine::planar::shape::ContourSource"))
source=source.replace("ENGINE_CONTOUR",block(conversion,"pub fn engine_contour("))
source=source.replace("START",point(fixture["start"])).replace("SEGMENTS",",".join(segments))
generated=Path(__file__).parent/"🗑️generated";generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="native-contour-",dir=generated) as work:
    file=Path(work)/"check.rs";binary=Path(work)/"check";file.write_text(source)
    subprocess.run(["rustup","run","stable","rustc","--edition=2021","-Awarnings",str(file),"-o",str(binary)],check=True)
    subprocess.run([str(binary)],check=True)
print("SQLite independently verified authored segment order and explicit endpoint")
