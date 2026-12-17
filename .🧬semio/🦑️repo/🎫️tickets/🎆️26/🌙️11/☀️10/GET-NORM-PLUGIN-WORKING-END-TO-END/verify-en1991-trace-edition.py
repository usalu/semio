from pathlib import Path
import json
import sqlite3

root = Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏋️en1991/🏅️standards/🔖️1/🪆️subsets/✳️any/🧭️spec-trace")
document = (root / "🔣️.json").read_text()
with sqlite3.connect(":memory:") as db:
    actual = db.execute("""
        SELECT json_extract(value, '$.realisation.kind'),
               json_extract(value, '$.realisation.edition'),
               json_extract(value, '$.realisation.source'),
               length(trim(json_extract(value, '$.realisation.reason.en'))) >= 20,
               length(trim(json_extract(value, '$.realisation.reason.de'))) >= 20
        FROM json_each(?, '$.items')
        WHERE json_extract(value, '$.id') = 'E17.10'
    """, (document,)).fetchall()
    assert actual == [("out-of-scope", "EN 1991-1-7:2006 + AC:2010",
                      "https://www.dinmedia.de/en/standard/din-en-1991-1-7/134861761", 1, 1)], actual
    counts = dict(db.execute("""
        SELECT json_extract(value, '$.realisation.kind'), count(*)
        FROM json_each(?, '$.items')
        GROUP BY 1
    """, (document,)))
    assert counts.get("out-of-scope") == 1 and not counts.get("not-modelled"), counts
    print(json.dumps({"en1991": counts}, sort_keys=True))
