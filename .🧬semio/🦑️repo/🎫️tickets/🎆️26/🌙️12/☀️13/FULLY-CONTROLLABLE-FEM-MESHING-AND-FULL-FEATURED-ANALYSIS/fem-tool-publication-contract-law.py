from pathlib import Path
import re
import sqlite3
import sys

with sqlite3.connect(":memory:") as db:
    db.executescript("""
        CREATE TABLE tools (id TEXT PRIMARY KEY);
        CREATE TABLE publication (id TEXT PRIMARY KEY, lanes TEXT NOT NULL CHECK (lanes <> ''),
              CHECK (instr(lanes, 'HostOnly') = 0 OR lanes = 'HostOnly'));
    """)
    for path in map(Path, sys.argv[1:]):
        source = path.read_text(encoding="utf-8")
        tools = re.search(r"const FEM\dD_RETAINED_TOOL_IDS:.*?= &\[(.*?)\];", source, re.S)
        publication = re.search(r"const FEM\dD_(?:RETAINED_)?PUBLICATION_CONTRACTS:.*?= &\[(.*?)\];", source, re.S)
        assert tools and publication, path
        db.execute("DELETE FROM tools")
        db.execute("DELETE FROM publication")
        db.executemany("INSERT INTO tools VALUES (?)", ((tool,) for tool in re.findall(r'"([^"]+)"', tools[1])))
        for tool, lane_list in re.findall(r'tool_id:\s*"([^"]+)",\s*lanes:\s*&\[(.*?)\]', publication[1]):
            lanes = re.findall(r"ArtifactToolPublicationLane::(\w+)", lane_list)
            assert len(lanes) == len(set(lanes)), tool
            db.execute("INSERT INTO publication VALUES (?, ?)", (tool, ",".join(lanes)))
        mismatches = db.execute("""
            SELECT id FROM tools WHERE id NOT IN (SELECT id FROM publication)
            UNION ALL
            SELECT id FROM publication WHERE id NOT IN (SELECT id FROM tools)
        """).fetchall()
        assert not mismatches, mismatches
        count = db.execute("SELECT COUNT(*) FROM tools").fetchone()[0]
        print(f"PASS {path.parent.name} verified {count} exact publication contracts")

