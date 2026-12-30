#!/usr/bin/env python3
"""🎭️ Rehearses the landing of every prepared patch on private APFS clones; the live tree is only read.

`python3 -I rehearse.py` (= `all`) rebuilds both copies and applies. `copy` only rebuilds `base` and `all`; `apply` re-clones `all` from `base` and applies; `report` prints the last result.
`REHEARSAL_LAST=22` stops at that step of the order. `--work <folder>` moves the working area (must stay inside a Claude scratchpad folder).
"""
import ctypes, hashlib, json, os, re, shutil, stat, subprocess, sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
TICKET = HERE.parent
LIVE = next(folder for folder in TICKET.parents if (folder / "package.json").is_file() and (folder / "🧰️framework").is_dir())
WORK = Path("/private/tmp/claude-501/s/646697236898/scratchpad/rehearsal")
TREES = ["🧰️framework", "✏️s", "🌎️hub", "🧪️tests", ".config", ".repo", ".storybook", ".cargo", ".devcontainer", ".github"]
SKIP = {".git", ".cache", ".nx", ".venv", "target", "🗑️generated"}


def landing_order():
    """🛬️ The order `land.py` lands, up to step `REHEARSAL_LAST` (all of it by default)."""
    text = (HERE / "land.py").read_text(encoding="utf-8")
    names = re.findall(r'"([^"]+)"', text[text.index("ORDER = [") : text.index("]", text.index("ORDER = ["))])
    return names[: int(os.environ.get("REHEARSAL_LAST", len(names)))]


ORDER = landing_order()
CHECK_ONLY = ["FORWARDED-EDITS/interface-batch.patch"]


def landed():
    """✅️ The steps `land.py` has already landed, with the files each landing changed."""
    record = HERE / "landed.json"
    entries = json.loads(record.read_text(encoding="utf-8")) if record.is_file() else []
    return [(step, list(entry["after"])) for entry in entries for step in entry["steps"]]


def inside(path, root):
    path, root = os.path.realpath(path), os.path.realpath(root)
    return path == root or path.startswith(root + os.sep)


def guard(path):
    """🚧️ Refuses every write that does not resolve inside the working area."""
    parent = os.path.dirname(os.path.abspath(path))
    if not inside(parent, WORK):
        sys.exit(f"refusing to write outside the working area: {path}")
    return path


def writable(root):
    """✍️ Adds the owner's write bit to the real folders of a copy; links are never followed."""
    for folder, _, _ in os.walk(guard(str(root))):
        if os.path.islink(folder) or not inside(folder, WORK):
            sys.exit(f"refusing to chmod {folder}")
        mode = stat.S_IMODE(os.lstat(folder).st_mode)
        if not mode & stat.S_IWUSR:
            os.chmod(folder, mode | stat.S_IWUSR)


def remove(path):
    if os.path.islink(path) or os.path.isfile(path):
        os.unlink(guard(path))
    elif os.path.isdir(path):
        writable(path)
        shutil.rmtree(guard(str(path)))


def clone(source, target):
    libc = ctypes.CDLL(None, use_errno=True)
    guard(target)
    if libc.clonefile(os.fsencode(str(source)), os.fsencode(str(target)), 1) != 0:
        raise OSError(ctypes.get_errno(), f"clonefile {source} -> {target}")


def free():
    stats = os.statvfs(WORK)
    return stats.f_bavail * stats.f_frsize / 2**30


def links(root):
    for folder, directories, names in os.walk(root):
        for name in directories + names:
            path = os.path.join(folder, name)
            if os.path.islink(path):
                yield path


def copy_modules(source, target):
    """📦️ Clones a dependency folder as a REAL directory of the copy; the shared cache behind the live link is only read."""
    if os.path.lexists(target):
        if not os.path.islink(target):
            sys.exit(f"{target} is not the expected link")
        os.unlink(guard(target))
    subprocess.run(["cp", "-c", "-R", "-p", str(source) + "/", str(guard(target))], check=True)
    if os.path.islink(target) or not os.path.isdir(target):
        sys.exit(f"{target} is not a real directory")
    writable(target)


def materialize(root):
    """🗂️ Replaces every `node_modules` link of the copy by a real clone; answers (copy folder, original folder) pairs."""
    mounts = [(os.path.join(root, "node_modules"), os.path.realpath(LIVE / "node_modules"))]
    copy_modules(mounts[0][1], mounts[0][0])
    pending = [path for path in links(root) if os.path.basename(path) == "node_modules" and not path.startswith(mounts[0][0] + os.sep)]
    for path in pending:
        live = os.path.join(str(LIVE), os.path.relpath(path, root))
        source = os.path.realpath(live)
        if not os.path.isdir(source):
            os.unlink(guard(path))
            continue
        copy_modules(source, path)
        mounts.append((path, source))
    return mounts


def relink(root, mounts):
    """🔗️ Makes every link of the copy relative and local; answers the count and the links that had to be dropped."""
    live = str(LIVE)
    sources = sorted([(source, copy) for copy, source in mounts] + [(live, root)], key=lambda pair: -len(pair[0]))
    origins = sorted(mounts + [(root, live)], key=lambda pair: -len(pair[0]))
    under = lambda path, folder: path == folder or path.startswith(folder + os.sep)
    dropped, rewritten = [], 0
    for link in list(links(root)):
        copy, original = next(pair for pair in origins if under(link, pair[0]))
        target = os.path.normpath(os.path.join(os.path.dirname(original + link[len(copy):]), os.readlink(link)))
        wanted = next((to + target[len(source):] for source, to in sources if under(target, source)), None)
        if os.path.dirname(os.path.abspath(link)) != os.path.realpath(os.path.dirname(link)):
            sys.exit(f"link below a link: {link}")
        os.unlink(guard(link))
        if wanted is None:
            dropped.append((os.path.relpath(link, root), target))
            continue
        os.symlink(os.path.relpath(wanted, os.path.dirname(link)), link)
        rewritten += 1
    return rewritten, dropped


def verify(root):
    """🔎️ No link of a copy may resolve outside it."""
    leaking = [(path, os.path.realpath(path)) for path in links(str(root)) if not inside(path, root)]
    if leaking:
        sys.exit(f"{len(leaking)} links leave {root}: {leaking[:10]}")
    if os.path.islink(os.path.join(root, "node_modules")):
        sys.exit("node_modules is a link")


def build():
    WORK.mkdir(parents=True, exist_ok=True)
    before = free()
    base, patched = WORK / "base", WORK / "all"
    for folder in (base, patched):
        remove(folder)
    base.mkdir()
    for name in TREES:
        if (LIVE / name).is_dir():
            clone(LIVE / name, base / name)
    for name in sorted(os.listdir(LIVE)):
        if (LIVE / name).is_file() and not (LIVE / name).is_symlink():
            clone(LIVE / name, base / name)
    semio = LIVE / ".🧬semio"
    for folder, directories, names in os.walk(semio):
        directories[:] = [d for d in directories if d not in SKIP and d != "🎫️tickets" and not os.path.islink(os.path.join(folder, d))]
        if len(Path(folder).relative_to(semio).parts) >= 3:
            directories[:] = []
        target = base / Path(folder).relative_to(LIVE)
        target.mkdir(parents=True, exist_ok=True)
        for name in names:
            source = Path(folder) / name
            if source.is_file() and not source.is_symlink() and source.stat().st_size < 5_000_000:
                clone(source, target / name)
    for folder, directories, names in os.walk(base):
        for name in list(directories):
            path = os.path.join(folder, name)
            tickets = name == "🎫️tickets" and Path(folder).name == "🦑️repo" and Path(folder).parent.name == ".🧬semio"
            if name in SKIP or tickets:
                remove(path)
                directories.remove(name)
    mounts = materialize(str(base))
    rewritten, dropped = relink(str(base), mounts)
    verify(base)
    subprocess.run(["cp", "-c", "-R", "-p", str(base), str(guard(patched))], check=True)
    verify(patched)
    (WORK / "copy.json").write_text(json.dumps({"freeBeforeGiB": round(before, 2), "freeAfterGiB": round(free(), 2), "linksRewritten": rewritten, "dependencyFolders": len(mounts), "linksDropped": dropped}, ensure_ascii=False, indent=1))
    print(f"copies built; free {before:.2f} -> {free():.2f} GiB; dependency folders {len(mounts)}; links rewritten {rewritten}; links dropped {len(dropped)}; no link leaves a copy")


def unquote(name):
    return name[1:-1].encode().decode("unicode_escape").encode("latin1").decode() if name.startswith('"') else name


def files(patch):
    found, lines = [], patch.read_text(encoding="utf-8").split("\n")
    for index, line in enumerate(lines[:-1]):
        if line.startswith("--- ") and lines[index + 1].startswith("+++ "):
            old = unquote(line[4:].split("\t")[0].strip())
            new = unquote(lines[index + 1][4:].split("\t")[0].strip())
            kind = "A" if old == "/dev/null" else "D" if new == "/dev/null" else "M"
            found.append((kind, (old if kind == "D" else new)[2:]))
    return found


def chosen(name):
    """🩹️ A corrected copy `LANDING-ALL/<stem>.landing.patch` replaces the owner's patch."""
    corrected = HERE / (Path(name).stem + ".landing.patch")
    return corrected if corrected.is_file() else TICKET / name


def patch(folder, source, dry):
    command = ["patch", "-p1", "-F0", "-f", "--no-backup-if-mismatch", "-d", str(folder)] + (["--dry-run"] if dry else [])
    answer = subprocess.run(command, input=source.read_bytes(), capture_output=True)
    return answer.returncode, (answer.stdout + answer.stderr).decode(errors="replace")


def offsets(folder, source):
    """📐️ Apple `patch` is silent about moved hunks, so `git apply` (outside any repository) reports them."""
    environment = {**os.environ, "GIT_CEILING_DIRECTORIES": str(WORK), "GIT_DIR": "/dev/null"}
    answer = subprocess.run(["git", "apply", "--check", "-v", str(source)], cwd=folder, capture_output=True, text=True, env=environment)
    found, current = [], None
    for line in answer.stderr.split("\n"):
        if line.startswith("Checking patch "):
            current = line[15:].rstrip(".")
        elif "offset" in line or line.startswith("error"):
            found.append(f"{unquote(current or '')}: {line.strip()}")
    return found


def safe(folder, touched):
    for _, name in touched:
        parent = (folder / name).parent
        while not parent.exists():
            parent = parent.parent
        if not inside(parent, folder) or os.path.islink(folder / name):
            sys.exit(f"patched path leaves the copy or is a link: {name}")


def seeded(folder, text):
    """📲️ The files the layout script rewrites, read from its own `edit(...)` calls."""
    prefix = dict(re.findall(r"^([EA])=\s*'([^']*)'", text, re.M))
    base = prefix.get("E", "")
    shell = re.search(r"^A=E\+'([^']*)'", text, re.M)
    roots = {"E": base, "A": base + (shell.group(1) if shell else "")}
    return [roots[root] + rest for root, rest in re.findall(r"^edit\(([EA])\+'([^']*)'", text, re.M)]


def step(folder, number, name):
    source = chosen(name)
    record = {"step": number, "name": name, "used": str(source.relative_to(TICKET)), "files": [], "offsets": [], "status": "applied", "output": ""}
    if not source.is_file():
        record["status"] = "missing"
        return record
    if name.endswith(".py"):
        text = source.read_text(encoding="utf-8")
        guard(folder / "seed")
        record["files"] = [("M", name) for name in seeded(folder, text)]
        safe(folder, record["files"])
        answer = subprocess.run([sys.executable, "-I", str(source)], cwd=folder, capture_output=True, text=True)
        record["status"] = "applied" if answer.returncode == 0 else "failed"
        record["output"] = (answer.stdout + answer.stderr)[-3000:]
        return record
    record["files"] = files(source)
    safe(folder, record["files"])
    record["sha256"] = hashlib.sha256(source.read_bytes()).hexdigest()[:16]
    record["offsets"] = offsets(folder, source)
    code, output = patch(folder, source, True)
    if code:
        record["status"], record["output"] = "failed", output
        return record
    code, output = patch(folder, source, False)
    if code:
        record["status"], record["output"] = "failed", output
    for kind, name in record["files"]:
        if kind == "D" and (folder / name).is_file() and not (folder / name).stat().st_size:
            os.unlink(guard(folder / name))
    return record


def apply():
    base, patched = WORK / "base", WORK / "all"
    if not base.is_dir():
        sys.exit("no copies; run `copy` first")
    remove(patched)
    remove(WORK / "results")
    clone(base, patched)
    verify(patched)
    done = landed()
    seen = dict(done)
    (WORK / "apply-landed.json").write_text(json.dumps([{"step": number, "name": name, "used": "already landed", "files": [("M", path) for path in seen[number]], "offsets": [], "status": "applied", "output": ""} for number, name in enumerate(ORDER, 1) if number in seen], ensure_ascii=False, indent=1))
    records = [step(patched, number, name) for number, name in enumerate(ORDER, 1) if number not in seen]
    scratch = WORK / "check-only"
    remove(scratch)
    scratch.mkdir()
    for name in CHECK_ONLY:
        for _, path in files(chosen(name)):
            target = scratch / path
            if (patched / path).is_file() and not target.exists():
                target.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(patched / path, guard(target))
    records += [{**step(scratch, number, name), "checkOnly": True} for number, name in enumerate(CHECK_ONLY, len(ORDER) + 1)]
    (WORK / "apply.json").write_text(json.dumps(records, ensure_ascii=False, indent=1))
    report()


def report():
    for record in json.loads((WORK / "apply.json").read_text()):
        note = "  (apply check only)" if record["name"] in CHECK_ONLY else ""
        print(f"{record['step']:>2} {record['status']:<8} {record['used']}  files={len(record['files'])} offsets={len(record['offsets'])}{note}")
        for line in record["offsets"]:
            print("      " + line)
        if record["status"] != "applied":
            print(record["output"])


if __name__ == "__main__":
    arguments = sys.argv[1:]
    if "--work" in arguments:
        index = arguments.index("--work")
        WORK = Path(arguments[index + 1]).resolve()
        del arguments[index:index + 2]
    if "scratchpad" not in WORK.parts or inside(WORK, LIVE):
        sys.exit(f"refusing working area {WORK}")
    {"all": lambda: (build(), apply()), "copy": build, "apply": apply, "report": report}[arguments[0] if arguments else "all"]()
