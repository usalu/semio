"""🧮️ Independently checks Store replay source byte totals using SQLite."""
import json
from pathlib import Path
import sqlite3
import sys
import tomllib

log = Path(sys.argv[1])
fixture = json.loads(log.parents[1].joinpath("store-replay-boundary.json").read_text())
root = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine")
def features(path):
    return tomllib.loads(path.read_text())["features"]

feature, dependency = fixture["feature"], fixture["dependency"]
assert features(root / "📦️packages/🦀️rust/Cargo.toml")[feature] == [f"{dependency}/{feature}"]
assert features(root / "🔭️derived-replay/📦️packages/🦀️rust/Cargo.toml")[feature] == []
rows = [json.loads(line) for line in log.read_text().splitlines() if line.startswith('{"owner"')]
assert len(rows) == len(fixture["cases"])

with sqlite3.connect(":memory:") as db:
    db.execute("create table sources (path text primary key, bytes integer not null)")
    for case, result in zip(fixture["cases"], rows, strict=True):
        assert (case["owner"], case["feature"]) == (result["owner"], result["feature"])
        db.execute("delete from sources")
        db.executemany("insert into sources values (?, ?)", ((row["path"], Path(row["path"]).stat().st_size) for row in result["files"]))
        counted, size, census = db.execute(
            "select count(*), sum(bytes), sum(path like '%/replay-census.rs') from sources"
        ).fetchone()
        assert (counted, size, bool(census)) == (result["counts"]["files"], result["counts"]["bytes"], case["ownsCensus"])
        assert counted <= fixture["maxSourceFiles"] and size <= fixture["maxSourceBytes"]
        print(case["owner"], "with census" if case["feature"] else "ordinary", counted, size)
