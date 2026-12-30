import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { BoxGeometry, EdgesGeometry } from "three";

const fixture = JSON.parse(readFileSync(resolve("✏️s/🔌️plugins/🔊️acoustic/🎛️apps/acoustic/scene.fixture.json"), "utf8"));
const owner = resolve("🌎️hub/🧩️compositions/🔊️acoustic/🧩️component/📏️room-bounds.rs");
const room = fixture.scene.room;
const fixtures = [[room.width, room.depth, room.height], [3.75, 2.25, 4.5]];
const generated = join(dirname(fileURLToPath(import.meta.url)), "🗑️generated");
const line = (values) => "[" + values.join(", ") + "]";
const real = (value) => Number.isInteger(value) ? value + ".0" : String(value);
const tests = fixtures.map((dimensions, index) => {
  const box = new BoxGeometry(...dimensions).translate(...dimensions.map((x) => x / 2));
  const outlines = new EdgesGeometry(box);
  const pts = Array.from(outlines.getAttribute("position").array, (x) => Math.round(x * 1e6));
  const edges = Array.from({length: pts.length / 6}, (_, i) =>
    line([line(pts.slice(i * 6, i * 6 + 3)), line(pts.slice(i * 6 + 3, i * 6 + 6))]));
  return `#[test]\nfn shared_box_${index}() { compare(${line(dimensions.map(real))}, ${line(edges)}); }\n`;
});
const head = `#[path = ${JSON.stringify(owner)}]\nmod geometry;

fn compare(dimensions: [f64; 3], expected: [[[i64; 3]; 2]; 12]) {
    let point_key = |point: [f64; 3]| point.map(|value| (value * 1e6).round() as i64);
    let mut actual = geometry::edge_boxes(dimensions).map(|(centre, scale)| {
        let axis = (0..3).max_by(|&a, &b| scale[a].total_cmp(&scale[b])).unwrap();
        let mut start = centre;
        let mut end = centre;
        start[axis] -= dimensions[axis] / 2.0;
        end[axis] += dimensions[axis] / 2.0;
        assert!(scale[axis] > dimensions[axis]);
        [point_key(start), point_key(end)]
    });
    let mut expected = expected;
    actual.iter_mut().for_each(|edge| edge.sort_unstable());
    expected.iter_mut().for_each(|edge| edge.sort_unstable());
    actual.sort_unstable();
    expected.sort_unstable();
    assert_eq!(actual, expected);
}
`;
mkdirSync(generated,{recursive:true});
writeFileSync(join(generated,"native-bounds.rs"),head+tests.join(""));
