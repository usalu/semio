import re
import sqlite3
import sys
import json
from pathlib import Path

fixture = json.loads(Path(__file__).with_name("raster-page-owner.json").read_text())
root = Path(sys.argv[1]) if len(sys.argv) > 1 else Path.cwd()
rows = []
for owner, relative in fixture["files"].items():
    source = (root / relative).read_text()
    for block in re.findall(r"^impl CommandPageSet \{\n([\s\S]*?)^\}", source, re.MULTILINE):
        names = re.findall(r"^    (?:pub )?(?:const )?fn (\w+)\(", block, re.MULTILINE)
        rows.extend((name, owner) for name in names)

with sqlite3.connect(":memory:") as database:
    database.execute("CREATE TABLE methods(name TEXT, owner TEXT)")
    database.executemany("INSERT INTO methods VALUES (?, ?)", rows)
    for name in fixture["methods"]:
        ownership = database.execute("SELECT owner FROM methods WHERE name = ? ORDER BY owner", (name,)).fetchall()
        assert ownership == [("owned-page",)], f"{name}: {ownership}"
print(f"Verified single owned-page definitions for {len(fixture['methods'])} methods")
