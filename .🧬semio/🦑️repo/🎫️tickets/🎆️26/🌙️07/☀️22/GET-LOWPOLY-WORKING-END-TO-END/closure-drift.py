"""🧭 Compares every source file the compiler reads in the Cargo closure of the lowpoly browser component with the same files on several fleet machines and reports where this machine is alone. Reads only. Usage: closure-drift.py <report.json> <origin> [<origin> ...]"""
import collections, json, os, pathlib, re, subprocess, sys, time
from concurrent.futures import ThreadPoolExecutor
import pip._vendor.tomli as tomllib

ROOT = pathlib.Path(os.environ.get("CLOSURE_ROOT") or pathlib.Path(__file__).resolve().parents[7])
REPO = pathlib.Path(__file__).resolve().parents[7]


ABSENT = []


def call(origin, verb, request):
    for _ in range(4):
        run = subprocess.run(["perl", "-e", "alarm 90; exec @ARGV", "repo", "--language=en", "fleet", "mesh", "call", origin, verb, "--input=-", "--json"], input=json.dumps(request, ensure_ascii=False), capture_output=True, text=True, cwd=REPO)
        try:
            return json.JSONDecoder().raw_decode(run.stdout[run.stdout.index("{"):])[0]["result"]
        except (ValueError, KeyError):
            continue
    raise SystemExit(f"{origin} does not answer {verb}")


def closure():
    manifests, roots = {}, {}

    def read(folder):
        if folder not in manifests:
            manifests[folder] = tomllib.loads((folder / "Cargo.toml").read_text())
        return manifests[folder]

    def workspace(folder):
        if folder not in roots:
            named = read(folder).get("package", {}).get("workspace")
            candidates = [pathlib.Path(os.path.normpath(folder / named))] if named else [folder, *folder.parents]
            roots[folder] = next(base for base in candidates if (base / "Cargo.toml").exists() and "workspace" in read(base))
        return roots[folder]

    start = next(path.parent for path in (ROOT / "🌎️hub/🧩️compositions/💠️lowpoly").rglob("Cargo.toml") if 'name = "semio-hub-lowpoly-component"' in path.read_text())
    ABSENT.clear()

    def walk(starts, kinds):
        queue, seen = list(starts), set(starts)
        while queue:
            folder = queue.pop()
            tables = [read(folder), *read(folder).get("target", {}).values(), {"dependencies": read(folder).get("workspace", {}).get("dependencies", {})}]
            for name, wanted in [item for table in tables for kind in kinds for item in table.get(kind, {}).items()]:
                base = folder
                if isinstance(wanted, dict) and wanted.get("workspace"):
                    base = workspace(folder)
                    wanted = read(base)["workspace"].get("dependencies", {}).get(name, {})
                if isinstance(wanted, dict) and "path" in wanted:
                    target = pathlib.Path(os.path.normpath(base / wanted["path"]))
                    if not (target / "Cargo.toml").exists():
                        ABSENT.append(str((target / "Cargo.toml").relative_to(ROOT)))
                    elif target not in seen:
                        seen.add(target)
                        queue.append(target)
        return seen

    compiled = walk([start], ("dependencies", "build-dependencies"))
    bases = [ROOT / "🌎️hub", ROOT / "✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly"]
    members = {pathlib.Path(os.path.normpath(folder)) for base in bases for member in read(base)["workspace"].get("members", []) for folder in base.glob(member) if (folder / "Cargo.toml").exists()}
    parsed = walk([*bases, *members], ("dependencies", "build-dependencies", "dev-dependencies"))
    parsed |= {workspace(folder) for folder in parsed | compiled}
    return sorted(compiled), sorted(parsed | compiled)


def sources(crates):
    folders, parsed = crates
    files, absent, queue = {folder / "Cargo.toml" for folder in parsed}, [], []
    for folder in folders:
        files.add(folder / "Cargo.toml")
        manifest = tomllib.loads((folder / "Cargo.toml").read_text())
        for target in (manifest.get("lib", {}).get("path", "src/lib.rs"), manifest.get("package", {}).get("build")):
            if isinstance(target, str):
                queue.append((pathlib.Path(os.path.normpath(folder / target)), folder))
    while queue:
        path, origin = queue.pop()
        if path in files:
            continue
        if not path.exists():
            absent.append((str(path.relative_to(ROOT)), str(origin.relative_to(ROOT))))
            continue
        files.add(path)
        if path.suffix != ".rs":
            continue
        text, stack, pending, test = path.read_text(), [], None, False
        for line in text.splitlines():
            bare = line.strip()
            if bare.startswith("#[cfg(") and re.search(r"\btest\b", bare) and "not(" not in bare:
                test = True
            named = re.match(r'#\[path\s*=\s*"([^"]+)"\]', bare)
            if named:
                pending = named[1]
                bare = bare[named.end():].strip()
            module = re.match(r"(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*([;{])", bare)
            indent = len(line) - len(line.lstrip())
            while stack and bare.startswith("}") and stack[-1][0] >= indent:
                stack.pop()
            if module:
                base = path.parent
                for _, part in stack:
                    base = base / part
                if module[2] == ";" and not test:
                    if pending:
                        queue.append((pathlib.Path(os.path.normpath(base / pending)), path))
                    else:
                        flat, deep = base / f"{module[1]}.rs", base / module[1] / "mod.rs"
                        queue.append((deep if deep.exists() else flat, path))
                elif module[2] == "{" and "}" not in bare:
                    stack.append((indent, pending or module[1]))
            for quoted in re.findall(r'include(?:_str|_bytes)?!\(\s*"([^"]+)"', line):
                if not test:
                    queue.append((pathlib.Path(os.path.normpath(path.parent / quoted)), path))
            if bare and not bare.startswith("#[") and not bare.startswith("//"):
                pending, test = None, test and not (bare.endswith(";") or bare.endswith("}") or bare.endswith("{"))
    ABSENT.extend(path for path, _ in absent)
    for path, origin in absent:
        print("absent:", path, "<-", origin, flush=True)
    return {str(path.relative_to(ROOT)): (path.stat().st_size, path.stat().st_mtime) for path in files}


def remote(origin, folders):
    files, parts = {}, [folders[start:start + 160] for start in range(0, len(folders), 160)]
    with ThreadPoolExecutor(4) as pool:
        for done, answer in enumerate(pool.map(lambda part: call(origin, "listing", {"dirs": part}), parts), 1):
            for row in answer["rows"]:
                for name, kind, size, changed, *_ in row.get("entries", []):
                    if kind == "f":
                        files[f"{row['dir']}/{name}"] = (size, changed / 1000)
            for left in answer.get("rest", []):
                print(origin, "not listed", left, flush=True)
            print(origin, done, "of", len(parts), flush=True)
    return files


if __name__ == "__main__":
    report, origins = pathlib.Path(sys.argv[1]), sys.argv[2:]
    crates = closure()
    mine = sources(crates)
    folders = sorted({path.rsplit("/", 1)[0] for path in mine})
    print(len(crates[0]), "packages,", len(crates[1]), "manifests,", len(mine), "files in", len(folders), "folders", flush=True)
    if not origins:
        raise SystemExit
    with ThreadPoolExecutor(len(origins)) as pool:
        peers = dict(zip(origins, pool.map(lambda origin: remote(origin, folders), origins)))
    rows = []
    for path, here in sorted(mine.items()):
        sizes = {origin: files.get(path) for origin, files in peers.items()}
        size, support = collections.Counter(entry[0] if entry else None for entry in sizes.values()).most_common(1)[0]
        lead = sizes[origins[0]]
        if here[0] != size or (lead and (lead[0] != here[0] or (lead[1] > time.time() - 172800 and abs(lead[1] - here[1]) > 2))):
            rows.append({"path": path, "here": here, "majority": size, "support": support, "peers": sizes})
    report.write_text(json.dumps(rows, ensure_ascii=False, indent=1))
    print(len(rows), "files to compare: another size, or changed on the lead machine within two days")
