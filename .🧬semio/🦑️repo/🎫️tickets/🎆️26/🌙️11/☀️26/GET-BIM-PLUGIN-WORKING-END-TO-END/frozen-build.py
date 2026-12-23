"""🧊️ Frozen copy of the semio worktree for consistent native builds on one machine; see frozen-build-1222.md."""
import ctypes, hashlib, importlib.util, json, os, pathlib, re, shutil, sys, time

HERE = pathlib.Path(__file__).resolve().parent
LIVE = next(p for p in HERE.parents if (p / ".git").exists())
DEST = pathlib.Path(os.environ.get("FROZEN", str(pathlib.Path.home() / ".frz" / "bim")))
STORE = pathlib.Path(os.environ.get("STORE", "/Volumes/semio-store")) / "v1"
CACHE = pathlib.Path(os.environ.get("SEGCACHE", str(pathlib.Path.home() / ".frz" / "segcache")))
PLUGIN = "✏️s/🔌️plugins/🏙️bim"
MODEL = PLUGIN + "/🗿️artifacts/🏢️model/Cargo.toml"
READY = ".frozen-ready"
EXCLUDED = {"target", ".cache", ".nx", ".git", "🗑️generated"}
TOP_SKIPPED = EXCLUDED | {"node_modules", ".🧬semio", ".venv", ".claude"}
libc = ctypes.CDLL(None, use_errno=True)


def clonefile(source, target):
    if libc.clonefile(os.fsencode(source), os.fsencode(target), 0) != 0:
        raise OSError(ctypes.get_errno(), "clonefile", str(target))


def copy_link(source, target):
    pointed = os.readlink(source)
    if pointed.startswith(str(LIVE) + "/") and not pointed.startswith((str(LIVE) + "/.cache", str(LIVE) + "/node_modules")):
        pointed = str(DEST) + pointed[len(str(LIVE)):]
    os.symlink(pointed, target)


def clone_tree(source, target):
    os.mkdir(target)
    count = 0
    with os.scandir(source) as entries:
        for entry in entries:
            to = os.path.join(target, entry.name)
            if entry.name == "node_modules":
                os.symlink(os.path.realpath(entry.path), to)
            elif entry.is_symlink():
                copy_link(entry.path, to)
            elif entry.is_dir():
                if entry.name not in EXCLUDED:
                    count += clone_tree(entry.path, to)
            elif entry.is_file():
                try:
                    clonefile(entry.path, to)
                    count += 1
                except FileNotFoundError:
                    pass
    return count


def mirror(source, target, depth):
    os.makedirs(target, exist_ok=True)
    with os.scandir(source) as entries:
        for entry in entries:
            to = os.path.join(target, entry.name)
            if depth > 1 and entry.is_dir(follow_symlinks=False):
                mirror(entry.path, to, depth - 1)
            elif (entry.name == "image.json" or entry.name.endswith(".dir")) and entry.is_file():
                clonefile(entry.path, to)
            else:
                os.symlink(entry.path, to)


TOKEN = re.compile(r'//[^\n]*|/\*.*?\*/|b?r(#*)".*?"\1|b?"(?:\\.|[^"\\])*"|b?\'(?:\\[^\']+|[^\'\\])\'|\'[A-Za-z_]\w*|[A-Za-z_$]\w*|\S', re.S)


def literal(token):
    if not token.startswith('"'):
        return None
    return re.sub(r'\\u\{([0-9a-fA-F_]+)\}|\\(.)', lambda m: chr(int(m.group(1).replace("_", ""), 16)) if m.group(1) else m.group(2), token[1:-1])


def rust_references(file, is_root):
    """Yields (kind, path, test_only) for every file a source file names; inline modules and #[path] follow the Rust reference."""
    text = file.read_text(encoding="utf-8", errors="replace")
    tokens = [m.group(0) for m in TOKEN.finditer(text) if not m.group(0).startswith(("//", "/*"))]
    mod_rs = is_root or file.name == "mod.rs" or is_root is None
    own = file.parent if mod_rs else file.parent / file.stem
    stack, depth, pending = [], 0, None
    gated, tests = False, []
    for i, token in enumerate(tokens):
        if token == "#" and tokens[i + 1:i + 7] == ["[", "cfg", "(", "test", ")", "]"]:
            gated = True
        test_only = gated or bool(tests)
        if gated and token == "{":
            tests.append(depth)
            gated = False
        elif gated and token == ";":
            gated = False
        if token == "#" and tokens[i + 1:i + 4] == ["[", "path", "="]:
            pending = literal(tokens[i + 4])
        elif token == "mod" and i + 2 < len(tokens) and re.fullmatch(r"[A-Za-z_]\w*", tokens[i + 1]):
            name, after = tokens[i + 1], tokens[i + 2]
            base = own.joinpath(*(part for part, _ in stack))
            if after == "{":
                stack.append((pending or name, depth))
            elif after == ";":
                if pending:
                    yield "mod", (base if stack else file.parent) / pending, test_only
                else:
                    flat = base / (name + ".rs")
                    yield "mod", flat if flat.is_file() else base / name / "mod.rs", test_only
            pending = None
        elif token == "{":
            depth += 1
        elif token == "}":
            depth -= 1
            if tests and tests[-1] == depth:
                tests.pop()
            if stack and stack[-1][1] == depth:
                stack.pop()
        elif token in ("include", "include_str", "include_bytes") and tokens[i + 1:i + 2] == ["!"]:
            named = literal(tokens[i + 3]) if i + 3 < len(tokens) else None
            if named is not None:
                yield ("include" if token == "include" else "data"), file.parent / named, test_only


def closure(root):
    """Every file the model workspace compiles, and every named file that is not there."""
    files, missing, sources = set(), {}, []
    needed, testing = set(), set()
    manifests, seen = [root / named for named in [MODEL, *filter(None, os.environ.get("FROZEN_ROOTS", "").split(":"))]], set()
    while manifests:
        manifest = pathlib.Path(os.path.normpath(manifests.pop()))
        if manifest in seen:
            continue
        seen.add(manifest)
        if not manifest.is_file():
            missing[manifest] = "manifest"
            continue
        files.add(manifest)
        text = "\n".join(l for l in manifest.read_text(encoding="utf-8").splitlines() if not l.lstrip().startswith("#"))
        for named in re.findall(r'(?<![\w-])(?:path|build)\s*=\s*"([^"]+)"', text):
            target = manifest.parent / named
            if named.endswith(".rs"):
                sources.append((target, True, manifest))
            else:
                manifests.append(target / "Cargo.toml")
        members = re.search(r'^members\s*=\s*\[(.*?)\]', text, re.M | re.S)
        for named in re.findall(r'"([^"]+)"', members.group(1)) if members else []:
            found = list(manifest.parent.glob(named)) if "*" in named else [manifest.parent / named]
            manifests.extend(path / "Cargo.toml" for path in found)
        for default in ("src/lib.rs", "src/main.rs", "build.rs"):
            if "[package]" in text and (manifest.parent / default).is_file():
                sources.append((manifest.parent / default, True, manifest))
        sources.extend((path, True, manifest) for path in manifest.parent.glob("tests/*.rs"))
    walked = set()
    while sources:
        file, is_root, parent = sources.pop()
        file = pathlib.Path(os.path.normpath(file))
        if not file.is_file():
            missing.setdefault(file, str(parent))
            continue
        files.add(file)
        if file in walked or file.suffix != ".rs":
            continue
        walked.add(file)
        for kind, named, test_only in rust_references(file, is_root):
            if test_only or "🧪️tests" in file.parts:
                testing.add(pathlib.Path(os.path.normpath(named)))
            else:
                needed.add(pathlib.Path(os.path.normpath(named)))
            if kind == "data":
                sources.append((named, False, file))
            else:
                sources.append((named, None if named.name == "mod.rs" or kind == "mod" else False, file))
    return files, missing, {path for path in missing if path in needed or path not in testing or path.is_relative_to(root / PLUGIN)}


def history(wanted):
    """Every journal row of the wanted paths, oldest first."""
    CACHE.mkdir(parents=True, exist_ok=True)
    rows = {}
    for segment in sorted((STORE / "origins").glob("*/segments/*.jsonl")):
        held = CACHE / f"{segment.parent.parent.name}-{segment.name}"
        if not held.exists() or held.stat().st_size != segment.stat().st_size:
            held.write_bytes(segment.read_bytes())
        for line in held.read_bytes().splitlines():
            try:
                row = json.loads(line)
            except ValueError:
                continue
            path = row.get("path")
            if path in wanted:
                rows.setdefault(path, []).append(row)
    for found in rows.values():
        found.sort(key=lambda row: row["hlc"])
    return rows


def queued(root, paths):
    """Published heads the copy does not hold yet. A content that no journal row names is a local edit and stays."""
    wanted = {str(path.relative_to(root)) for path in paths if path.is_relative_to(root)}
    pinned = set() if root == LIVE else {path for _, path in overrides()}
    found = []
    for path, rows in sorted(history(wanted - pinned).items()):
        head, known = rows[-1], {value for row in rows for value in (row.get("sha256"), row.get("base")) if value}
        file = root / path
        current = hashlib.sha256(file.read_bytes()).hexdigest() if file.is_file() else None
        want = head.get("sha256") if head["operation"] == "put" else None
        if current != want and (current is None or current in known):
            found.append((path, "absent" if current is None else "old", head))
    return found


def blob(sha):
    """The published content, or None when the store no longer holds it."""
    for candidate in (STORE / "blobs" / sha[:2] / sha, STORE / "blobs" / sha):
        if candidate.is_file():
            data = candidate.read_bytes()
            if hashlib.sha256(data).hexdigest() == sha:
                return data
    return None


def overrides():
    file = HERE / "frozen-build.overrides"
    lines = file.read_text(encoding="utf-8").splitlines() if file.is_file() else []
    return [tuple(line.strip().split(" ", 1)) for line in lines if line.strip() and not line.startswith("#")]


def inside(target):
    """Refuses a write that a link would carry out of the copy."""
    if not os.path.realpath(target.parent).startswith(os.path.realpath(DEST) + os.sep):
        raise SystemExit(f"refused: {target} is not inside the copy")


def override():
    """Writes, into the copy only, the newest published version of each listed file that does not hold its word."""
    listed, failed = {}, []
    for word, path in overrides():
        listed.setdefault(path, []).append(word)
    if not listed:
        return True
    rows = history(set(listed))
    for path, words in listed.items():
        word = ", ".join(words)
        for row in reversed(rows.get(path, [])):
            data = blob(row["sha256"]) if row["operation"] == "put" else None
            if data is not None and not any(w.encode() in data for w in words):
                put(DEST / path, data)
                print(f"  override {time.strftime('%d.%m %H:%M', time.localtime(int(row['hlc'].split('-')[0]) / 1000))} {row['hlc'].split('-', 2)[2]} without {word}: {path}")
                break
        else:
            failed.append(path)
            print(f"  override impossible, no published version without {word}: {path}")
    return not failed


def put(target, data):
    target.parent.mkdir(parents=True, exist_ok=True)
    inside(target)
    temporary = target.with_name(target.name + ".frozen-tmp")
    temporary.write_bytes(data)
    os.replace(temporary, target)


def chosen(path):
    return any(path.startswith(entry) if entry.endswith("/") else path == entry for entry in selected())


def names_broken(root, files, behind):
    """Prints imports of names that are not there (names.py); true when one outside a test folder touches a changed file."""
    spec = importlib.util.spec_from_file_location("names", HERE / "names.py")
    module = sys.modules["names"] = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    since = time.time() - 6 * 3600
    hot = {file for file in files if file.stat().st_mtime > since} | {root / path for path, _, _ in behind}
    found = module.check(root, sorted(f for f in files if f.name == "Cargo.toml"), hot)
    for line in found[:30]:
        print(f"  NAME {line}")
    return any("🧪️tests" not in line.split(":")[0] for line in found)


def check(root, fill=False, allow=False, scoped=False):
    """Scoped: after the copy was made only the selected paths are held against the published heads; the rest is meant to stay as it is."""
    gone = set()
    for round_ in range(1, 9):
        started = time.time()
        files, missing, breaking = closure(root)
        behind = [row for row in queued(root, files | set(missing)) if not scoped or chosen(row[0])]
        print(f"check round {round_}: {len(files)} files compile, {len(missing)} named files are missing ({len(breaking)} of them break a build), {len(behind)} are behind the published head ({time.time() - started:.0f} s)")
        if not (fill and any(path not in gone for path, _, _ in behind)):
            gone.update(path for path, _, head in behind if head["operation"] == "put" and blob(head["sha256"]) is None)
            break
        if root == LIVE:
            raise SystemExit("fill never writes to the live tree")
        for path, _, head in behind:
            if head["operation"] == "put":
                data = blob(head["sha256"])
                if data is None:
                    gone.add(path)
                else:
                    put(root / path, data)
            elif (root / path).is_file():
                (root / path).unlink()
    for path, named_by in list(missing.items())[:30]:
        print(f"  {'MISSING' if path in breaking else 'missing in tests of a dependency'} {os.path.relpath(path, root)}  <- {os.path.relpath(named_by, root) if named_by != 'manifest' else 'a manifest'}")
    for path, state, head in behind[:30]:
        print(f"  {state} {head['operation']} {head['hlc'].split('-', 2)[2]} set={(head.get('set') or {}).get('size')} {path}")
    for path in sorted(gone):
        print(f"  not in the store, the copy keeps the live content: {path}")
    named = names_broken(root, files, behind)
    return allow or not (breaking or [path for path, _, _ in behind if path not in gone] or (root == LIVE and named))


def mark(passed):
    (DEST / READY).unlink(missing_ok=True)
    if passed:
        (DEST / READY).write_text(time.strftime("%F %T\n"))
    print("READY" if passed else "REFUSED: the copy is not consistent; wait and run 'create' again, or see --fill and --allow-queued")
    return 0 if passed else 1


def own_store(dest):
    """.🧬semio links to live, except the folders down to the sealed tool store, which the copy owns."""
    source, target = LIVE / ".🧬semio", dest / ".🧬semio"
    if target.is_symlink():
        target.unlink()
    for name in ("🦑️repo", "⚡️cache", "implementation"):
        target.mkdir(exist_ok=True)
        for child in source.iterdir():
            if child.name != name and not os.path.lexists(target / child.name):
                os.symlink(child, target / child.name)
        source, target = source / name, target / name
    target.mkdir(exist_ok=True)


def create(flags):
    if DEST.exists():
        raise SystemExit(f"{DEST} exists; remove it (rm -rf does not follow its links) or use update")
    DEST.parent.mkdir(parents=True, exist_ok=True)
    free, started, count = shutil.disk_usage(DEST.parent).free, time.time(), 0
    os.mkdir(DEST)
    with os.scandir(LIVE) as entries:
        for entry in entries:
            to = DEST / entry.name
            if entry.name in TOP_SKIPPED:
                continue
            if entry.is_symlink():
                copy_link(entry.path, to)
            elif entry.is_dir():
                count += clone_tree(entry.path, str(to))
            elif entry.is_file():
                clonefile(entry.path, str(to))
                count += 1
    (DEST / ".metadata_never_index").touch()
    os.symlink(os.readlink(LIVE / "node_modules"), DEST / "node_modules")
    own_store(DEST)
    mirror(str(LIVE / ".cache"), str(DEST / ".cache"), 3)
    print(f"cloned {count} files in {time.time() - started:.0f} s; free space changed by {(free - shutil.disk_usage(DEST).free) / 1e9:.2f} GB")
    applied = override()
    return mark(check(DEST, "--fill" in flags, "--allow-queued" in flags) and applied)


def selected():
    lines = (HERE / "frozen-build.files").read_text(encoding="utf-8").splitlines()
    return [line.strip() for line in lines if line.strip() and not line.startswith("#")]


def listing(base):
    found = {}
    for directory, folders, names in os.walk(base):
        folders[:] = [name for name in folders if name not in EXCLUDED and name != "node_modules"]
        for name in names:
            path = os.path.join(directory, name)
            if not os.path.islink(path):
                found[os.path.relpath(path, base)] = os.stat(path)
    return found


def bring(source, target, dry):
    if target.is_file() and source.is_file() and target.read_bytes() == source.read_bytes():
        return 0
    if not source.exists() and not target.exists():
        return 0
    print(f"  {'remove' if not source.exists() else 'copy'} {source.relative_to(LIVE)}")
    if dry:
        return 1
    target.parent.mkdir(parents=True, exist_ok=True)
    inside(target)
    if not source.exists():
        target.unlink()
        return 1
    target.parent.mkdir(parents=True, exist_ok=True)
    temporary = target.with_name(target.name + ".frozen-tmp")
    temporary.unlink(missing_ok=True)
    clonefile(str(source), str(temporary))
    os.replace(temporary, target)
    return 1


def update(flags):
    dry, changed = "--dry-run" in flags, 0
    if not DEST.is_dir():
        raise SystemExit("no frozen copy; run create first")
    for entry in selected():
        source, target = LIVE / entry, DEST / entry
        if entry.endswith("/"):
            if not source.is_dir():
                raise SystemExit(f"selected folder is not in the live tree: {entry}")
            live, held = listing(source), listing(target)
            for name in sorted(set(live) | set(held)):
                a, b = live.get(name), held.get(name)
                if a and b and (a.st_size, a.st_mtime_ns) == (b.st_size, b.st_mtime_ns):
                    continue
                changed += bring(source / name, target / name, dry)
        else:
            changed += bring(source, target, dry)
    print(f"{changed} selected files {'would change' if dry else 'changed'}")
    if dry:
        return 0
    applied = override()
    return mark(check(DEST, "--fill" in flags, "--allow-queued" in flags, "--fill" not in flags) and applied)


if __name__ == "__main__":
    verb, flags = (sys.argv[1] if len(sys.argv) > 1 else ""), sys.argv[2:]
    if verb == "create":
        sys.exit(create(flags))
    elif verb == "update":
        sys.exit(update(flags))
    elif verb == "own-store":
        sys.exit("never the live tree" if DEST.resolve() == LIVE else own_store(DEST))
    elif verb == "check":
        root = LIVE if "--live" in flags else DEST
        applied = root == LIVE or override()
        scoped = root != LIVE and not {"--fill", "--all"} & set(flags)
        passed = check(root, "--fill" in flags, "--allow-queued" in flags, scoped) and applied
        sys.exit((0 if passed else 1) if root == LIVE else mark(passed))
    else:
        sys.exit("usage: frozen-build.py create [--fill|--allow-queued] | update [--dry-run|--fill|--allow-queued] | check [--live|--all|--fill|--allow-queued]")
