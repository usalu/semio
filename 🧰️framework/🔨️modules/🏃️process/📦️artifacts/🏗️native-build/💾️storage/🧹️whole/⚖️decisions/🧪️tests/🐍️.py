import json, sqlite3, sys

fixture = json.load(open(sys.argv[1], encoding="utf-8"))
mounts = json.load(open(sys.argv[2], encoding="utf-8"))
KINDS = ("compiler-workspace", "compiler-state", "artifact-publication", "artifact-restore")


def verdict(db, allocations):
    db.execute("delete from alloc")
    for row in allocations:
        extra = set(row) - {"id", "owner", "kind", "bytes", "phase"}
        db.execute("insert into alloc values(?,?,?,?,?,?)", (row["id"], row["kind"], row["phase"], 1 if extra else 0, row["bytes"], row["owner"]))
    return db.execute(
        "select case when count(*)=0 then 'empty' when sum(kind='persistent-state')>0 then 'persistent-state' when count(*)>1 then case when sum(phase='committed' and extra=0 and bytes>=1 and kind='compiler-workspace')=count(*) and count(distinct id)=count(*) and count(distinct owner)=count(*) then 'lane-charges' else 'foreign-charge' end "
        "when sum(phase='committed' and extra=0 and bytes>=1 and kind in ('compiler-workspace','compiler-state','artifact-publication','artifact-restore'))=1 then 'admitted' else 'incomplete-charge' end from alloc"
    ).fetchone()[0]


def subset(db, expected, remaining):
    db.execute("delete from expected"); db.execute("delete from remaining")
    db.executemany("insert into expected values(?,?)", expected); db.executemany("insert into remaining values(?,?)", remaining)
    return db.execute("select count(*) from remaining left join expected using(path) where expected.path is null or expected.stamp<>remaining.stamp").fetchone()[0] == 0


def evidence(db, case):
    darwin = case["platform"] == "darwin"
    allowed = [["", "directory"], ["image.json", "file"], ["fixed.dmg" if darwin else "fixed.dir", "file"], ["m", "directory"]] + ([] if darwin else [["v", "directory"], ["v/storage-events.jsonl", "file"]])
    return subset(db, allowed, case["rows"])


def binding(case):
    forward, backward = {}, {}

    def same(a, b):
        if a[0] != b[0] or a[1] != b[1]:
            return False
        return forward.setdefault(a[2], b[2]) == b[2] and backward.setdefault(b[2], a[2]) == a[2]
    return (
        same(("1", 448, case["recordedDevice"]), ("1", 448, case["currentDevice"]))
        and same(("2", 448, case["recordedDevice"]), ("2", 448, case["currentDevice"]))
        and same((case["recordedInode"], 384, case["recordedDevice"]), (case["currentInode"], 384, case["currentDevice"]))
    )


db = sqlite3.connect(":memory:")
db.executescript("create table alloc(id text,kind text,phase text,extra integer,bytes integer,owner text);create table expected(path text primary key,stamp text);create table remaining(path text primary key,stamp text)")
volume, journal = fixture["payloadRoots"]["volume"], fixture["payloadRoots"]["journal"]
out = {
    "verdicts": [verdict(db, case["allocations"]) for case in fixture["verdicts"]],
    "cases": [verdict(db, case["allocations"]) == "admitted" for case in fixture["cases"]],
    "continuation": [subset(db, case["expected"], case["remaining"]) for case in fixture["continuation"]],
    "evidence": [evidence(db, case) for case in fixture["evidence"]],
    "bindings": [binding(case) for case in fixture["bindings"]],
    "projections": [case["directoryUnits"] + len(".retired") + 1 + case["suffixUnits"] <= 256 for case in fixture["projections"]],
    "payloadRoots": [case["platform"] != "darwin" and len(case["path"].split("/")) == 2 and case["path"].split("/")[0] == volume and case["path"].split("/")[1] != journal for case in fixture["payloadRoots"]["cases"]],
    "mounts": [db.execute("select ? = ?", (case["published"], case["actual"])).fetchone()[0] == 1 for case in mounts["cases"]],
}
print(json.dumps(out))
