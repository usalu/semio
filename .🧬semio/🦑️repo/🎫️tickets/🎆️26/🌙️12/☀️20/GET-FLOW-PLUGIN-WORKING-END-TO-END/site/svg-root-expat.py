"""🔬 Validate the neutral document observations with Python Expat and SQLite."""
import json
import sqlite3
from pathlib import Path
from xml.parsers.expat import ExpatError, ParserCreate

rows = json.loads(Path(__file__).with_name("svg-root-law.json").read_text(encoding="utf-8"))["cases"]
db = sqlite3.connect(":memory:")
for row in rows:
    def parse(namespace):
        root = []
        parser = ParserCreate(namespace_separator="|" if namespace else None)
        parser.StartElementHandler = lambda name, _attributes: root.append(name) if not root else None
        try:
            parser.Parse(row["text"].encode("utf-8"), True)
        except ExpatError:
            return False, None
        name = root[0]
        if namespace and "|" in name:
            uri, local = name.rsplit("|", 1)
        else:
            uri, local = "", name
        return True, {"local": local, "uri": uri}
    syntax, _ = parse(False)
    namespaced, root = parse(True)
    assert syntax == row["wellFormedXml"], (row["name"], "xml", syntax)
    assert namespaced == row["namespaceWellFormed"], (row["name"], "namespace", namespaced)
    assert root == row["expandedRoot"], (row["name"], "root", root)
    assert (namespaced and root == {"local": "svg", "uri": "http://www.w3.org/2000/svg"}) == row["svgRoot"], row["name"]
    data = row["text"].encode("utf-8")
    assert data.hex() == row["utf8Hex"], row["name"]
    assert db.execute("SELECT hex(?) = upper(?)", (data, row["utf8Hex"])).fetchone()[0] == 1, row["name"]
db.close()
print(f"Expat and SQLite agree on {len(rows)} XML, namespace and byte observations")
