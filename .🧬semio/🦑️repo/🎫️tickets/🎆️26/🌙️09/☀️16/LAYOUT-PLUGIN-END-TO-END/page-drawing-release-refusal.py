"""🧪 Exercise the actual release projection branch with a controllable cancellation owner."""
import json
from pathlib import Path
import sqlite3

ticket = Path(__file__).resolve().parent
root = ticket.parents[6]
source = root / "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️retained-command-factories/🖼️page-drawing/🦀️.rs"
text = source.read_text()
start = text.index("match project(sample, [value.world_x, value.world_y])")
opening = text.index("{", start)
depth = 1
end = opening + 1
while depth:
    depth += (text[end] == "{") - (text[end] == "}")
    end += 1
branch = text[start:end]
rows = json.loads((ticket / "page-drawing-release-refusal.json").read_text())
database = sqlite3.connect(":memory:")
for row in rows:
    expected = database.execute("select case when ? = 'valid' then 'release' when ? = 'busy' then 'yield' else 'refusal' end, case when ? = 'invalid' and ? = 'ready' then 1 else 0 end", (row["projection"], row["owner"], row["projection"], row["owner"])).fetchone()
    assert expected == (row["result"], row["cancellations"])
tests = "\n".join(f'assert_eq!(run({str(r["projection"] == "valid").lower()}, {str(r["owner"] == "ready").lower()}), ("{r["result"]}", {r["cancellations"]}));' for r in rows)
program = '''use std::cell::Cell;
struct Value { world_x: Option<f64>, world_y: Option<f64> }
fn invalid_page(_: &str) -> &'static str { "owner" }
fn cancel_page_drawing_gesture(_: &(), context: &Cell<i32>) -> Result<bool, &'static str> { if context.get() < 0 { return Ok(false) } context.set(context.get()+1); Ok(true) }
fn check(valid: bool, context: &Cell<i32>) -> Result<Option<Option<[f64;2]>>, &'static str> {
 let shape = Some(()); let sample = [0.0;4]; let value = Value { world_x:None, world_y:None };
 let project = |_, _| if valid { Ok([1.0,2.0]) } else { Err("projection") };
 let world = BRANCH; Ok(Some(world))
}
fn run(valid: bool, ready: bool) -> (&'static str, i32) {
 let context = Cell::new(if ready {0} else {-1});
 let result = check(valid, &context);
 (match result { Ok(Some(Some(_))) => "release", Ok(None) => "yield", Err(_) => "refusal", _ => "unexpected" }, context.get().max(0))
}
fn main() { TESTS println!("release projection: three actual-branch cases passed"); }
'''.replace("BRANCH", branch).replace("TESTS", tests)
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
(generated / "page-drawing-release-refusal.rs").write_text(program)
print("SQLite oracle passed; emitted actual production branch")
