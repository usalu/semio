from pathlib import Path
import json
import re
import sqlite3
import subprocess
import tempfile

plugin = Path("✏️s/🔌️plugins/🪺️nest")
spatial = plugin / "🗿️artifacts/🧊️3d"
fixture = json.loads((plugin / "🧪️tests/🧫️fixtures/spatial-preview-borrow.json").read_text())
editor = next(spatial.rglob("🪛️artifact-editor/🦀️.rs")).read_text()
paint = next(spatial.rglob("🖼️scene/🎨️paint/🦀️.rs")).read_text()
view = next(spatial.rglob("🪺️nest/👁️view/🦀️.rs")).read_text()
header = re.search(r"pub struct Marks.*\{", paint)[0]
fields = re.findall(r"^    pub (?:preview|preview_order|has_preview): .*,", paint, re.M)
source = re.search(r"fn displayed_rows<'a>\(.*?\n\}", paint, re.S)[0]
projection = re.search(r"    pub fn displayed_rows\(&self\).*?    pub fn placement_preview\(&self\).*?\n    \}", view, re.S)[0]
assignments = [line.strip() for line in editor.splitlines() if re.search(r"marks\.preview(?:_order)?(?: =|\.)", line)]
assert len(assignments) == 2, assignments

driver = '''
type Placement3d = u32;
type PlacementKey = u32;
struct Nest3dSnapshot { placements: Vec<Placement3d> }
struct Run { phase: String, live: Vec<Placement3d>, best: Vec<Placement3d>, sequence: Vec<PlacementKey> }
impl Run { PROJECTION }
#[derive(Default)]
HEADER
FIELDS
}
SOURCE

fn rows(input: &str) -> Vec<u32> {
    input.split(',').filter(|value| !value.is_empty()).map(|value| value.parse().unwrap()).collect()
}

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let document = Nest3dSnapshot { placements: rows(&args[1]) };
    let run = Run { phase: args[0].clone(), live: rows(&args[2]), best: rows(&args[3]), sequence: rows(&args[4]) };
    let mut marks = Marks::default();
    if let Some(placements) = run.placement_preview() {
        PREVIEW
        marks.has_preview = true;
        if run.live.is_empty() || run.live == run.best { ORDER }
    }
    let displayed = displayed_rows(&document, &marks);
    let source = if marks.has_preview { &run.live } else { &document.placements };
    assert!(std::ptr::eq(displayed.as_ptr(), source.as_ptr()), "preview owns a duplicate");
    if !marks.preview_order.is_empty() {
        assert!(std::ptr::eq(marks.preview_order.as_ptr(), run.sequence.as_ptr()), "order owns a duplicate");
    }
    println!("{:?}\\n{:?}\\n{}", displayed, marks.preview_order, marks.has_preview);
}
'''.replace("HEADER", header).replace("FIELDS", "\n".join(fields)).replace("SOURCE", source).replace("PROJECTION", projection).replace("PREVIEW", assignments[0]).replace("ORDER", assignments[1])

generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as scratch, sqlite3.connect(":memory:") as oracle:
    source = Path(scratch) / "preview.rs"
    binary = Path(scratch) / "preview"
    source.write_text(driver)
    subprocess.run(["rustup", "run", "stable", "rustc", "--edition", "2021", str(source), "-o", str(binary)], check=True)
    for row in fixture:
        phase = row["phase"]
        rows = [row[name] for name in ("committed", "live", "best", "sequence")]
        shown, order, preview = oracle.execute("""
            with input(phase, committed, live, best, sequence) as (values (?, ?, ?, ?, ?)),
            frame as (select *, phase != 'preparing' or json_array_length(live) > 0 or json_array_length(best) > 0 as ready from input)
            select case when ready then live else committed end,
                   case when ready and (json_array_length(live) = 0 or live = best) then sequence else '[]' end,
                   ready from frame
        """, [phase, *map(json.dumps, rows)]).fetchone()
        args = [phase, *(",".join(map(str, values)) for values in rows)]
        actual = [json.loads(value) for value in subprocess.check_output([str(binary), *args], text=True).splitlines()]
        assert actual == [json.loads(shown), json.loads(order), bool(preview)] == [row["shown"], row["order"], row["preview"]]
print("Spatial live preview and playback borrow their rows across five SQLite-verified rendering cases")
