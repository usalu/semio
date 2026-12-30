import json
import sqlite3
import sys
from pathlib import Path


spec = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
db = sqlite3.connect(":memory:")
db.executescript("""
    CREATE TABLE story (id TEXT PRIMARY KEY, content TEXT NOT NULL, runs TEXT NOT NULL);
    CREATE TABLE frame (
        seq INTEGER PRIMARY KEY,
        page TEXT NOT NULL,
        id TEXT UNIQUE NOT NULL,
        story TEXT NOT NULL REFERENCES story(id),
        next TEXT,
        layer TEXT NOT NULL
    );
    CREATE TABLE layer (seq INTEGER PRIMARY KEY, id TEXT UNIQUE, name TEXT, visible INTEGER, locked INTEGER);
    CREATE TABLE frame_group (id TEXT PRIMARY KEY, name TEXT, parent TEXT);
    CREATE TABLE member (group_id TEXT, frame_id TEXT);
""")
db.executemany("INSERT INTO story VALUES (?, ?, ?)", (
    (row["id"], row["content"], json.dumps(row["styleRuns"], ensure_ascii=False))
    for row in spec["stories"]
))
db.executemany("INSERT INTO frame VALUES (?, ?, ?, ?, ?, ?)", (
    (seq, row["page"], row["id"], row["story"], row["next"], row["layer"])
    for seq, row in enumerate(spec["frames"])
))
db.executemany("INSERT INTO layer VALUES (?, ?, ?, ?, ?)", (
    (seq, row["id"], row["name"], row["visible"], row["locked"])
    for seq, row in enumerate(spec["layers"])
))
db.executemany("INSERT INTO frame_group VALUES (?, ?, ?)", (
    (row["id"], row["name"], row["parentId"]) for row in spec["groups"]
))
db.executemany("INSERT INTO member VALUES (?, ?)", (
    (row["id"], frame) for row in spec["groups"] for frame in row["frameIds"]
))

source_page = spec["sourcePage"]
source_contents = db.execute("SELECT id, content, runs FROM story ORDER BY id").fetchall()
copied_stories = [
    {"id": copy, "content": content, "styleRuns": json.loads(runs)}
    for copy, content, runs in db.execute("""
        SELECT 'story-' || s.id || '-copy', s.content, s.runs
        FROM story s
        JOIN frame f ON f.story = s.id
        WHERE f.page = ?
        GROUP BY s.id
        ORDER BY MIN(f.seq)
    """, (source_page,))
]
copied_frames = [
    {"id": frame, "story": story, "next": continuation}
    for frame, story, continuation in db.execute("""
        WITH selected AS (
            SELECT seq, id, story, next, 'frame-' || id || '-copy' AS copied_id
            FROM frame
            WHERE page = ?
        )
        SELECT f.copied_id, 'story-' || f.story || '-copy', successor.copied_id
        FROM selected f
        LEFT JOIN selected successor ON successor.id = f.next
        ORDER BY f.seq
    """, (source_page,))
]
assert copied_stories == spec["expected"]["stories"]
assert copied_frames == spec["expected"]["frames"]
copied_layers = [
    {"id": identity, "name": name, "visible": bool(visible), "locked": bool(locked),
     "objectIds": [frame for frame, in db.execute(
         "SELECT 'frame-' || id || '-copy' FROM frame WHERE page = ? AND layer = ? ORDER BY seq",
         (source_page, identity)
     )]}
    for identity, name, visible, locked in db.execute("SELECT id, name, visible, locked FROM layer ORDER BY seq")
]
copied_groups = [
    {"id": identity, "name": name, "parentId": parent,
     "frameIds": [frame for frame, in db.execute(
         "SELECT 'frame-' || f.id || '-copy' AS copied FROM member m JOIN frame f ON f.id = m.frame_id "
         "WHERE m.group_id = ? AND f.page = ? ORDER BY copied",
         (identity, source_page)
     )]}
    for identity, name, parent in db.execute("SELECT id, name, parent FROM frame_group ORDER BY id")
]
assert copied_layers == spec["expected"]["layers"]
assert copied_groups == spec["expected"]["groups"]

db.executemany("INSERT INTO story VALUES (?, ?, ?)", (
    (row["id"], row["content"], json.dumps(row["styleRuns"], ensure_ascii=False))
    for row in copied_stories
))
edit = spec["expected"]["edit"]
db.execute("UPDATE story SET content = ? || content WHERE id = ?", (edit["insert"], edit["story"]))
assert db.execute("SELECT content FROM story WHERE id = ?", (edit["story"],)).fetchone() == (edit["content"],)
db.executemany("DELETE FROM story WHERE id = ?", ((row["id"],) for row in copied_stories))
assert db.execute("SELECT id, content, runs FROM story ORDER BY id").fetchall() == source_contents
print(json.dumps({"stories": copied_stories, "frames": copied_frames, "layers": copied_layers, "groups": copied_groups, "edited": edit["content"]}, ensure_ascii=False))

