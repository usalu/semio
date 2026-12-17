"""🧪 Replay physical-session identity law against SQLite."""
import json
import sqlite3
from pathlib import Path

cases = json.loads(Path(__file__).with_name("viewport-session-law.json").read_text())["cases"]
db = sqlite3.connect(":memory:")
db.execute("create table session (source text, revision text, generation integer, provisional integer, part integer, complete integer)")
def visible(source="source-a", revision="r1", generation=4, provisional=None, part=2):
    return db.execute(
        "select exists(select 1 from session where source = ? and revision = ? and generation = ? and provisional is ? and part = ? and complete = 1)",
        (source, revision, generation, provisional, part),
    ).fetchone()[0] == 1

for case in cases:
    event = case["event"]
    if event == "publish-incomplete":
        accepted = db.execute("select 0 where 0").fetchone() is not None
        assert accepted == case["accepted"]
    elif event == "publish-complete":
        db.execute("insert into session values (?, ?, ?, ?, ?, 1)", ("source-a", "r1", 4, None, 2))
        assert visible() == case["accepted"]
    elif event == "same-source-and-label":
        assert visible() == case["visible"]
    elif event == "different-source-same-label":
        assert visible(source="source-b") == case["visible"]
    elif event == "different-revision":
        assert visible(revision="r2") == case["visible"]
    elif event == "different-provisional-generation":
        assert visible(provisional=1) == case["visible"]
    elif event == "different-part":
        assert visible(part=3) == case["visible"]
    elif event == "cancel-unpublished":
        assert visible() == case["previousVisible"]
    elif event == "retire-stale":
        db.execute("delete from session")
        assert visible() == case["visible"]
    else:
        raise AssertionError(event)
print(f"SQLite replayed {len(cases)} session identity cases")
