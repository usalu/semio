"""🧪 Compile both exact Sheet artwork composers and compare their record sequence with SQLite."""
from pathlib import Path
import hashlib
import json
import os
import sqlite3
import subprocess
import tempfile

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
fragment = json.loads((ticket / "bim-sheet-artwork-layer-0747.json").read_text(encoding="utf-8"))
by_sheet = fragment[0]
by_vector = fragment[2]
fixture_path = generated / "sheet-objects" / by_vector["after"]
assert hashlib.sha256(fixture_path.read_bytes()).hexdigest() == by_vector["after"]
vector = json.loads(fixture_path.read_text(encoding="utf-8"))
artwork = [
    dict(id="paper"),
    dict(id="underlay", text='Native artwork, "raster"'),
    dict(id="vp-ground:wall"),
    dict(id="ink:caption"),
]

def json_text(x):
    return json.dumps(x, separators=(",", ":"), ensure_ascii=False)

def rust_string(x):
    return 'r####"' + x + '"####'

rust_setup = '''
#[derive(Clone)]
struct DslValue(String);
struct PaperRect;
struct Placed { viewport: String, window: PaperRect }
struct SheetLayout { viewports: Vec<Placed> }
const ACCENT: () = ();
fn outline(id: &str, _: &PaperRect, _: (), _: f64) -> DslValue {
    DslValue(format!(r#"{{"id":"{id}"}}"#))
}
fn meta_record(utility: &str) -> DslValue {
    DslValue(format!(r#"{{"id":"meta:utility","utility":"{utility}"}}"#))
}
mod semio_framework_pack_json {
    pub fn to_json_string(record: &super::DslValue) -> String { record.0.clone() }
}
pub struct StaticArtwork(std::sync::Arc<str>);
'''
fn_calls = []
expected = []
database = sqlite3.connect(":memory:")
for frame in vector["frames"]:
    overlay = [dict(id=mark, text=mark) for mark in frame["overlay"]]
    selected = ", ".join(rust_string(key) + ".to_owned()" for key in frame["selection"])
    overlays = ", ".join("DslValue(" + rust_string(json_text(mark)) + ".into())" for mark in overlay)
    utility = rust_string(frame["utility"])
    fn_calls.append(f'println!("{{}}", compose_artwork(&artwork, Some(&layout), &[{selected}], {utility}, &[{overlays}]));')
    query = """
    SELECT value FROM (
      SELECT 0 layer, 0 seq, json_object('id', 'meta:utility', 'utility', ?) value
      UNION ALL SELECT 1, key, value FROM json_each(?)
      UNION ALL SELECT 2, key, json_object('id', 'selected:' || value) FROM json_each(?)
      UNION ALL SELECT 3, key, value FROM json_each(?)
    ) ORDER BY layer, seq
    """
    args = (frame["utility"], json_text(artwork), json_text(frame["selection"]), json_text(overlay))
    expected.append([json.loads(item) for (item,) in database.execute(query, args)])
assert all([mark["id"] for mark in frame[:2]] == vector["prefix"] for frame in expected)
assert expected[0] == expected[-1]
assert expected[1][1:5] == expected[2][1:5] == artwork
main = '''
fn main() {
    let layout = SheetLayout { viewports: ["vp-ground", "vp-first"].into_iter()
        .map(|viewport| Placed { viewport: viewport.into(), window: PaperRect }).collect() };
    let artwork = StaticArtwork(std::sync::Arc::from(ARTWORK));
    CALLS
}
'''.replace("ARTWORK", rust_string(json_text(artwork)[1:-1])).replace("CALLS", "\n".join(fn_calls))
preview_parent = generated / "sheet-objects" / by_sheet["after"]
assert hashlib.sha256(preview_parent.read_bytes()).hexdigest() == by_sheet["after"]
for source_path in (Path(by_sheet["path"]), preview_parent):
    source = source_path.read_text(encoding="utf-8")
    selector = source[source.index("fn selected_records"):source.index("//#endregion 🔖️Records")]
    composer_start = source.index("pub fn compose_artwork")
    composer_end = source.index("\n}\n", composer_start) + 2
    with tempfile.TemporaryDirectory(dir=generated, prefix="sheet-artwork-") as directory:
        directory = Path(directory)
        rust = directory / "check.rs"
        binary = directory / ("check.exe" if os.name == "nt" else "check")
        rust.write_text(rust_setup + selector + source[composer_start:composer_end] + main, encoding="utf-8")
        subprocess.run(["rustc", "--edition=2024", "-Awarnings", str(rust), "-o", str(binary)], check=True, timeout=20)
        result = subprocess.run([str(binary)], check=True, timeout=5, capture_output=True, encoding="utf-8")
        assert [json.loads(line) for line in result.stdout.splitlines()] == expected
print("Four Sheet frames per source match SQLite ordering and escaped text on both live and release composers.")
