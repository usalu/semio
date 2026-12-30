from pathlib import Path
import json
import os
import sqlite3
import subprocess
import tempfile

ticket = Path(__file__).parent
root = next(Path("✏️s").glob("**/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any"))
vectors = root / "🧪️tests/🧫️fixtures/🧬️mutations/🚧️change-obstacle"
schema = root / "🧬️schema"
diff = (schema / "🔺️diff/🦀️.rs").read_text()
snapshot = (schema / "📸️snapshot/🦀️.rs").read_text()

def block(text, start):
    first = text.index(start)
    return text[first:text.index("\n}", first) + 2]

def row(value):
    numbers = ", ".join(f"{key}: {value[key]:.17e}" for key in ("x", "y", "z", "width", "depth", "height"))
    return f'Obstacle {{ id: "{value["id"]}".into(), {numbers} }}'

rust = '''
#[derive(Clone, Debug, PartialEq)]
pub struct Obstacle { id: String, x: f64, y: f64, z: f64, width: f64, depth: f64, height: f64 }
fn positive(values: &[f64]) -> bool { values.iter().all(|value| value.is_finite() && *value > 0.0) }
mod protocol {
    #[derive(Debug)]
    pub struct MutationApplyError;
    impl MutationApplyError { pub fn new(_: &str, _: &str) -> Self { Self } }
}
pub struct Nest3dObstaclePatch { id: String, before: Option<String>, replacement: Option<Obstacle> }
'''
rust += block(snapshot, "impl Obstacle {") + "\n"
rust += block(diff, "impl Nest3dObstaclePatch {") + "\nfn main() {\n"
for vector in sorted(vectors.iterdir()):
    read = lambda field: json.loads((vector / field / "🔣️.json").read_bytes())
    original = read("📸️snapshot/⬅️before")["containers"][0]["obstacles"]
    expected = read("📸️snapshot/➡️after")["containers"][0]["obstacles"]
    event = read("🦠️mutation")
    before = f'Some("{event["before"]}".into())' if "before" in event else "None"
    replacement = f'Some({row(event["replacement"])})' if "replacement" in event else "None"
    rust += f'''
    let original: Vec<Obstacle> = vec![{", ".join(map(row, original))}];
    let expected: Vec<Obstacle> = vec![{", ".join(map(row, expected))}];
    let change = Nest3dObstaclePatch {{ id: "{event["obstacleId"]}".into(), before: {before}, replacement: {replacement} }};
    let inverse = change.inverse(&original);
    let mut actual = original.clone();
    change.apply(&mut actual).unwrap();
    assert_eq!(actual, expected);
    inverse.apply(&mut actual).unwrap();
    assert_eq!(actual, original);
'''
    with sqlite3.connect(":memory:") as db:
        fields = ("id", "x", "y", "z", "width", "depth", "height")
        db.execute("create table rows (ordinal integer, id text primary key, x real, y real, z real, width real, depth real, height real)")
        db.executemany("insert into rows values (?,?,?,?,?,?,?,?)", ((index, *(value[k] for k in fields)) for index, value in enumerate(original)))
        identity = event["obstacleId"]
        if "replacement" not in event:
            db.execute("delete from rows where id = ?", (identity,))
        elif "expected" in event:
            db.execute("update rows set x = ?, y = ?, z = ?, width = ?, depth = ?, height = ? where id = ?", (*[event["replacement"][k] for k in fields[1:]], identity))
        else:
            index = db.execute("select ordinal from rows where id = ?", (event.get("before"),)).fetchone()
            insert_at = index[0] if index else len(original)
            db.execute("update rows set ordinal = ordinal + 1 where ordinal >= ?", (insert_at,))
            db.execute("insert into rows values (?,?,?,?,?,?,?,?)", (insert_at, *(event["replacement"][k] for k in fields)))
        result = db.execute("select id, x, y, z, width, depth, height from rows order by ordinal").fetchall()
        assert result == [tuple(value[key] for key in fields) for value in expected]

rust += '''
    let malformed = Obstacle { id: "invalid".into(), x: 0.0, y: 0.0, z: 0.0, width: 0.0, depth: 1.0, height: 1.0 };
    let patch = Nest3dObstaclePatch { id: malformed.id.clone(), before: None, replacement: Some(malformed) };
    assert!(patch.apply(&mut Vec::new()).is_err());
}
'''
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="obstacle-", dir=generated) as scratch:
    source = Path(scratch) / "check.rs"
    binary = Path(scratch) / ("check.exe" if os.name == "nt" else "check")
    source.write_text(rust)
    subprocess.run(["rustup", "run", "stable", "rustc", "--edition=2024", str(source), "-o", str(binary)], check=True)
    subprocess.run([str(binary.resolve())], check=True)

print("Production sparse obstacle apply and inverse agree with the edit, add-before, and delete fixtures and the independent SQLite oracle.")
