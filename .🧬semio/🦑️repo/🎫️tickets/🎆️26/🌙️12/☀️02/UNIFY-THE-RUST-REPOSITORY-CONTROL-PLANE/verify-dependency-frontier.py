"""🧾️ Compares native frontier pruning with POSIX stat and checks the sealed evidence fence."""

import hashlib
import json
import os
from pathlib import Path
import stat
import subprocess
import sys
import tempfile
import time


def json_bytes(value):
    return json.dumps(value, ensure_ascii=False, separators=(",", ":")).encode()


def physical(path):
    try:
        return path.lstat()
    except (FileNotFoundError, NotADirectoryError):
        return None


def state(info):
    if info is None:
        return ["missing"]
    kind = {stat.S_IFDIR: "directory", stat.S_IFREG: "file", stat.S_IFLNK: "symlink"}
    return [kind.get(stat.S_IFMT(info.st_mode), "other"), str(info.st_dev), str(info.st_ino), info.st_mode]


def analyze(data, root, verified):
    directories, unsettled, selected = {}, set(), []
    for row in map(json.loads, data.splitlines()):
        flavour, path = row[:2]
        facts = physical(root / path)
        actual = state(facts)
        if flavour == "s":
            if actual != row[2:] and (path not in verified or actual[0] != "file"):
                selected.append(row)
            continue
        directories[path] = row[-1]
        if actual[0] == "directory":
            stable = row[7] == 1 and actual[1:] + [str(facts.st_mtime_ns), str(facts.st_ctime_ns)] == row[2:7]
        else:
            stable = row[-1] == 0 and actual[0] != "symlink"
        if not stable:
            unsettled.add(path)
            selected.append(row)
    flags = [[path, relevant] for path, relevant in directories.items() if path != "." and str(Path(path).parent) in unsettled]
    return dict(version=1, sha256=hashlib.sha256(data).hexdigest(), rows=selected, flags=flags)


def run(worker, root, store, evidence, verified=()):
    body = dict(version=1, workspace=str(root), store=str(store), evidence=evidence, manifestTexts=list(verified))
    return subprocess.run([worker, "--verify-repo-dependency-frontier-v1"], input=json_bytes(body), capture_output=True, timeout=600)


def directory(root, name, relevant):
    info = (root / name).lstat()
    return ["d", name, *state(info)[1:], str(info.st_mtime_ns), str(info.st_ctime_ns), 1, "1"*32, "2"*32, relevant]


def write(store, rows):
    data = b"".join(json_bytes(row) + b"\n" for row in rows)
    sha = hashlib.sha256(data).hexdigest()
    name = sha + ".frontier.ndjson"
    (store / "generation" / name).write_bytes(data)
    return dict(name=name, sha256=sha, bytes=len(data), rows=len(rows)), data


def verify_fixture(worker, area):
    with tempfile.TemporaryDirectory(dir=area, prefix="frontier-") as directory_name:
        area = Path(directory_name).resolve()
        root, store = area / "source", area / "store"
        (store / "generation").mkdir(parents=True)
        for name in ("branch/nested", "drop"):
            (root / name).mkdir(parents=True)
        (root / "manifest.json").write_text("{}")
        (root / "foreign").write_text("first")
        basic = [directory(root, ".", 1), directory(root, "branch", 1), directory(root, "branch/nested", 0), directory(root, "drop", 0)]
        for name in ("manifest.json", "foreign", "unseen"):
            basic.append(["s", name, *state(physical(root / name))])
        evidence, bytes_ = write(store, basic)
        first = run(worker, root, store, evidence)
        assert first.returncode == 0 and json.loads(first.stdout) == analyze(bytes_, root, set())
        assert json.loads(first.stdout)["rows"] == []
        (root / "branch/extra").mkdir()
        (root / "drop").rmdir()
        (root / "replacement").write_text("second")
        (root / "replacement").replace(root / "foreign")
        (root / "unseen").symlink_to(root / "foreign")
        verified = {"foreign"}
        after = run(worker, root, store, evidence, verified)
        assert after.returncode == 0 and json.loads(after.stdout) == analyze(bytes_, root, verified)
        assert [row[1] for row in json.loads(after.stdout)["rows"]] == [".", "branch", "unseen"]
        evidence_file = store / "generation" / evidence["name"]
        evidence_file.write_bytes(bytes_[:-1] + b" ")
        bad = run(worker, root, store, evidence)
        assert (bad.returncode, bad.stdout) == (75, b"")
        evidence_file.unlink()
        other = area / "lookalike"
        other.write_bytes(bytes_)
        evidence_file.symlink_to(other)
        linked = run(worker, root, store, evidence)
        assert (linked.returncode, linked.stdout) == (75, b"")


if __name__ == "__main__":
    worker, area, *checkout = sys.argv[1:]
    verify_fixture(worker, Path(area))
    print("Physical neutral frontier, late member, matching manifest, missing irrelevant subtree and corruption passed")
    if checkout:
        root, store = map(Path, checkout)
        root, store = root.resolve(), store.resolve()
        receipt = next(v for p in (store / "generation").glob("*.receipt.json") if (v := json.loads(p.read_bytes()))["scope"] == ".")
        evidence = receipt["membership"]["frontier"]
        verified = {row["path"] for row in receipt["membership"]["texts"]}
        data = (store / "generation" / evidence["name"]).read_bytes()
        start = time.monotonic()
        observed = run(worker, root, store, evidence, verified)
        elapsed = time.monotonic() - start
        assert observed.returncode == 0, (observed.returncode, observed.stderr)
        native = json.loads(observed.stdout)
        reference = analyze(data, root, verified)
        assert native == reference
        print(json.dumps(dict(rows=evidence["rows"], picked=len(native["rows"]), bytes=len(observed.stdout), seconds=elapsed)))
