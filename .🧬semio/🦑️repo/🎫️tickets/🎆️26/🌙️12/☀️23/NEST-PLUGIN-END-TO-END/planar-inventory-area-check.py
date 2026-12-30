from pathlib import Path
import json
import math
import re
import sqlite3
import subprocess
import tempfile

root = Path("✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d")
fixture = next(root.rglob("planar-inventory-area.json"))
parts = next(root.rglob("🧩️parts/🦀️.rs")).read_text()
expressions = re.search(r"let outline = (.*);\n\s*let holes: f64 = (.*);", parts).groups()
assert "ring(" not in "".join(expressions), "Area on live inventory redraws still allocates display rings"
validation = next(root.rglob("🧾️validation/🦀️.rs")).read_text()
area = re.search(r"pub fn contour_area\(.*?\n\}", validation, re.S)[0]


def point(value):
    return "[" + ", ".join(str(float(axis)) for axis in value) + "]"


def contour(value):
    segments = []
    for edge in value["segments"]:
        (kind, fields), = edge.items()
        entries = [f"to: {point(fields['to'])}"]
        if kind == "Arc":
            entries.append(f"bulge: {float(fields['bulge'])}")
        if kind == "Cubic":
            entries.extend(f"{name}: {point(fields[name])}" for name in ("control1", "control2"))
        segments.append(f"Nest2dSegment::{kind}({kind} {{ {', '.join(entries)} }})")
    return f"Nest2dContour {{ start: {point(value['start'])}, segments: vec![{', '.join(segments)}] }}"


def sampled_points(ring):
    initial = start = ring["start"]
    yield start
    for edge in ring["segments"]:
        (kind, fields), = edge.items()
        end = fields["to"]
        if kind == "Line":
            yield end
        elif kind == "Cubic":
            points = (start, fields["control1"], fields["control2"], end)
            for step in range(1, 2001):
                t = step / 2000
                weights = ((1 - t)**3, 3 * t * (1 - t)**2, 3 * t**2 * (1 - t), t**3)
                yield tuple(sum(value * weight for value, weight in zip(axis, weights)) for axis in zip(*points))
        else:
            assert abs(fields["bulge"]) == 1
            center = tuple((a + b) / 2 for a, b in zip(start, end))
            u, v = (a - b for a, b in zip(start, center))
            for step in range(1, 2001):
                angle = fields["bulge"] * math.pi * step / 2000
                c, s = math.cos(angle), math.sin(angle)
                yield (center[0] + u * c - v * s, center[1] + u * s + v * c)
        start = end
    yield initial


cases = json.loads(fixture.read_text())
rows = [
    f"Part {{ outline: {contour(row['outline'])}, holes: vec![{', '.join(map(contour, row['holes']))}] }}"
    for row in cases
]
driver = '''
type Nest2dPoint = [f64; 2];
struct Line { to: Nest2dPoint }
struct Arc { to: Nest2dPoint, bulge: f64 }
struct Cubic { to: Nest2dPoint, control1: Nest2dPoint, control2: Nest2dPoint }
enum Nest2dSegment { Line(Line), Arc(Arc), Cubic(Cubic) }
impl Nest2dSegment {
    fn to(&self) -> Nest2dPoint {
        match self { Self::Line(edge) => edge.to, Self::Arc(edge) => edge.to, Self::Cubic(edge) => edge.to }
    }
}
pub struct Nest2dContour { start: Nest2dPoint, segments: Vec<Nest2dSegment> }
struct Part { outline: Nest2dContour, holes: Vec<Nest2dContour> }
AREA
fn main() {
    for part in [ROWS] {
        let outline = OUTLINE;
        let holes: f64 = HOLES;
        println!("{:.0}", outline - holes);
    }
}
'''.replace("AREA", area).replace("ROWS", ", ".join(rows)).replace("OUTLINE", expressions[0]).replace("HOLES", expressions[1])

generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as scratch, sqlite3.connect(":memory:") as oracle:
    source = Path(scratch) / "area.rs"
    binary = Path(scratch) / "area"
    source.write_text(driver)
    subprocess.run(["rustup", "run", "stable", "rustc", "--edition", "2021", str(source), "-o", str(binary)], check=True)
    actual = [int(value) for value in subprocess.check_output([str(binary)], text=True).splitlines()]
    oracle.execute("create table points (x real, y real)")

    def area_of(ring):
        oracle.execute("delete from points")
        oracle.executemany("insert into points values (?, ?)", sampled_points(ring))
        return oracle.execute("select abs(sum(a.x * b.y - a.y * b.x)) / 2 from points a join points b on b.rowid = a.rowid + 1").fetchone()[0]

    independent = [round(area_of(row["outline"]) - sum(map(area_of, row["holes"]))) for row in cases]
    assert actual == independent == [row["area"] for row in cases], (actual, independent)
print("Live planar inventory agrees with SQLite sampled areas for polygons, circular arcs, cubics and holes")
