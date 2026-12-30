from pathlib import Path
import csv, json, sqlite3, subprocess, tempfile

root = Path.cwd()
engine = root / "✏️s/🔌️plugins/🪺️nest/⚙️engine"
geometry = engine / "🔷️geometry"
fixture = geometry / "📐️shape/🏗️polygon/🧪️tests/🧫️fixtures/rings.csv"
with sqlite3.connect(":memory:") as db:
    db.execute("create table point (ring integer, idx integer, x real, y real)")
    with fixture.open() as f:
        db.executemany("insert into point values (?, ?, ?, ?)", [(int(r["ring"]), int(r["index"]), float(r["x"]), float(r["y"])) for r in csv.DictReader(f) if r["index"] != "-1"])
    boxes = db.execute("""
      with endpoints as (
        select *, lead(x) over w nx, lead(y) over w ny,
          first_value(x) over w fx, first_value(y) over w fy
        from point window w as (partition by ring order by idx)
      ), edges as (
        select *, row_number() over (order by ring, idx)-1 n,
          coalesce(nx,fx) tx, coalesce(ny,fy) ty from endpoints
      )
      select n / 8, count(*), min(min(x,tx)), min(min(y,ty)), max(max(x,tx)), max(max(y,ty))
      from edges group by n / 8 order by n / 8
    """).fetchall()
    assert boxes == [(0, 8, 0, -1, 20, 3), (1, 2, -4, -2, -2, -2)], boxes

path = lambda p: json.dumps(str(p.resolve()), ensure_ascii=False)
source = "extern crate self as semio_s_plugin_nest_foundation;\n" + f"#[path = {path(engine/'🏛️foundation/📐️trig/🦀️.rs')}] pub mod trig;\n" + f"#[path = {path(geometry/'🧩️problem/🦀️.rs')}] pub mod problem;\n" + f"#[path = {path(geometry/'📐️shape/🦀️.rs')}] pub mod shape;\n"
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="polygon-preparation-", dir=generated) as work:
    source_path = Path(work)/"check.rs"; binary = Path(work)/"check"
    source_path.write_text(source)
    subprocess.run(["rustup", "run", "stable", "rustc", "--edition=2021", "--test", "-Awarnings", str(source_path), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
print("SQLite independent edge hierarchy oracle passed")
