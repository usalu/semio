"""🌱️ Independent SQL law and actual-source ordering for Curve warm source admission."""
import json, sqlite3
from pathlib import Path
root = Path("✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d")
fixture = next(root.rglob("📥️curve-seed/🧪️tests/warm-source.json"))
source = fixture.parent.parent / "🦀️.rs"
text = source.read_text().split("pub fn admit_warm_source_original",1)[1].split("pub fn take_seed_original",1)[0]
checks = ["self.binding != CommandSource::original", "cx.is_cancelled()", "retained_clone_grant_admits(cx.retained_grant()", "read.operation.canonical_base_revision", "read.validate_current", "snapshot.rules.linear.is_none()", "self.result.take()"]
assert [text.index(x) for x in checks] == sorted(text.index(x) for x in checks)
db = sqlite3.connect(":memory:")
cases = json.loads(fixture.read_text())
for row in cases:
    args = tuple(row[k] for k in ("bound","current","sameRevision","hasPlan","funded","cancelled","occupied"))
    got = db.execute("select ? and ? and ? and ? and ? and not ? and not ?", args).fetchone()[0]
    assert bool(got) == row["move"], row
print(f"{len(cases)} independent warm source cases and production ordering passed")
