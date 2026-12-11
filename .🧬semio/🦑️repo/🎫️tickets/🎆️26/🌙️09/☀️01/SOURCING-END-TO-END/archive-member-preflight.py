import hashlib
import json
import sqlite3
from pathlib import Path

vector = json.loads(Path(__file__).with_name("archive-member-vectors.json").read_text())
connection = sqlite3.connect(":memory:")
connection.execute("create table member (ordinal integer, artifact_id text, kind text, standard text, subset text, owner_id text, slot text, child_id text, envelope text)")
keys = ("ordinal", "artifactId", "kind", "standard", "subset", "ownerId", "slot", "childId", "envelope")
for member in reversed(vector["members"]):
    connection.execute("insert into member values (?, ?, ?, ?, ?, ?, ?, ?, ?)", tuple(member[key] for key in keys))
rows = connection.execute("select * from member order by ordinal").fetchall()

def framed(parts):
    return b"".join(len(part).to_bytes(8, "little") + part for part in parts)

def full(rows):
    parts = [vector["parentPack"].encode(), vector["parentSpr"].encode()]
    for row in rows:
        parts.extend(str(value).encode() for value in row)
    return hashlib.sha256(framed(parts)).hexdigest()

root = framed([vector["parentPack"].encode(), vector["parentSpr"].encode()])
changed = [list(row) for row in rows]
changed[0][-1] = vector["changedMemberEnvelope"]
assert root == framed([vector["parentPack"].encode(), vector["parentSpr"].encode()])
assert full(rows) != full(changed)
assert [row[0] for row in rows] == list(range(len(rows)))
print("SQLite ordering and independent SHA-256 framing: root-only input is identical; member-aware input changes")
