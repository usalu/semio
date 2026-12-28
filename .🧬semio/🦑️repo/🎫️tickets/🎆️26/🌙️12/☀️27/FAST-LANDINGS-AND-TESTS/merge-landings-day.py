"""🧩️ Builds landings-day-stage: the named parts merged in order onto b7-2-source-stage, three-way against each part's recorded bases; the condensed operation catalogues are generated from the merged catalogue, never merged. A conflict is settled by the resolution of this script or stops it before anything is written. Usage: python3 -I merge-landings-day.py [--dry]"""
import hashlib, json, os, shutil, subprocess, sys, tempfile

LIVE = "/Users/ueli/Documents/semio/"
S = os.path.expanduser("~/.local/share/semio/")
TICKET = os.path.dirname(os.path.abspath(__file__))
BELOW = ["5a8-1-stage", "round-record-5a8-stage", "b7-2-source-stage"]
PARTS = ["land-order-stage", "land-tool-check-stage", "land-merge-stage", "land-brake-stage", "gate-submitted-stage", "land-circuit-stage", "journal-deaf-stage", "land-live-gaps-stage", "overlay-2-stage", "land-test-parts-stage"]
NAME = "landings-day-stage"
if "--dry" not in sys.argv and os.path.exists(os.path.expanduser("~/.local/share/semio/" + NAME)):
    sys.exit(NAME + " exists and carries later rebases and repairs; this script would undo them. Change the stage itself.")
OPERATIONS = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⚙️operations/"
CATALOG = OPERATIONS + "🔣️catalog.json"
GENERATED = {OPERATIONS + "🗜️runtime/🔣️.json": "full", OPERATIONS + "📖️help/🗜️runtime/🔣️.json": "help"}


def read(path):
    if path is None or not os.path.isfile(path):
        return None
    with open(path, "rb") as handle:
        return handle.read()


def sha(data):
    return None if data is None else hashlib.sha256(data).hexdigest()


def meta(name):
    with open(S + name + "/stage.json", encoding="utf-8") as handle:
        return json.load(handle)


def below(path):
    for name in reversed(BELOW):
        data = read(S + name + "/tree/" + path)
        if data is not None:
            return data
        if path in meta(name).get("deletes", []):
            return None
    return read(LIVE + path)


def recorded(part, path, digest):
    """The bytes a part recorded as base: its own copy, else any layer or lower stage that still holds that digest."""
    for name in [part] + BELOW + ["typecheck-native-stage"]:
        for candidate in (S + name + "/base/" + digest, S + name + "/tree/" + path):
            if sha(read(candidate)) == digest:
                return read(candidate)
    live = read(LIVE + path)
    return live if sha(live) == digest else None


def settle(part, path, text):
    """The one conflict of the parts, settled by understanding both sides. 🚉️land/🟦️.ts: land-merge replaced the merge block of the rebase with `originalOf`, which takes the base a stale merge left in the changeset or `base/<sha256>` of the stage and checks its digest; overlay-2 only turned the `readFileSync` of the old block into the descriptor read. Kept: the block of land-merge, with `originalOf` reading by descriptor (overlay-2 had removed the `readFileSync` import it used)."""
    if not (part == "overlay-2-stage" and path.endswith("🚉️land/🟦️.ts")):
        return None
    kept, side = [], None
    for line in text.decode().split("\n"):
        if line.startswith("<<<<<<< "):
            side = "merged"
        elif side and line.startswith("||||||| "):
            side = "base"
        elif side and line == "=======":
            side = "part"
        elif side and line.startswith(">>>>>>> "):
            side = None
        elif side in (None, "merged"):
            kept.append(line)
    result = "\n".join(kept)
    old = "const bytes=existsSync(file)?readFileSync(file):undefined;"
    assert result.count(old) == 1
    return result.replace(old, "const bytes=existsSync(file)?landLiveBytesV1(file):undefined;").encode()


def merge(ours, base, theirs):
    with tempfile.TemporaryDirectory() as folder:
        for key, value in (("o", ours), ("b", base), ("t", theirs)):
            with open(os.path.join(folder, key), "wb") as handle:
                handle.write(value)
        run = subprocess.run(["git", "merge-file", "-p", "--diff3", "-L", "merged", "-L", "base", "-L", "part"] + [os.path.join(folder, k) for k in "obt"], capture_output=True)
    return run.returncode, run.stdout


def generate(kind, text):
    script = 'const r=process.argv[1],k=process.argv[2],t=await Bun.stdin.text();const a=await import(r+"🗜️runtime/🟦️.ts"),h=await import(r+"📖️help/🗜️runtime/🟦️.ts");process.stdout.write(k==="full"?a.catalogueRuntimeFromTextV1(t):JSON.stringify(h.helpRuntimeSubsetV1(JSON.parse(t)))+"\\n");'
    return subprocess.run([os.path.expanduser("~/.bun/bin/bun"), "-e", script, LIVE + OPERATIONS, kind], input=text, capture_output=True, check=True, env={**os.environ, "SEMIO_REPO_SELF_REINSTALL": "off"}).stdout


merged, history, conflicts, deletes = {}, {}, [], []
for part in PARTS:
    for path, digest in meta(part)["bases"].items():
        theirs = read(S + part + "/tree/" + path)
        ours = merged[path] if path in merged else below(path)
        base = None if digest is None else recorded(part, path, digest)
        assert theirs is not None and (digest is None or base is not None), (part, path)
        history.setdefault(path, []).append(part)
        if path in GENERATED:
            merged[path] = theirs
        elif sha(ours) == digest or ours == theirs:
            merged[path] = theirs
        else:
            code, text = merge(ours or b"", base or b"", theirs)
            settled = settle(part, path, text) if code else None
            if code and settled is None:
                conflicts.append((part, path, sha(text)[:16], text))
            merged[path] = settled if code and settled is not None else text
    deletes += meta(part).get("deletes", [])
for path, kind in GENERATED.items():
    if path in merged:
        merged[path] = generate(kind, merged.get(CATALOG) or below(CATALOG))
for path, data in merged.items():
    if path.endswith(".json") and not conflicts:
        json.loads(data)
print(len(merged), "files,", sum(len(v) > 1 for v in history.values()), "touched by more than one part")
for part, path, key, text in conflicts:
    with open(os.path.join(tempfile.gettempdir(), "conflict-" + key), "wb") as handle:
        handle.write(text)
    print("CONFLICT", part, path.split("🔨️modules/")[-1], key, os.path.join(tempfile.gettempdir(), "conflict-" + key))
if conflicts or "--dry" in sys.argv:
    sys.exit(1 if conflicts else 0)
target = S + NAME
if os.path.isdir(target + "/tree"):
    shutil.rmtree(target + "/tree")
    shutil.rmtree(target + "/base")
os.makedirs(target + "/base")
bases = {}
for path, data in sorted(merged.items()):
    base = below(path)
    bases[path] = sha(base)
    if base is not None:
        with open(target + "/base/" + bases[path], "wb") as handle:
            handle.write(base)
    os.makedirs(os.path.dirname(target + "/tree/" + path), exist_ok=True)
    with open(target + "/tree/" + path, "wb") as handle:
        handle.write(data)
with open(target + "/stage.json", "w", encoding="utf-8") as handle:
    json.dump({"version": 1, "id": NAME, "lane": "agent", "title": "Landings of the day: gate order and early end, tool check, three-way merge of stale bases, self-reinstall brake, submitted gate runs, fleet circuit, deaf journal watcher, live checks, overlay speed and package lists and slot retirement", "after": ["b7-2-source-stage"], "bases": bases, "deletes": sorted(set(deletes))}, handle, ensure_ascii=False, indent=2)
print(NAME, "written")
