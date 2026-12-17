from pathlib import Path
import hashlib
import json
import sys

ticket = Path(__file__).parent
verifier = ticket / "compare-current-coordinator-dec12.py"
definitions, separator, unused = verifier.read_text().partition("\nimport zipfile\n")
assert separator and "def snapshot_entries" in definitions
tools = {}
exec(compile(definitions, str(verifier), "exec"), tools)
first, destination, *operands = sys.argv[1:]
snapshot, output = Path(first), Path(destination)
split = operands.index("--") if "--" in operands else len(operands)
stages = list(map(Path, operands[:split]))
read_paths = list(map(Path, operands[split + 1:]))
assert stages or read_paths
paths = {}
for stage in stages:
    manifest = json.loads((stage / "stage.json").read_text())
    for name, base in manifest["bases"].items():
        if name in paths:
            assert paths[name] == base
        paths[name] = base
for path in read_paths:
    assert not path.is_symlink() and path.is_file()
    paths.setdefault(str(path), hashlib.sha256(path.read_bytes()).hexdigest())
before = snapshot.stat()
hlc, count, checkpoints, entries = tools["snapshot_entries"](snapshot, paths)
after = snapshot.stat()
assert (before.st_ino, before.st_size, before.st_mtime_ns) == (after.st_ino, after.st_size, after.st_mtime_ns)
items = []
for name, base in sorted(paths.items()):
    path = Path(name)
    local = hashlib.sha256(path.read_bytes()).hexdigest() if path.is_file() and not path.is_symlink() else None
    coordinator = entries.get(name)
    items.append({"path":name,"guard":base,"local":local,"coordinator":coordinator,"localMatchesGuard":local==base,"coordinatorMatchesGuard":coordinator.get("sha256")==base if coordinator and coordinator.get("operation")=="put" else base is None})
report = {"snapshotHlc":hlc,"entries":count,"checkpoints":checkpoints,"items":items,"heldScope":{"items":[]}}
with output.open("x") as stream:
    json.dump(report, stream, ensure_ascii=False, indent=2)
for item in items:
    print(item["path"], item["localMatchesGuard"], item["coordinatorMatchesGuard"], item["guard"])
