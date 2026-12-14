import json
import re
import sqlite3
import sys
from pathlib import Path
fixture, factory, contract = (Path(path).read_text(encoding="utf-8") for path in sys.argv[1:])
def constants(text, name):
    return re.findall(r'"([^"]+)"', re.search(r'const\s+' + name + r'\s*:[^=]+?=\s*&\[(.*?)\];', text, re.S)[1])
expected = json.loads(fixture)
tools = constants(contract, "LAYOUT_EXPORT_TOOL_IDS")
reads = constants(factory, "DOCUMENT_ORIGINAL_READ_TOOLS")
with sqlite3.connect(":memory:") as db:
    db.execute("PRAGMA foreign_keys = ON")
    db.execute("CREATE TABLE tools(id TEXT PRIMARY KEY)")
    db.execute("CREATE TABLE reads(id TEXT PRIMARY KEY REFERENCES tools)")
    db.executemany("INSERT INTO tools VALUES (?)", ((tool,) for tool in tools))
    db.executemany("INSERT INTO reads VALUES (?)", ((tool,) for tool in reads))
    result = dict(db.execute("SELECT tools.id, reads.id IS NOT NULL FROM tools LEFT JOIN reads USING(id)"))
    assert result == expected, (result, expected)
    for invalid in [reads[0], "exportUnknown"]:
        try:
            db.execute("INSERT INTO reads VALUES (?)", (invalid,))
        except sqlite3.IntegrityError:
            pass
        else:
            raise AssertionError(invalid)
print(f"{len(tools)} live factory permissions and duplicate/foreign refusal")
