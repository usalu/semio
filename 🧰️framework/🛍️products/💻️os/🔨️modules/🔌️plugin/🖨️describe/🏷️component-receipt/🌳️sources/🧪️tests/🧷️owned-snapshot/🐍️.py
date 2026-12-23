# 🔮️ Independent oracle: a module built from the snapshot is current against the snapshot and stale against the edited live tree.
import hashlib, json, pathlib, shutil, sys, tempfile

case = json.loads(pathlib.Path(sys.argv[1]).read_text(encoding="utf-8"))
with tempfile.TemporaryDirectory() as directory:
    live, frozen = pathlib.Path(directory, "live"), pathlib.Path(directory, "frozen")
    source = live / case["source"]
    source.parent.mkdir(parents=True)
    source.write_bytes(case["before"].encode())
    shutil.copytree(live, frozen)
    built = hashlib.sha256(source.read_bytes()).hexdigest()
    source.write_bytes(case["after"].encode())
    judge = lambda root: "current" if hashlib.sha256((root / case["source"]).read_bytes()).hexdigest() == built else "stale"
    assert judge(frozen) == case["expected"]["owned"]
    assert judge(live) == case["expected"]["live"]
