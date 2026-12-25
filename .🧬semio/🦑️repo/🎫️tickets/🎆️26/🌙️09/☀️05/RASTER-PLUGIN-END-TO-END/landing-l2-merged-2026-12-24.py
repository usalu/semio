#!/usr/bin/env python3
"""🛬️ Lands the frozen tree l2 on a live that moved since the clone. `plan <out>` three-way merges every file both sides
changed (base = HEAD), writes the merged bytes below <out> and a manifest; `check <out> [--batch=N]` compares live with that whole plan as it must look
before batch N; `apply` runs the same comparison first, stops on any difference and never merges;
`apply <out> --batch=1|2|3|4 --apply` writes live: 1 new files (no build reads them yet), 2 the lost shell mounts, 3 everything
else of part a, 4 the website switches. `Cargo.lock` files are never copied: `checked <out>` records the live sources
at the moment the tree for the type check is made, and batch 2 stops when one changed since; `locks` prints the commands that regenerate them from live."""
import collections, json, os, pathlib, re, subprocess, sys, tempfile

HERE = pathlib.Path(__file__).resolve().parent
_source = (HERE / "freeze-l2-2026-12-24.py").read_text(encoding="utf-8").split('if __name__ == "__main__":')[0]
exec(_source.replace("pathlib.Path(__file__).resolve().parent", "HERE"))
PLAN = HERE / "landing-l2-merged-2026-12-24.manifest.json"
CHECKED = HERE / "landing-l2-checked-sources.json"
PORTS = ["guest-recovery-port-on-live"]
MOUNTS = None
EDITOR = "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/"
AFTER = ["guest-recovery-after-landing", "image-limits-on-l2-2026-12-24", "law-bare-identity-reexport-on-l2", "transient-notice-withdraws-unavailable"]
FRAME = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/"
LIFECYCLE = FRAME + "🧱️elements/🏛️ShellHost/🚀️plugin-lifecycle/"
KEEP_LIVE = (FRAME + "🧱️elements/🔌️PluginRuntime/🛰️runtime-singletons/🟦️.ts", LIFECYCLE + "🧱️lifecycle-state-and-install/🟦️.ts", LIFECYCLE + "♻️restart-resume/")
RULES = {
    "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🟦️.tsx": ["supersede-gate"],
    "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔶️core/🟦️.tsx": ["supersede-gate"],
    "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🏭️format-bridges/🦀️.rs": ["image-hub"],
    FRAME + "🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts": ["live"],
    FRAME + "🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🪝️window-actions/🧰️window-actions-and-commands/🦀️.rs": ["live"],
    FRAME + "🧱️elements/🛠️ShellHelpers/🎛️command-registry/🟦️.tsx": ["both"],
}
HUNK = re.compile(r"^<<<<<<< l2\n(.*?)^\|\|\|\|\|\|\| base\n(.*?)^=======\n(.*?)^>>>>>>> live\n", re.S | re.M)


def read(path):
    return pathlib.Path(path).read_bytes()


def merge(path, ours):
    """🔀️ Three-way merge of l2's bytes `ours` with live over HEAD; every conflict needs a rule."""
    base = subprocess.run(["git", "-C", LIVE, "show", f"HEAD:{path}"], capture_output=True, check=True).stdout
    with tempfile.TemporaryDirectory() as folder:
        names = [os.path.join(folder, name) for name in ("l2", "base", "live")]
        for name, data in zip(names, (ours, base, read(os.path.join(LIVE, path)))):
            pathlib.Path(name).write_bytes(data)
        done = subprocess.run(["git", "merge-file", "-p", "--diff3", "-L", "l2", "-L", "base", "-L", "live", *names], capture_output=True)
    text, rules = done.stdout.decode("utf-8"), list(RULES.get(path, []))
    if done.returncode > len(rules):
        sys.exit(f"{done.returncode} conflicts, {len(rules)} rules: {path}")

    def resolve(found):
        mine, _, theirs = found.groups()
        rule = rules.pop(0)
        if rule == "supersede-gate":
            if "return { " in theirs:
                return theirs.replace("return { ", "return { supersedeGate: supersedeGateV1(core.sessionRef), ", 1)
            return theirs.replace("const { ", "const { supersedeGate, ", 1)
        if rule == "image-hub":
            return mine.split('#[path = "🧾️losses/🦀️.rs"]')[0]
        if rule == "live":
            return theirs
        return mine + theirs

    text = HUNK.sub(resolve, text)
    if "\n<<<<<<< " in text:
        sys.exit(f"unresolved conflict: {path}")
    return text.encode("utf-8")


def batch(entry):
    return 4 if entry["part"] == "b" else 2 if entry.get("mounts") else 1 if entry["action"] == "new" and not entry["path"].endswith("📋️project.json") else 3


def ported(name, source=lambda path: read(os.path.join(LIVE, path))):
    """🩹️ The files of `source` (live by default) with the patch `name` applied, for a change that is not in l2."""
    with tempfile.TemporaryDirectory() as folder:
        for path in touched(name):
            target = pathlib.Path(folder, path)
            target.parent.mkdir(parents=True, exist_ok=True)
            try:
                target.write_bytes(source(path))
            except FileNotFoundError:
                pass
        subprocess.run(["patch", "-p1", "--no-backup-if-mismatch", "-i", str(HERE / f"{name}.patch")], cwd=folder, check=True, capture_output=True)
        return {path: read(os.path.join(folder, path)) for path in sorted(touched(name))}


def plan(out):
    for part in ("a", "b"):
        shutil.rmtree(os.path.join(out, part), ignore_errors=True)
    frozen = json.loads(MANIFEST.read_text(encoding="utf-8"))["entries"]
    switched = set().union(*(touched(name) for name in SWITCHES))
    paths = {entry["path"] for entry in frozen}
    entries = []
    for path in sorted(paths):
        if path.endswith("Cargo.lock") or path.startswith(KEEP_LIVE):
            continue
        live_path, l2_path = os.path.join(LIVE, path), os.path.join(L2, path)
        live_hash, shared = digest(LIVE, path), os.path.exists(live_path) and os.path.exists(l2_path) and os.stat(live_path).st_mtime > CLONED
        if not os.path.exists(l2_path):
            entries.append({"path": path, "action": "delete", "part": "a", "live": live_hash, "result": None})
            continue
        versions = [("a", without_switches(path) if path in switched else read(l2_path))] + ([("b", read(l2_path))] if path in switched else [])
        before = live_hash
        for part, ours in versions:
            if ours is None:
                continue
            data = merge(path, ours) if shared else ours
            if hashed(data) == before:
                continue
            target = pathlib.Path(out, part, path)
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(data)
            entries.append({"path": path, "action": "new" if before is None else "replace", "part": part, "live": before, "result": hashed(data), "merged": shared})
            before = hashed(data)
    for path, data in (ported(MOUNTS).items() if MOUNTS else ()):
        if any(entry["path"] == path for entry in entries):
            sys.exit(f"{MOUNTS} and l2 both change {path}")
        target = pathlib.Path(out, "a", path)
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(data)
        before = digest(LIVE, path)
        entries.append({"path": path, "action": "new" if before is None else "replace", "part": "a", "live": before, "result": hashed(data), "merged": False, "mounts": True})
    for name in PORTS:
        for path, data in ported(name).items():
            if any(entry["path"] == path for entry in entries):
                sys.exit(f"{name} and l2 both change {path}")
            target = pathlib.Path(out, "a", path)
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(data)
            entries.append({"path": path, "action": "replace", "part": "a", "live": digest(LIVE, path), "result": hashed(data), "merged": False})
    for name in AFTER:
        prepared = {entry["path"]: entry for entry in entries if entry["part"] == "a"}
        patched = ported(name, lambda path: read(os.path.join(out, "a", path) if path in prepared else os.path.join(LIVE, path)))
        before = {path: digest(LIVE, path) for path in patched}
        for path, data in patched.items():
            target = pathlib.Path(out, "a", path)
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(data)
            if path in prepared:
                prepared[path]["result"] = hashed(data)
            else:
                entries.append({"path": path, "action": "new" if before[path] is None else "replace", "part": "a", "live": before[path], "result": hashed(data), "merged": False})
    entries.sort(key=lambda e: (batch(e), order(e)))
    PLAN.write_text(json.dumps({"entries": entries}, ensure_ascii=False, indent=1), encoding="utf-8")
    print("batch", sorted(collections.Counter(batch(e) for e in entries).items()), "merged", sum(e.get("merged", False) for e in entries))


def planned(entries, out):
    """🗺️ The TypeScript sources of the framework as they are after batch 2: live, overlaid with what batches 1 and 2 write."""
    tree = {path: pathlib.Path(LIVE, path) for path in walk(LIVE) if path.startswith("🧰️framework/") and path.endswith((".ts", ".tsx"))}
    for entry in entries:
        if entry["part"] != "a" or not entry["path"].endswith((".ts", ".tsx")):
            continue
        if entry["action"] == "delete":
            tree.pop(entry["path"], None)
        else:
            tree[entry["path"]] = pathlib.Path(out, "a", entry["path"])
    return {path: file.read_text(encoding="utf-8") for path, file in tree.items() if "🧪️tests" not in path.split("/") and not path.endswith(".test.ts")}


def recovery_faults(entries, out):
    """🚑️ After batch 2 exactly one production file mounts `useGuestRecovery` and only its hook hears lost instances."""
    tree = planned(entries, out)
    calls = lambda name: sorted(path for path, text in tree.items() if re.search(rf"(?<!function )\b{name}\(", text))
    mounts, hearers = calls("useGuestRecovery"), calls("onPluginInstancesLost")
    if len(mounts) != 1:
        yield f"{len(mounts)} production files call useGuestRecovery after batch 2, not one: {mounts}"
    if len(hearers) != 1 or not hearers[0].endswith("🚑️guest-recovery/🪝️hook/🟦️.tsx"):
        yield f"onPluginInstancesLost must be heard by the recovery hook alone after batch 2: {hearers}"


def sources(entries):
    """🧾️ The hash of every live file a type check reads, the landing files excepted (the plan compares those itself)."""
    landing = {entry["path"] for entry in entries}
    return {path: digest(LIVE, path) for path in walk(LIVE) if path.endswith((".rs", ".ts", ".tsx", ".mjs", "Cargo.toml", "tsconfig.json", "package.json")) and path not in landing}


def project(path):
    """📦️ The nearest folder above `path` whose `📦️packages` or manifest names what to check again."""
    for folder in pathlib.PurePosixPath(path).parents:
        here = pathlib.Path(LIVE, folder)
        if (here / "📦️packages").is_dir() or any((here / name).is_file() for name in ("Cargo.toml", "package.json", "📋️project.json")):
            return str(folder)
    return "."


def unchecked(entries):
    """🔬️ What changed in live since `checked` recorded the files the type check read."""
    if not CHECKED.exists():
        yield "no type check recorded: copy live, run `checked` at the same moment, type-check live plus merges"
        return
    before, now = json.loads(CHECKED.read_text(encoding="utf-8")), sources(entries)
    changed = sorted(path for path in set(before) | set(now) if before.get(path) != now.get(path))
    for folder, count in sorted(collections.Counter(project(path) for path in changed).items()):
        yield f"type check outdated, repeat it for: {folder} ({count} files changed), then run `checked` again"


def stale(entries, out, landing=1):
    """🔎️ Every difference between live and the whole plan as it must look right before batch `landing`: earlier batches
    landed, this one and later ones untouched (a file of this batch may already hold its result after a stopped run)."""
    expected, resumable = {}, {}
    for entry in entries:
        if entry["action"] != "delete" and digest(out, f"{entry['part']}/{entry['path']}") != entry["result"]:
            yield f"prepared file changed: {entry['path']}"
        if batch(entry) < landing:
            expected[entry["path"]] = entry["result"]
        else:
            expected.setdefault(entry["path"], entry["live"])
            if batch(entry) == landing:
                resumable[entry["path"]] = entry["result"]
    if landing == 3:
        yield from unchecked(entries)
        yield from recovery_faults(entries, out)
        editor = EDITOR + "🦀️.rs"
        prepared = pathlib.Path(out, "a", editor)
        if "mod reserved_import;" in (prepared if prepared.exists() else pathlib.Path(LIVE, editor)).read_text(encoding="utf-8"):
            yield "editor lib-test is over the crate limit: `reserved-import` must be its own crate before batch 3"
    for path, wanted in expected.items():
        found = digest(LIVE, path)
        if found != wanted and not (path in resumable and found == resumable[path]):
            yield f"live changed: {path}"


def land(entries, out, landing):
    found = list(stale(entries, out, landing))
    if found:
        sys.exit("nothing written, plan and check again:\n" + "\n".join(found))
    wanted = [e for e in entries if batch(e) == landing and digest(LIVE, e["path"]) != e["result"]]
    for entry in wanted:
        target = pathlib.Path(LIVE, entry["path"])
        if digest(LIVE, entry["path"]) != entry["live"]:
            sys.exit(f"stopped: live changed: {entry['path']}")
        if entry["action"] == "delete":
            target.unlink()
            continue
        target.parent.mkdir(parents=True, exist_ok=True)
        staged = target.with_name(target.name + ".landing")
        staged.write_bytes(read(os.path.join(out, entry["part"], entry["path"])))
        os.replace(staged, target)
    print(f"batch {landing}: {len(wanted)} files landed")


def locks():
    frozen = json.loads(MANIFEST.read_text(encoding="utf-8"))["entries"]
    for path in sorted({e["path"] for e in frozen if e["path"].endswith("Cargo.lock")}):
        manifest = path[: -len("Cargo.lock")] + "Cargo.toml"
        print(f"SEMIO_OFFLOAD=never repo cargo --store=shared --configuration=prototype --parallelism=1 -- update --workspace --offline --manifest-path '{manifest}'")


if __name__ == "__main__":
    verb = sys.argv[1]
    if verb == "locks":
        locks()
        sys.exit(0)
    out = sys.argv[2]
    if verb == "plan":
        plan(out)
    else:
        entries = json.loads(PLAN.read_text(encoding="utf-8"))["entries"]
        if verb == "checked":
            found = sources(entries)
            CHECKED.write_text(json.dumps(found, ensure_ascii=False), encoding="utf-8")
            print(len(found), "source files recorded")
        elif verb == "apply" and "--apply" in sys.argv:
            land(entries, out, int(next(a for a in sys.argv if a.startswith("--batch=")).split("=")[1]))
        else:
            found = list(stale(entries, out, int(next((a for a in sys.argv if a.startswith("--batch=")), "=1").split("=")[1])))
            print("\n".join(found[:40]))
            print(len(entries), "entries", len(found), "differences")
            sys.exit(1 if found else 0)
