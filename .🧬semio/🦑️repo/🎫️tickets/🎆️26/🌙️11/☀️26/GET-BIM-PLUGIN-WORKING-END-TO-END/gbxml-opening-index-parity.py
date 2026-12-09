import json
import sqlite3
from pathlib import Path

f = json.loads(Path(__file__).with_name("gbxml-opening-index-fixture.json").read_text())
c = sqlite3.connect(":memory:")
c.execute("create table child(room integer, ordinal integer, parent text, element text, valid integer)")
c.executemany("insert into child values (:room,:ordinal,:parent,:element,:valid)", f["children"])
c.execute("create index parent_key on child(room,parent,ordinal)")
c.execute("create index member_key on child(room,parent,element)")
out = []
for h in f["hosts"]:
    first = c.execute("select room,ordinal from child where room=? and parent=? and valid order by ordinal", (h["room"], h["id"])).fetchall()
    second = c.execute("select b.room,b.ordinal from child b where b.room=? and b.parent=? and b.valid and not exists (select 1 from child a where a.room=? and a.parent=? and a.element=b.element) order by b.ordinal", (h["otherRoom"],h["otherId"],h["room"],h["id"])).fetchall()
    out.extend([h["name"], *row] for row in first + second)
    if h["curtain"]:
        out.append([h["name"],None,None])
assert out == f["expected"], (out, f["expected"])
def bucket(room, text):
    data = text.encode()
    h = (room ^ len(data)) & 255
    for b in data[:16] + data[-16:]:
        h = ((h ^ b) * 16777619) & 255
    return h

heads = [None] * 256
links = {}
for child in reversed(f["children"]):
    key = (child["room"], child["ordinal"])
    b = bucket(child["room"],child["parent"])
    links[key] = heads[b]
    heads[b] = key
by_key = {(x["room"], x["ordinal"]):x for x in f["children"]}
def candidates(room, parent):
    if room is None:
        return []
    result, current = [], heads[bucket(room,parent)]
    while current is not None:
        child = by_key[current]
        if child["room"] == room and child["parent"] == parent:
            result.append(child)
        current = links[current]
    return result
bucket_out = []
for h in f["hosts"]:
    first = candidates(h["room"],h["id"])
    second = candidates(h["otherRoom"],h["otherId"])
    chosen = [x for x in first if x["valid"]] + [x for x in second if x["valid"] and not any(y["element"] == x["element"] for y in first)]
    bucket_out.extend([h["name"], x["room"],x["ordinal"]] for x in chosen)
    if h["curtain"]:
        bucket_out.append([h["name"],None,None])
assert bucket_out == out
assert bucket(0, f["collision"][0]) == bucket(0, f["collision"][1])
print("SQLite and bucket opening order, collisions, room keys, degenerate deduplication and fallback: passed")

for n in (256, 1024, 4096):
    groups = [0] * 256
    for i in range(n):
        groups[bucket(0, f"surface-{i}")] += 1
    inspected = sum(count * count for count in groups)
    assert inspected < n * n // 20, (n, inspected)
    print(f"{n} hosts/children: {inspected} bucket visits versus {n*n} room-wide visits")
