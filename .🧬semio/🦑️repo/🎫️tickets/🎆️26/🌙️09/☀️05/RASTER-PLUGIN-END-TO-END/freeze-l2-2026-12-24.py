#!/usr/bin/env python3
"""🧊️ The frozen landing tree l2: `freeze` writes the manifest (live hash and l2 hash of every file that differs) and the
provenance list, `check` is the dry run, `apply --apply` writes live. Writes nothing when any live file changed."""
import collections, datetime, hashlib, json, os, pathlib, re, shutil, subprocess, sys, tempfile

HERE = pathlib.Path(__file__).resolve().parent
LIVE, L2 = "/Users/ueli/Documents/semio", "/private/tmp/l2"
CLONED = datetime.datetime(2026, 12, 24, 7, 56).timestamp()
MANIFEST, PROVENANCE = HERE / "landing-l2-2026-12-24.manifest.json", HERE / "l2-provenance-2026-12-24.md"
SKIP = {".cache", "node_modules", ".git", ".nx", "target", "dist", "__pycache__", "🗑️generated", ".venv"}
ROOT_SKIP = {"--help", "--help.pub", ".🧬semio", ".attempts", ".boot-recovery-guards"}
PATCHES = ["turn-identity-work", "dropped-stroke-on-l1", "held-strokes-react-on-l1", "keyboard-react-selection", "keyboard-wgpu", "keyboard-lines", "crate-splits-on-l1", "raster-members-on-l2", "static-site-shell-on-l2", "skip-wasm-opt-on-l2", "static-blob-want-on-l2", "paged-receive-progress", "paged-batches-64k", "paged-folder-law-identity", "static-data-dir-on-l2", "lifetime-totals-u64", "raster-io-formats-compile-on-l2", "raster-io-formats-append-on-l2", "raster-losses-deref-on-l2", "raster-export-work-borrows-on-l2", "raster-fault-notice-duplicates-on-l2", "raster-json-import-notices-on-l2", "worker-turn-budget"]
SWITCHES = ["static-site-shell-on-l2", "skip-wasm-opt-on-l2", "static-blob-want-on-l2", "static-data-dir-on-l2"]
HAND = ("📤️export-formats/🦀️.rs", "📤️export/🦀️.rs", "📤️export/🧵️work/🦀️.rs", "🔌️app-assembly/🦀️.rs", "🔁️wire-and-action-bridge-laws/🦀️.rs", "🔌️plugin-app-impl/🦀️.rs", "⚙️settings-and-dock-persistence/🦀️.rs")


def digest(root, path):
    try:
        with open(os.path.join(root, path), "rb") as handle:
            return hashlib.sha256(handle.read()).hexdigest()
    except OSError:
        return None


def touched(name):
    lines = (HERE / f"{name}.patch").read_text(encoding="utf-8").split("\n")
    return {line[4:].split("\t")[0].split("/", 1)[-1] for line in lines if line.startswith("+++ ")}


def without_switches(path):
    """🧊️ The l2 bytes of `path` with the website switches taken out; `None` when only they create the file."""
    with tempfile.TemporaryDirectory() as folder:
        target = pathlib.Path(folder, path)
        target.parent.mkdir(parents=True)
        shutil.copyfile(os.path.join(L2, path), target)
        for name in reversed(SWITCHES):
            if path in touched(name):
                subprocess.run(["git", "apply", "-R", f"--include={path}", str(HERE / f"{name}.patch")], cwd=folder, check=True, env={**os.environ, "GIT_CEILING_DIRECTORIES": os.path.dirname(folder)})
        return target.read_bytes() if target.exists() else None


def content(entry):
    return without_switches(entry["path"]) if entry.get("stripped") else pathlib.Path(L2, entry["path"]).read_bytes()


def hashed(data):
    return None if data is None else hashlib.sha256(data).hexdigest()


def split(entries):
    switched = set().union(*(touched(name) for name in SWITCHES))
    for entry in entries:
        entry["part"] = "a"
        if entry["path"] not in switched:
            yield entry
            continue
        plain = hashed(without_switches(entry["path"]))
        if plain is not None and plain != entry["live"]:
            yield {**entry, "result": plain, "stripped": True}
        yield {"path": entry["path"], "action": "new" if plain is None else "replace", "live": plain or entry["live"], "result": entry["result"], "part": "b"}


def walk(root):
    found = {}
    for base, dirs, files in os.walk(root):
        top = base == root
        dirs[:] = [d for d in dirs if d not in SKIP and not d.startswith("bazel-") and not (top and d in ROOT_SKIP) and not os.path.islink(os.path.join(base, d))]
        for name in files:
            full = os.path.join(base, name)
            if not os.path.islink(full) and not (top and name in ROOT_SKIP):
                found[os.path.relpath(full, root)] = os.stat(full).st_mtime
    return found


def order(entry):
    path, manifest = entry["path"], entry["path"].endswith("Cargo.toml")
    layer = 0 if "/🔨️modules/" in path and "/🛍️products/" not in path else 1 if path.startswith("🧰️framework/") else 2
    stage = 4 if entry["action"] == "delete" else (1 if manifest else 0) if entry["action"] == "new" else (2 if manifest else 3)
    return (stage, layer, path)


def origins(path, overlay, patched):
    found = []
    if path in overlay:
        found.append("l1 (" + overlay[path] + ")")
    if any(path.endswith(end) for end in HAND):
        found.append("hand merge")
    found += patched.get(path, [])
    return ", ".join(found) or "split scripts or lock rewrite"


def freeze(overlay_manifest):
    live, mine = walk(LIVE), walk(L2)
    entries = []
    for path in sorted(set(live) | set(mine)):
        if path.endswith((".orig", ".rej")):
            continue
        if path not in mine:
            if live[path] < CLONED:
                entries.append({"path": path, "action": "delete", "live": digest(LIVE, path), "result": None})
        elif mine[path] > CLONED:
            ours, theirs = digest(LIVE, path), digest(L2, path)
            if ours != theirs:
                entries.append({"path": path, "action": "new" if ours is None else "replace", "live": ours, "result": theirs})
    entries = sorted(split(entries), key=lambda e: (e["part"], order(e)))
    overlay = {e["path"]: e["action"] for e in json.loads(pathlib.Path(overlay_manifest).read_text(encoding="utf-8"))["entries"]}
    patched = collections.defaultdict(list)
    for name in PATCHES:
        for line in (HERE / f"{name}.patch").read_text(encoding="utf-8", errors="replace").split("\n"):
            if line.startswith("+++ "):
                path = line[4:].split("\t")[0]
                path = path.split("/", 1)[-1]
                if name not in patched[path]:
                    patched[path].append(name)
    MANIFEST.write_text(json.dumps({"entries": entries}, ensure_ascii=False, indent=1), encoding="utf-8")
    rows = [f"| {e['part']} | {e['action']} | `{e['path']}` | {origins(e['path'], overlay, patched)} |" for e in entries]
    PROVENANCE.write_text("# 🧾️ l2: every file that differs from live, and where it comes from\n\nPart a lands in any case, part b is the website switches (off by default), on top of a.\n\n| part | action | file | from |\n|---|---|---|---|\n" + "\n".join(rows) + "\n", encoding="utf-8")
    print(collections.Counter(e["action"] for e in entries), "unexplained:", sum("split scripts" in row for row in rows))


def differences(entries):
    for entry in entries:
        if digest(LIVE, entry["path"]) != entry["live"]:
            yield f"live changed: {entry['path']}"
        elif entry["action"] != "delete" and hashed(content(entry)) != entry["result"]:
            yield f"l2 changed: {entry['path']}"


def apply(entries):
    if list(differences(entries)):
        sys.exit("nothing written: run `check`")
    staging = pathlib.Path(tempfile.mkdtemp(prefix="landing-", dir=pathlib.Path(LIVE).parent))
    for index, entry in enumerate(entries):
        if entry["action"] != "delete":
            (staging / str(index)).write_bytes(content(entry))
    for index, entry in enumerate(entries):
        if digest(LIVE, entry["path"]) != entry["live"]:
            sys.exit(f"stopped after {index} files: live changed: {entry['path']} (rest staged in {staging})")
        target = pathlib.Path(LIVE, entry["path"])
        if entry["action"] == "delete":
            target.unlink()
        else:
            target.parent.mkdir(parents=True, exist_ok=True)
            os.replace(staging / str(index), target)
    staging.rmdir()
    print(f"{len(entries)} files landed")


if __name__ == "__main__":
    verb = sys.argv[1] if len(sys.argv) > 1 else "check"
    if verb == "freeze":
        freeze(sys.argv[2])
    else:
        entries = json.loads(MANIFEST.read_text(encoding="utf-8"))["entries"]
        if verb == "apply" and "--apply" in sys.argv:
            sys.exit("apply here would overwrite newer live changes: land with landing-l2-merged-2026-12-24.py")
            apply([e for e in entries if e["part"] == "a"])
            if "--with-website-switches" in sys.argv:
                apply([e for e in entries if e["part"] == "b"])
        else:
            found = list(differences([e for e in entries if e["part"] == "a"]))
            found += [f"l2 changed: {e['path']}" for e in entries if e["part"] == "b" and digest(L2, e["path"]) != e["result"]]
            for line in found:
                print("STOP", line)
            print(collections.Counter(e["part"] for e in entries), f"{len(found)} differences")
            sys.exit(1 if found else 0)
