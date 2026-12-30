"""📋️ Checks Shooting source-order vectors with an independent SQLite ordering model."""
from pathlib import Path
import json
import sqlite3

ROOT = next(parent for parent in Path(__file__).resolve().parents if (parent / "✏️s").is_dir())
ARTIFACT = ROOT / "✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting"
FIXTURE = next(ARTIFACT.glob("🏅️standards/*/🪆️subsets/✳️any/✏️editor/🎮️commands/📷️shot/🧪️tests/🧫️fixtures/source-edits.json"))

with sqlite3.connect(":memory:") as model:
    model.execute("CREATE TABLE source (asset TEXT UNIQUE, position INTEGER NOT NULL, attributes TEXT NOT NULL)")
    ordered = 0
    for step in json.loads(FIXTURE.read_bytes()):
        if not step["field"].startswith("source:order:"):
            if "sources" in step:
                model.execute("DELETE FROM source")
                model.executemany("INSERT INTO source VALUES (?, ?, ?)", ((row["assetId"], index, json.dumps(row)) for index, row in enumerate(step["sources"], 1)))
            continue
        ordered += 1
        asset = step["field"].removeprefix("source:order:")
        original = model.execute("SELECT attributes FROM source ORDER BY position").fetchall()
        size = len(original)
        position = model.execute("SELECT position FROM source WHERE asset = ?", (asset,)).fetchone()[0]
        if not step["value"].isdigit() or not 1 <= int(step["value"]) <= size:
            assert step.get("refused"), step
            continue
        requested = int(step["value"])
        if requested == position:
            assert step.get("noop"), step
            continue
        model.execute("""
            UPDATE source SET position = CASE
              WHEN asset = :asset THEN :requested
              WHEN :position < position AND position <= :requested THEN position - 1
              WHEN :requested <= position AND position < :position THEN position + 1
              ELSE position END
            """, dict(asset=asset, position=position, requested=requested))
        assert [json.loads(row[0]) for row in model.execute("SELECT attributes FROM source ORDER BY position")] == step["sources"], step
    assert ordered == 6, ordered
    print(f"SQLite verified {ordered} source-order vectors")
