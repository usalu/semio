"""🧪 Run the data-driven cases in puzzle-source-witness-cases.json against the Puzzle source witness."""

from hashlib import sha256
import json
from pathlib import Path
from tempfile import TemporaryDirectory
import subprocess
import sys

sys.dont_write_bytecode = True
ticket = Path(__file__).resolve().parent
sys.path.insert(0, str(ticket))
from puzzle_source_snapshot import materialize
from puzzle_source_witness import capture_source_identity, require_source_identity

spec = json.loads((ticket / "puzzle-source-witness-cases.json").read_text(encoding="utf-8"))
failures = []
for case in spec["cases"]:
    with TemporaryDirectory() as directory:
        root = Path(directory)
        for name, text in spec["files"].items():
            (root / name).parent.mkdir(parents=True, exist_ok=True)
            (root / name).write_text(text)
        depfile = root / "out.d"
        write = lambda closure: depfile.write_text("out.wasm: " + " ".join(closure) + "\n")
        if not case.get("firstLink"):
            write(spec["closure"])
        before = capture_source_identity(root, (), depfile)
        baseline = {name: sha256(text.encode()).hexdigest() for name, text in spec["files"].items()} if case.get("baseline") else None
        for name, text in case["edits"].items():
            (root / name).write_text(text)
        write(case.get("closureAfter", spec["closure"]))
        try:
            require_source_identity(root, before, (), depfile, baseline)
            refused = False
        except SystemExit:
            refused = True
    if refused != case["refused"]:
        failures.append(case["name"])
    print(("ok   " if refused == case["refused"] else "FAIL ") + case["name"])


def check(name, condition):
    print(("ok   " if condition else "FAIL ") + name)
    if not condition:
        failures.append(name)


snapshot = {**spec["snapshot"], "files": {**spec["files"], **spec["snapshot"]["files"]}}
with TemporaryDirectory() as directory:
    root = Path(directory) / "repo"
    for name, text in snapshot["files"].items():
        (root / name).parent.mkdir(parents=True, exist_ok=True)
        (root / name).write_text(text)
    subprocess.run(["git", "init", "-q"], cwd=root, check=True)
    base = Path(directory) / "base"
    depfile = Path(directory) / "out.d"
    tree, digests = materialize(root, base)
    check("snapshot digests every listed file", "🌎️hub/a.rs" in digests and "a.rs" not in digests)
    check("tree files are hard links to read-only blobs", (tree / "🌎️hub/a.rs").stat().st_nlink >= 2 and not (tree / "🌎️hub/a.rs").stat().st_mode & 0o222)
    for step in snapshot["steps"]:
        for name, text in step.get("afterSnapshot", {}).items():
            (root / name).write_text(text)
        for name in step.get("delete", []):
            (root / name).unlink()
        if step.get("resync"):
            tree, digests = materialize(root, base)
        if "tamper" in step:
            recorded = capture_source_identity(tree, (), None)
            for name, text in step["tamper"].items():
                (tree / name).unlink()
                (tree / name).write_text(text)
            try:
                require_source_identity(tree, recorded, ())
                refused = False
            except SystemExit:
                refused = True
            check(step["name"], refused == step["refused"])
            continue
        content = {name: (tree / name).read_text() for name in step["expect"]}
        check(step["name"], content == step["expect"] and not any((tree / name).exists() for name in step.get("absent", [])))
raise SystemExit(1 if failures else 0)
