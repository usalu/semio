"""🔄️ Brings the newest published versions of the native shell's files into the base and, merged, into the edited copy. `--dry-run` only lists. Needs a fresh segment mirror in ORIG."""
import hashlib, json, os, pathlib, subprocess, sys, time
HOME = pathlib.Path.home()
BASE, COPY, STORE = HOME / ".frz-native/base", HOME / ".frz-native/tree", pathlib.Path("/Volumes/semio-store/v1/blobs")
ORIG, DRY = pathlib.Path(os.environ["ORIG"]), "--dry-run" in sys.argv
ENGINE = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine"
ROOTS = tuple(r + "/" for r in [ENGINE, "🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite", "🧰️framework/🔨️modules/🖱️ui", "🧰️framework/🔨️modules/🕹️interaction", "🧰️framework/🔨️modules/🛂️manifest"])


def digest(file):
    return hashlib.sha256(file.read_bytes()).hexdigest() if file.is_file() else None


def content(sha):
    for blob in (STORE / sha[:2] / sha, STORE / sha):
        if blob.is_file():
            return blob.read_bytes()


heads, known = {}, {}
marks = [json.dumps(r)[1:-1].encode() for r in ROOTS] + [r.encode() for r in ROOTS]
for segment in ORIG.glob("*/segments/*.jsonl"):
    data = segment.read_bytes()
    if not any(mark in data for mark in marks):
        continue
    for line in data.splitlines():
        if not any(mark in line for mark in marks):
            continue
        row = json.loads(line)
        path = row.get("path", "")
        if path.startswith(ROOTS):
            known.setdefault(path, set()).update(filter(None, (row.get("sha256"), row.get("base"))))
            if path not in heads or heads[path]["hlc"] < row["hlc"]:
                heads[path] = row
counts = {"taken": 0, "merged": 0, "conflict": 0, "skipped": 0}
for path, row in sorted(heads.items()):
    base, copy = BASE / path, COPY / path
    current, want = digest(base), row.get("sha256") if row["operation"] == "put" else None
    if current == want or (current is not None and current not in known[path]):
        continue
    who = time.strftime("%H:%M ", time.localtime(int(row["hlc"].split("-")[0]) / 1000)) + row["hlc"].split("-", 2)[2]
    data = content(want) if want else None
    if want and data is None:
        counts["skipped"] += 1
        print("no content in the store yet:", who, path.replace(ENGINE, "R"))
        continue
    edited = digest(copy) != current and not (copy.is_file() and b"STAND-IN" in copy.read_bytes()[:200])
    state = "taken"
    if edited:
        incoming = pathlib.Path(os.environ["ORIG"]) / "incoming.tmp"
        incoming.write_bytes(data or b"")
        if base.is_file() and copy.is_file():
            result = subprocess.run(["git", "merge-file", "-p", "-L", "ours", "-L", "base", "-L", "peer", str(copy), str(base), str(incoming)], capture_output=True)
            state, merged = "conflict" if result.returncode else "merged", result.stdout
        else:
            state, merged = "conflict", copy.read_bytes() if copy.is_file() else b""
    counts[state] += 1
    if state != "taken" or "-v" in sys.argv:
        print(state, who, path.replace(ENGINE, "R"))
    if DRY:
        continue
    for target, value in ((base, data), (copy, merged if edited else data)):
        if value is None:
            target.unlink(missing_ok=True)
        else:
            target.parent.mkdir(parents=True, exist_ok=True)
            temporary = target.with_name(target.name + ".tmp")
            temporary.write_bytes(value)
            os.replace(temporary, target)
print(counts)
