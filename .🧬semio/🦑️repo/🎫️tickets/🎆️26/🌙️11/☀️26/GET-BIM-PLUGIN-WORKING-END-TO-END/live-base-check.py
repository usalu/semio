"""🧮️ Is the live tree complete enough to build BIM from it? One command, no cargo, about five minutes, writes only below ~/.frz and T/live-base/.

usage: python3 -I live-base-check.py [--clone]      --clone renews ~/.frz/live-1223 first (about a minute, almost no disk space)

Reports missing Rust files, names, manifests, lock entries, workspace members and TypeScript imports that the sealed state ~/.frz/bim does not
lack as well, each with the change set that first named it and its age. Exit code 0: no gap in production sources."""
import hashlib, importlib.util, json, os, pathlib, re, subprocess, sys, time

HERE = pathlib.Path(__file__).resolve().parent
HOME = pathlib.Path.home() / ".frz"
ROOT, SEALED, HOLD, OUT = HOME / "live-1223", HOME / "bim", HOME / "live-check", HERE / "live-base"
BUN = pathlib.Path.home() / "Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun"
PYTHON = HERE.parents[6] / ".venv/bin/python"
ROOTS = "Cargo.toml:🌎️hub/Cargo.toml:✏️s/Cargo.toml:✏️s/🔌️plugins/🏙️bim/🏭️bridge/Cargo.toml"
LOCKS = ["Cargo.lock", "🌎️hub/Cargo.lock", "✏️s/Cargo.lock", "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/Cargo.lock", "✏️s/🔌️plugins/🏙️bim/🏭️bridge/Cargo.lock"]
TESTS = ("🧪️tests", "🧫️", "/tests/", "-tests.rs", ".test.ts", "🧪️.rs", "🔬️")

if "--clone" in sys.argv:
    subprocess.run([sys.executable, "-I", str(HERE / "live-base-clone.py"), "--replace"], check=True)
HOLD.mkdir(exist_ok=True)
OUT.mkdir(exist_ok=True)
os.environ.update(FROZEN=str(ROOT), SEGCACHE=str(HOLD / "segcache"), FROZEN_ROOTS=ROOTS)
spec = importlib.util.spec_from_file_location("names", HERE / "names.py")
names = sys.modules["names"] = importlib.util.module_from_spec(spec)
spec.loader.exec_module(names)
frozen = names.frozen
from pip._vendor import tomli
begun = time.time()

def note(text):
    print(f"[{time.time() - begun:4.0f} s] {text}", flush=True)

def rust(root):
    files, missing, breaking = frozen.closure(root)
    gone = {os.path.relpath(path, root): os.path.relpath(by, root) if by != "manifest" else "a manifest" for path, by in missing.items()}
    gone = {path: by for path, by in gone.items() if "🤖️generated" not in path and not (path.startswith(".🧬semio") and (frozen.LIVE / path).is_file()) and not (by.endswith("Cargo.toml") and (root / path[len(os.path.dirname(by)) + 1:]).is_file())}
    found = names.check(root, sorted(file for file in files if file.name == "Cargo.toml"), set(), everything=True, say=lambda *_: None)
    return files, gone, found, {os.path.relpath(path, root) for path in breaking}

def typescript(root):
    lines = subprocess.run(["nice", str(BUN), str(HERE / "live-base-imports.ts"), str(root)], capture_output=True, text=True).stdout.splitlines()
    return {tuple(line.split("\t")[1:3]) for line in lines if line.startswith("MISSING")}

def locks(root):
    """Normal and build dependencies between local packages that a lock does not know."""
    held, found = {}, []
    def package(folder):
        folder = pathlib.Path(os.path.normpath(folder))
        if folder not in held:
            file = folder / "Cargo.toml"
            held[folder] = tomli.loads(file.read_text(encoding="utf-8")) if file.is_file() else None
        return held[folder]
    def shared(folder):
        folder = pathlib.Path(os.path.normpath(folder))
        while folder != root.parent:
            document = package(folder)
            if document and "workspace" in document: return folder, document["workspace"]
            folder = folder.parent
        return None, {}
    def needs(folder, document):
        home, common = (pathlib.Path(os.path.normpath(folder / document["package"]["workspace"])), None) if isinstance(document["package"].get("workspace"), str) else shared(folder)
        if common is None: common = (package(home) or {}).get("workspace", {})
        for table in [document.get("dependencies", {}), document.get("build-dependencies", {}), *(row.get("dependencies", {}) for row in document.get("target", {}).values())]:
            for alias, row in table.items():
                row = {"version": row} if isinstance(row, str) else row
                base = folder
                if row.get("workspace"):
                    inherited = common.get("dependencies", {}).get(alias)
                    if inherited is None:
                        found.append(f"{os.path.relpath(folder, root)}: `{alias}` is not a dependency of its workspace")
                        continue
                    row, base = {**({"version": inherited} if isinstance(inherited, str) else inherited), "optional": row.get("optional")}, home
                if not row.get("optional"): yield row.get("package", alias), base / row["path"] if row.get("path") else None
    for lock in LOCKS:
        if not (root / lock).is_file():
            found.append(f"{lock}: absent")
            continue
        entries = {}
        for row in tomli.loads((root / lock).read_text(encoding="utf-8"))["package"]:
            entries.setdefault(row["name"], set()).update(name.split(" ")[0] for name in row.get("dependencies", []))
        top, home = package((root / lock).parent), (root / lock).parent
        folders = [found_ for member in top.get("workspace", {}).get("members", []) for found_ in (home.glob(member) if "*" in member else [home / member])] + ([home] if "package" in top else [])
        seen = set()
        while folders:
            folder = pathlib.Path(os.path.normpath(folders.pop()))
            document = package(folder)
            if folder in seen: continue
            seen.add(folder)
            if not document or "package" not in document:
                found.append(f"{lock}: package folder {os.path.relpath(folder, root)} is absent")
                continue
            name = document["package"]["name"]
            if name not in entries: found.append(f"{lock}: lacks the package {name}")
            for needed, place in needs(folder, document):
                if name in entries and needed not in entries[name]: found.append(f"{lock}: {name} lacks {needed}")
                if place is not None: folders.append(place)
    return found

def rows_of(paths):
    return frozen.history(set(paths))

def when(row):
    return int(row["hlc"].split("-")[0]) / 1000

def origin(row):
    return row["hlc"].split("-", 2)[2]

def trace(path, by, rows):
    """Who first named `path` in `by`, and what that says about the gap."""
    published = rows.get(path, [])
    if published and published[-1]["operation"] == "put": return ("arriving", published[-1])
    leaf = pathlib.Path(path)
    word = (leaf.parent.name if leaf.name in ("🦀️.rs", "🟦️.ts", "🟦️.tsx", "🔣️.json") else leaf.name).encode()
    first = None
    for row in rows.get(by, []):
        data = frozen.blob(row["sha256"]) if row["operation"] == "put" else None
        if data is not None and word in data:
            first = first or row
        elif data is not None:
            first = None
    if published: return ("deleted", published[-1])
    if first is None: return ("local or unknown", None)
    age = (time.time() - when(first)) / 3600
    return ("arriving" if age < 2 else "overdue" if age < 24 else "forgotten", first)

note(f"clone of {(ROOT / '.live-base').read_text().strip()}")
files, gone, unresolved, breaking = rust(ROOT)
note(f"{len(files)} Rust files, {len(gone)} missing, {len(unresolved)} unresolved names")
_, old_gone, old_names, _ = rust(SEALED)
gone = {path: by for path, by in gone.items() if path not in old_gone}
strip = lambda line: re.sub(r":\d+:", ":", line)
known = {strip(line) for line in old_names}
unresolved = [line for line in unresolved if strip(line) not in known and "__semio_dispatch_" not in line]
note(f"new against the sealed state: {len(gone)} missing files, {len(unresolved)} names")
imports = typescript(ROOT) - typescript(SEALED)
note(f"{len({path for path, _ in imports})} TypeScript files are missing")
old_locks = set(locks(SEALED))
lock_gaps = [line for line in locks(ROOT) if line not in old_locks]
members = [line for line in subprocess.run([str(BUN), str(HERE / "membership-check.ts"), str(ROOT)], capture_output=True, text=True, cwd=ROOT).stdout.splitlines() if "finding(s)" not in line]
note(f"{len(lock_gaps)} lock gaps, {len(members)} membership findings")
behind = frozen.queued(ROOT, files)
absent = {**gone, **{path: by for path, by in sorted(imports)}}
rows = rows_of(set(absent) | set(absent.values()) | {line.split(":")[0] for line in unresolved})
note(f"{len(behind)} Rust files are older than their published head")

model = {str(path.relative_to(ROOT)) for path in (os.environ.update(FROZEN_ROOTS="") or frozen.closure(ROOT)[0]) if path.is_relative_to(ROOT)}
test = lambda path, by: any(mark in path or mark in by for mark in TESTS) or path in gone and path not in breaking
table, serious = [], 0
for path, by in sorted(absent.items(), key=lambda row: (test(*row), row)):
    state, row = trace(path, by, rows)
    production = not test(path, by)
    serious += production
    table.append((("production" if production else "test"), "yes" if by in model or by.startswith("✏️s/🔌️plugins/🏙️bim") else "", state, origin(row) if row else "", time.strftime("%d.%m %H:%M", time.localtime(when(row))) if row else "", str((row.get("set") or {}).get("size") or 1) if row else "", path, by))
named = []
for line in unresolved:
    file = line.split(":")[0]
    held = hashlib.sha256((ROOT / file).read_bytes()).hexdigest() if (ROOT / file).is_file() else None
    row = next((row for row in reversed(rows.get(file, [])) if row.get("sha256") == held), None)
    production = not test(file, "")
    serious += production
    named.append((("production" if production else "test"), "yes" if file in model else "", origin(row) if row else "local or unknown", time.strftime("%d.%m %H:%M", time.localtime(when(row))) if row else "", line))
named.sort(key=lambda row: (row[0], row[1] != "yes", row[4]))
ours = [line for line in lock_gaps if line.startswith("✏️s/🔌️plugins/🏙️bim")]
serious += len(lock_gaps) - len(ours) + len(members)

def cell(text):
    return str(text).replace("|", "\\|")

lines = [f"# Live tree of {(ROOT / '.live-base').read_text().strip()}: gaps", "", f"Written by `live-base-check.py`. {serious} gaps outside tests. \"BIM\": the file belongs to the BIM model workspace or plugin.", "", "arriving: published already or named less than 2 hours ago; overdue: less than 24 hours; forgotten: longer.", "", f"## Missing files ({len(table)})", "", "| Kind | BIM | State | Machine | Named since | Files in set | Missing file | Named by |", "| --- | --- | --- | --- | --- | --- | --- | --- |"]
lines += ["| " + " | ".join(map(cell, row)) + " |" for row in table]
lines += ["", f"## Names that do not resolve ({len(named)})", "", "| Kind | BIM | Machine | Version of | Finding |", "| --- | --- | --- | --- | --- |"] + ["| " + " | ".join(map(cell, row)) + " |" for row in named]
lines += ["", f"## Locks ({len(lock_gaps)}, {len(ours)} of them BIM's own, which move with the base) and members ({len(members)})", ""] + [f"- {line}" for line in lock_gaps + members]
lines += ["", f"## Older than the published head ({len(behind)})", "", "| Machine | Published | BIM | File |", "| --- | --- | --- | --- |"]
lines += [f"| {origin(head)} | {time.strftime('%d.%m %H:%M', time.localtime(when(head)))} | {'yes' if path in model else ''} | {cell(path)} |" for path, _, head in sorted(behind, key=lambda row: (when(row[2]), row[0]))]
(OUT / "gaps.md").write_text("\n".join(lines) + "\n")
json.dump({"clone": (ROOT / ".live-base").read_text().strip(), "serious": serious, "files": table, "names": named, "locks": lock_gaps, "members": members, "behind": [(path, origin(head), when(head)) for path, _, head in behind]}, open(OUT / "gaps.json", "w"), ensure_ascii=False, indent=1)
note(f"{len(ours)} entries BIM's own locks need")
note(f"{serious} gaps outside tests; see {OUT / 'gaps.md'}")
sys.exit(1 if serious else 0)
