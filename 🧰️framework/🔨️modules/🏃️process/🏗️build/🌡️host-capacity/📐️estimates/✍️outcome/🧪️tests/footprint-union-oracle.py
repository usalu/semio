"""🧮 Check process-footprint union with Python and independent SQLite recursion."""
import json,sqlite3
from pathlib import Path

def reference(case):
    if case["cancelled"] or not case["roots"]:
        return None
    nodes={row["pid"]:row for row in case["processes"]}
    todo=list(case["roots"]);seen=set()
    while todo:
        pid=todo.pop()
        if pid in seen:
            continue
        row=nodes.get(pid)
        if row is None or row["bytes"] is None:
            return None
        seen.add(pid)
        todo.extend(child["pid"] for child in nodes.values() if child["parent"]==pid)
    if len(seen)==1:
        return None
    return sum(nodes[pid]["bytes"] for pid in seen)

def sqlite_oracle(case):
    if case["cancelled"] or not case["roots"]:
        return None
    with sqlite3.connect(":memory:") as db:
        db.execute("create table process(pid integer primary key,parent integer,bytes integer)")
        db.execute("create table root(pid integer)")
        db.executemany("insert into process values (:pid,:parent,:bytes)",case["processes"])
        db.executemany("insert into root values (?)",((pid,) for pid in case["roots"]))
        total,count,known=db.execute("""with recursive reachable(pid) as (
          select pid from root union select p.pid from process p join reachable r on p.parent=r.pid
        ) select sum(p.bytes),count(*),count(p.bytes) from reachable r left join process p on p.pid=r.pid""").fetchone()
        return total if count>1 and known==count else None

fixture=json.loads(Path(__file__).with_name("footprint-union.json").read_text())
assert fixture["version"]==1
for case in fixture["cases"]:
    assert reference(case)==case["expectedBytes"],case["id"]
    assert sqlite_oracle(case)==case["expectedBytes"],case["id"]
print(f"{len(fixture['cases'])} footprint union cases agree with SQLite")

births=json.loads(Path(__file__).with_name("creator-birth.json").read_text())
with sqlite3.connect(":memory:") as db:
    for case in births:
        edge,=db.execute("""select case when max(:parent,:child) > :snapshot
            or :parent = :child then null else :parent < :child end""",case).fetchone()
        assert edge==case["edge"],case
print(f"{len(births)} creator birth cases agree with SQLite")
