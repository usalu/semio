"""🧪️ Check CPU profile attribution against explicit stack vectors."""
import gzip
from hashlib import sha256
import importlib.machinery
import importlib.util
import json
from pathlib import Path
import sqlite3
from tempfile import TemporaryDirectory

folder = Path(__file__).parent
loader = importlib.machinery.SourceFileLoader("profile_worker_costs", str(folder / "profile-worker-costs.py"))
module = importlib.util.module_from_spec(importlib.util.spec_from_loader(loader.name, loader))
loader.exec_module(module)


def fixture(row):
    nodes = []
    for identity, parent, script, index in row["frames"]:
        node = {"id": identity, "callFrame": {"url": f"wasm://wasm/{script}" if script else "http://localhost/worker.js",
            "scriptId": script or "js", "functionName": f"wasm-function[{index}]" if script else "run"}}
        children = [frame[0] for frame in row["frames"] if frame[1] == identity]
        if children:
            node["children"] = children
        nodes.append(node)
    return {"windows": [{"phase": row["phase"], "profiles": [{"target": "one", "url": "local-worker",
        "profile": {"nodes": nodes, "samples": [sample for sample, _ in row["samples"]],
            "timeDeltas": [micros for _, micros in row["samples"]]}}]}], "failures": []}


def sqlite_oracle(row):
    with sqlite3.connect(":memory:") as db:
        db.execute("CREATE TABLE frames(id, parent, script, function)")
        db.executemany("INSERT INTO frames VALUES (?, ?, ?, ?)", row["frames"])
        db.execute("CREATE TABLE samples(frame, micros)")
        db.executemany("INSERT INTO samples VALUES (?, ?)", row["samples"])
        return [list(values) for values in db.execute("""
            WITH RECURSIVE linked(sample, frame, parent, script, function, micros, own) AS (
                SELECT s.rowid,f.id,f.parent,f.script,f.function,s.micros,1
                FROM samples s JOIN frames f ON s.frame=f.id
                UNION ALL
                SELECT a.sample,f.id,f.parent,f.script,f.function,a.micros,0
                FROM linked a JOIN frames f ON a.parent=f.id
            ), unique_frames AS (
                SELECT sample,script,function,micros,MAX(own) own
                FROM linked WHERE script IS NOT NULL GROUP BY sample,script,function,micros
            )
            SELECT script,function,SUM(own*micros),SUM(micros)
            FROM unique_frames GROUP BY script,function ORDER BY script,function
        """)]


rows = json.loads((folder / "worker-profile-cases.json").read_text())
for row in rows:
    aggregate = module.costs(fixture(row), 20)
    assert all(capture["phase"] == row["phase"] for capture in aggregate)
    assert all(capture["sampledMicros"] == sum(sample[1] for sample in row["samples"]) for capture in aggregate)
    actual = sorted([capture["script"], fn["index"], fn["exclusiveMicros"], fn["inclusiveMicros"]]
        for capture in aggregate for fn in capture["functions"])
    assert actual == row["expected"] == sqlite_oracle(row), (row["phase"], actual)
with TemporaryDirectory(dir=folder / "🗑️generated", prefix="pc-") as directory:
    served = Path(directory) / "core.gz"
    content = b"\0asm\1\0\0\0"
    served.write_bytes(gzip.compress(content))
    script = {"scriptSha256": sha256(content).hexdigest(), "scriptLength": len(content)}
    wrong_size = {**script, "scriptLength": len(content) + 1}
    wrong_digest = {**script, "scriptSha256": sha256(content + b"\0").hexdigest()}
    assert module.select_core([wrong_size, script, wrong_digest], served) == [script]
    try:
        module.select_core([wrong_size, wrong_digest], served)
    except ValueError:
        pass
    else:
        raise AssertionError("incorrect script identity was admitted")

print(f"{len(rows)} profile cases match exact vectors and independent recursive SQLite aggregation, and served-core selection fails closed")
