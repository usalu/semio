"""🧪 Independently construct and verify the snapshot clone corpus."""
import hashlib
import json
import os
from pathlib import Path
import stat
import subprocess
import sys

fixture = json.loads(Path(__file__).with_name("🧬️native-clone.json").read_text(encoding="utf-8"))
operation, name = sys.argv[1:3]
root = Path(name)

def inventory(folder):
    found = {}
    for path in sorted(folder.rglob("*")):
        rel = str(path.relative_to(folder)).replace(os.sep, "/")
        data = path.lstat()
        mode = stat.S_IMODE(data.st_mode)
        if stat.S_ISLNK(data.st_mode): found[rel] = ["link", os.readlink(path)]
        elif stat.S_ISDIR(data.st_mode): found[rel] = ["directory", mode]
        else: found[rel] = ["file", mode, hashlib.sha256(path.read_bytes()).hexdigest()]
    return found

if operation == "setup":
    tree = root / "tree"
    tree.mkdir()
    for path, mode in fixture["tree"]["directories"]:
        (tree / path).mkdir(parents=True, mode=mode)
        (tree / path).chmod(mode)
    for path, content, mode in fixture["tree"]["files"]:
        (tree / path).write_text(content, encoding="utf-8")
        (tree / path).chmod(mode)
    for path, target in fixture["tree"]["links"]: os.symlink(target, tree / path)
    os.symlink("tree", root / "root-link")
    (root / "occupied").mkdir()
    (root / "occupied" / "keep").write_text("preserve", encoding="utf-8")
    (root / "expected.json").write_text(json.dumps(inventory(tree), ensure_ascii=False))
elif operation == "directory-modes":
    binary = sys.argv[3]
    source = root / "source"; source.mkdir()
    for mode in fixture["directoryModes"]:
        path = source / str(mode); path.mkdir(); path.chmod(mode)
    previous = os.umask(0o022)
    try:
        expected = root / "expected"; actual = root / "actual"
        subprocess.run(["/bin/cp", "-cR", str(source), str(expected)], check=True)
        worker = subprocess.run([binary, fixture["operation"]], input=json.dumps({"source": str(source), "target": str(actual)}).encode(), capture_output=True, check=True)
        assert json.loads(worker.stdout) == {"cloned": True}
        for mode in fixture["directoryModes"]:
            assert stat.S_IMODE((expected / str(mode)).stat().st_mode) == stat.S_IMODE((actual / str(mode)).stat().st_mode), oct(mode)
    finally: os.umask(previous)
    print(json.dumps({"modes": len(fixture["directoryModes"]), "equal": True}))
elif operation == "verify":
    case = next(row for row in fixture["cases"] if row["id"] == sys.argv[3])
    expected = json.loads((root / "expected.json").read_text())
    assert inventory(root / "tree") == expected
    assert (root / "occupied" / "keep").read_text() == "preserve"
    if case["cloned"]:
        copy = root / case["target"]
        assert inventory(copy) == expected
        (copy / "exec.sh").write_text("modified")
        assert inventory(root / "tree") == expected
    elif case["target"] == "copy": assert not (root / "copy").exists()
    elif case["target"] == "tree/child": assert not (root / "tree/child").exists()
    elif case["target"] == "missing/copy": assert not (root / "missing").exists()
    print(json.dumps({"id": case["id"], "preserved": True}))
else: raise ValueError(operation)
