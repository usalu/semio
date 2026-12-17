"""🧪 Compare the exact Editor point index with a fixture and the baseline lookup."""
from hashlib import sha256
import json
from pathlib import Path
import re
import subprocess
from zipfile import ZipFile

ticket = Path(__file__).parent.resolve()
generated = ticket / "🗑️generated"
source = generated / "draw-editor-point-selection-integrated-dec13.zip"
with ZipFile(source) as archive:
    member, = [name for name in archive.namelist() if "/✏️editor/" in name and name.endswith("/🖼️canvas/🦀️.rs")]
    canvas = archive.read(member).decode()
assert sha256(canvas.encode()).hexdigest() == "dd00df94aa484751234a148b9ce6afccd56d608a058ee5146f5be92bdfb83305"
root = Path(member.removeprefix("tree/").split("/✏️editor/")[0]) / "✏️editor"
points = (root / "🕹️interaction/🎯️points/🦀️.rs").read_text()
types = points[points.index("#[derive(Clone,Debug,PartialEq)]"):points.index("pub fn point_slots")]
parsing = points[points.index("pub fn point_name"):points.index("pub fn point_id")]
helper = (Path(member.removeprefix("tree/")).parent / "🎯️point-preview/🦀️.rs").read_bytes()
assert sha256(helper).hexdigest() == "fc7db6bf742a366f77a161dbea01208d6ad7e662cb841e8402718818b307d2a5"
helper = helper.decode()
indexer = helper[helper.index("type PointKeys"):helper.index("pub(super) fn index_moved_points")].replace("pub(super)", "")

fixture = json.loads((ticket/"editor-point-selection-dec13.json").read_text())
digest = fixture["geometry"]
ids = [value.format(geometry=digest, stale=fixture["staleGeometry"]) for value in fixture["selection"]]
expected = []
pattern = re.compile(r"(.+):([a-f0-9]{64}):(0|[1-9][0-9]*):(anchor|control1|control2)")
for layer in fixture["layerIds"]:
    for segment in range(fixture["segmentCount"]):
        for slot in fixture["slots"]:
            expected.append(any((match := pattern.fullmatch(raw)) is not None
                                and match.groups() == (layer, digest, str(segment), slot) for raw in ids))
assert sum(expected) == 3
out = generated / "epoint"
out.mkdir(exist_ok=True)
entry = out / "main.rs"
test_header = """
use std::collections::{BTreeMap, BTreeSet};
use std::hint::black_box;
use std::time::Instant;
#[derive(Clone,Copy,Debug,PartialEq)]
pub enum PathPoint { Anchor,Control1,Control2 }
const POINTS:[PathPoint;3]=[PathPoint::Anchor,PathPoint::Control1,PathPoint::Control2];
"""
test_code = """
fn flags(layers:&[&str], ids:&[String], geometry:&str, segments:usize, indexed:bool)->Vec<bool> {
    let index = indexed.then(||SelectedPoints::new(ids));
    let mut selected=Vec::new();
    for &layer in layers {
        if let Some(index)=&index {
            let slots=index.for_layer(layer);
            for segment in 0..segments {
                for point in POINTS {
                    selected.push(slots.is_some_and(|slots|slots.contains(&(geometry,segment,point as u8))));
                }
            }
        } else {
            let slots=ids.iter().filter_map(|id|parse_point_id(id)).filter(|r|r.layer_id==layer).collect::<Vec<_>>();
            for segment in 0..segments {
                for point in POINTS {
                    selected.push(slots.iter().any(|r|r.geometry==geometry && r.index==segment && r.point==point));
                }
            }
        }
    }
    selected
}

fn main() {
    let ids = IDS.iter().map(|value|value.to_string()).collect::<Vec<_>>();
    for indexed in [false,true] {
        assert_eq!(flags(LAYERS,&ids,GEOMETRY,SEGMENTS,indexed),EXPECTED);
    }
    let names = (0..LAYERS_SCALE).map(|id|format!("drawing:layer:{id}")).collect::<Vec<_>>();
    let layers = names.iter().map(String::as_str).collect::<Vec<_>>();
    let mut ids = Vec::new();
    for layer in &layers {
        for segment in 0..SEGMENTS_SCALE {
            let point = POINTS[segment%POINTS.len()];
            ids.push(format!("{layer}:{GEOMETRY}:{segment}:{}",point_name(point)));
        }
    }
    let baseline=flags(&layers,&ids,GEOMETRY,SEGMENTS_SCALE,false);
    assert_eq!(flags(&layers,&ids,GEOMETRY,SEGMENTS_SCALE,true),baseline);
    assert_eq!(baseline.iter().filter(|&&value|value).count(),ids.len());
    let mut timings = [u128::MAX; 2];
    for _ in 0..7 {
        for indexed in [false,true] {
            let start=Instant::now();
            let result=flags(black_box(&layers),black_box(&ids),GEOMETRY,SEGMENTS_SCALE,indexed);
            black_box(result);
            let mode=usize::from(indexed);
            timings[mode]=timings[mode].min(start.elapsed().as_micros());
        }
    }
    println!("layer_count={} slot_count={} selection_count={} baseline_us={} indexed_us={}",
      LAYERS_SCALE, baseline.len(), ids.len(), timings[0], timings[1]);
}
"""
params = (f"const IDS:&[&str]=&{json.dumps(ids)};\n"
          f"const LAYERS:&[&str]=&{json.dumps(fixture['layerIds'])};\n"
          f"const GEOMETRY:&str={json.dumps(digest)};\n"
          f"const SEGMENTS:usize={fixture['segmentCount']};\n"
          f"const EXPECTED:&[bool]=&{json.dumps(expected)};\n"
          f"const LAYERS_SCALE:usize={fixture['scale']['layerCount']};\n"
          f"const SEGMENTS_SCALE:usize={fixture['scale']['segmentCount']};\n")
entry.write_text(test_header + types + parsing + indexer + params + test_code)
binary = out / "w"
subprocess.run(["repo","tools","exec","--light","rustc","--","--edition=2024","-O",str(entry),"-o",str(binary)],check=True)
subprocess.run([str(binary)],check=True)
print("independent Python pattern witness:",sum(expected),"selected of",len(expected),"slots; parser SHA-256",sha256(parsing.encode()).hexdigest())
