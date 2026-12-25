#!/usr/bin/env python3
"""🛬️ Lands l1 on live only where live still is what was reviewed. `plan` writes the manifest, `check` is the dry run,
`apply --apply` writes. It never deletes, never touches git and writes nothing when any file differs or is held."""
import hashlib, json, os, pathlib, re, subprocess, sys, tempfile, datetime

HERE = pathlib.Path(__file__).resolve().parent
LIVE, L1, LIVE1 = "/Users/ueli/Documents/semio", "/private/tmp/l1", "/private/tmp/live-1"
CLONED = datetime.datetime(2026, 12, 24, 5, 34).timestamp()
MANIFEST = HERE / "landing-l1-2026-12-24.manifest.json"
STDIO = "✏️s/🔌️plugins/🗄️stdio/"
SKIP = {".cache", "node_modules", ".git", ".nx", "target", "dist", "__pycache__", "🗑️generated", ".venv", ".🧬semio", ".attempts", ".boot-recovery-guards", ".claude", ".devcontainer"}
GENERATED = ("Cargo.lock", "📋️build-owners.json")
JUNK = (".log", ".sqlite", ".pyc", ".DS_Store", ".staged", ".jsonl", ".exit")


def read(root, path):
    try:
        with open(os.path.join(root, path), "rb") as handle:
            return handle.read()
    except OSError:
        return None


def digest(data):
    return None if data is None else hashlib.sha256(data).hexdigest()


def walk(root):
    found = {}
    for base, dirs, files in os.walk(root):
        dirs[:] = [d for d in dirs if d not in SKIP and not d.startswith("bazel-") and not os.path.islink(os.path.join(base, d))]
        for name in files:
            full = os.path.join(base, name)
            if not os.path.islink(full):
                stat = os.stat(full)
                found[os.path.relpath(full, root)] = (stat.st_size, stat.st_mtime)
    return found


def git(*args):
    return subprocess.run(["git", "-C", LIVE, *args], capture_output=True)


def merge(ours, base, theirs):
    with tempfile.TemporaryDirectory() as folder:
        names = [os.path.join(folder, n) for n in ("live", "base", "l1")]
        for name, data in zip(names, (ours, base, theirs)):
            pathlib.Path(name).write_bytes(data)
        done = subprocess.run(["git", "merge-file", "-p", *names], capture_output=True)
        return done.returncode, done.stdout


def contents(entry):
    """🧪️ The bytes an entry would write, recomputed from the trees it names."""
    path, theirs = entry["path"], read(L1, entry["path"])
    if entry["action"] in ("new", "replace"):
        return theirs
    ours = read(LIVE, path)
    base = read(LIVE1, path) if entry["base"] == "live-1" else git("show", f"{entry['base']}:{path}").stdout
    return merge(ours, base, theirs)[1]


def order(entry):
    path, new, manifest = entry["path"], entry["action"] == "new", entry["path"].endswith("Cargo.toml")
    layer = 0 if "/🔨️modules/" in path and "/🛍️products/" not in path else 1 if path.startswith("🧰️framework/") else 2
    stage = (1 if manifest else 0) if new else (2 if manifest else 3)
    return (stage, layer, path)


def plan():
    commit = git("log", "--until=2026-12-24 05:34", "-1", "--format=%H").stdout.decode().strip()
    text = (HERE / "l1-base-files.md").read_text(encoding="utf-8")
    taken = {p for p in re.findall(r"`((?:✏️s|🧰️framework)/[^`]+)`", text) if "🖨️raster" in p}
    live, l1 = walk(LIVE), walk(L1)
    entries, held, left = [], [], []
    for path in sorted(set(live) | set(l1)):
        if path.endswith(JUNK) or path.startswith("--"):
            continue
        ours, theirs = read(LIVE, path) if path in live else None, read(L1, path) if path in l1 else None
        if ours == theirs:
            continue
        ours_new = path in live and live[path][1] > CLONED
        theirs_new = path in l1 and l1[path][1] > CLONED
        mine = theirs_new or (path in taken and not path.startswith(STDIO))
        if not mine:
            continue
        hold = lambda why: held.append({"path": path, "why": why})
        leave = lambda why: left.append({"path": path, "why": why})
        if theirs is None:
            leave("l1 removed it; live keeps it")
        elif path.endswith(GENERATED):
            leave("generated: regenerate on live after landing")
        elif path in taken:
            original = read(LIVE1, path)
            if theirs == original:
                leave("l1 has the older live-1 copy; live's stays, l1 must take it and recompile")
                continue
            if ours is None or original is None:
                hold("raster copy without a live-1 original on one side")
            elif merge(ours, original, theirs)[0]:
                hold("conflict between l1's edit and live's newer raster export")
            else:
                entries.append({"path": path, "action": "merge", "base": "live-1"})
        elif ours is None:
            if git("cat-file", "-e", f"{commit}:{path}").returncode == 0:
                hold("live removed or moved it; l1 changed it")
            else:
                entries.append({"path": path, "action": "new"})
        elif ours_new:
            original = git("show", f"{commit}:{path}")
            if original.returncode or merge(ours, original.stdout, theirs)[0]:
                hold("changed on both sides, needs a hand merge")
            else:
                entries.append({"path": path, "action": "merge", "base": commit})
        else:
            entries.append({"path": path, "action": "replace"})
    for entry in entries:
        entry["live"] = digest(read(LIVE, entry["path"]))
        entry["result"] = digest(contents(entry))
    entries.sort(key=order)
    MANIFEST.write_text(json.dumps({"entries": entries, "held": held, "left": left}, ensure_ascii=False, indent=1), encoding="utf-8")
    print(f"{len(entries)} to land, {len(held)} held (blocking), {len(left)} left as on live")


def differences(manifest):
    for entry in manifest["entries"]:
        if digest(read(LIVE, entry["path"])) != entry["live"]:
            yield f"live changed: {entry['path']}"
        elif digest(contents(entry)) != entry["result"]:
            yield f"source changed: {entry['path']}"


def check(manifest):
    found = list(differences(manifest))
    for entry in manifest["entries"]:
        print(order(entry)[0], entry["action"], entry["path"])
    for label, items in (("HELD", manifest["held"]), ("LEFT", manifest["left"])):
        for item in items:
            print(label, item["why"], "·", item["path"])
    for line in found:
        print("STOP", line)
    print(f"{len(manifest['entries'])} to land, {len(manifest['held'])} held, {len(found)} differences")
    return 1 if found else 0


def apply(manifest):
    if manifest["held"] or list(differences(manifest)):
        sys.exit("nothing written: held files or differences; run `check`")
    staged, staging = [], pathlib.Path(tempfile.mkdtemp(prefix="landing-", dir=pathlib.Path(LIVE).parent))
    for entry in manifest["entries"]:
        target = pathlib.Path(LIVE, entry["path"])
        target.parent.mkdir(parents=True, exist_ok=True)
        temporary = staging / str(len(staged))
        temporary.write_bytes(contents(entry))
        staged.append((temporary, target, entry))
    for index, (temporary, target, entry) in enumerate(staged):
        if digest(read(LIVE, entry["path"])) != entry["live"]:
            for rest, *_ in staged[index:]:
                rest.unlink()
            sys.exit(f"stopped after {index} files: live changed: {entry['path']}")
        os.replace(temporary, target)
    staging.rmdir()
    print(f"{len(staged)} files landed")


if __name__ == "__main__":
    verb = sys.argv[1] if len(sys.argv) > 1 else "check"
    if verb == "plan":
        plan()
    elif verb == "apply" and "--apply" in sys.argv:
        apply(json.loads(MANIFEST.read_text(encoding="utf-8")))
    else:
        sys.exit(check(json.loads(MANIFEST.read_text(encoding="utf-8"))))
