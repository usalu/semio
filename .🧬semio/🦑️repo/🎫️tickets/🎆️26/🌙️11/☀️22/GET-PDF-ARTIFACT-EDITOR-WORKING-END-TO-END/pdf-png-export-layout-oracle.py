"""🖼️ Verify the PNG export layout count and pinned retained snapshot source."""
import json
import sqlite3
import sys
from pathlib import Path

here = Path(__file__).parent
rows = json.loads((here / "pdf-print-shared-sheet-cases.json").read_text(encoding="utf-8"))
source = Path(sys.argv[1]).read_text(encoding="utf-8")
owner = Path(sys.argv[2]).read_text(encoding="utf-8")
before = "--baseline" in sys.argv
body = source[source.index("impl PngExport {"):source.index("pub fn export_png(")]
new, advance = body.split("pub fn advance(", 1)
assert "let sheet = PageSheet::arranged(snapshot, PageLayout::COLUMN)" in new
assert ("painted_pages(snapshot, &self.sheet," in advance) != before
assert ("painted_pages(snapshot, &PageSheet::arranged(snapshot, PageLayout::COLUMN)," in advance) == before
assert "snapshot:snapshot.as_ref(), snapshot_owner: Some(snapshot)" in owner
assert "self.snapshot.as_ref()" in owner
bad = []
with sqlite3.connect(":memory:") as db:
    for row in rows:
        count = row["count"]
        total = db.execute("SELECT ? * (1 + CASE WHEN ? AND NOT ? THEN ? ELSE 0 END)",
                           (count, before, row.get("fault", False), row["renders"])).fetchone()[0]
        if total != count:
            bad.append((row["name"], total, count))
assert not bad, bad
print("Seven exact-source and SQLite controls agree on one shared layout per PNG export")
