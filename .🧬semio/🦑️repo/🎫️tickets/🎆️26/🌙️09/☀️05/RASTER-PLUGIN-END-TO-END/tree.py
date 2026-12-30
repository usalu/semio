"""🌳️ A build tree of its own: a copy-on-write clone of the workspace taken once live has been quiet, with a frozen candidate
landed in it and judged against live by the distribution linker and the import audit. `tree.py DEST --candidate NAME` exits 0
when the tree has no problem that live does not also have. Later writes to live cannot disturb the tree. `DEST` must not exist;
`--compare DEST` reuses an existing tree: it lands any `--candidate` given and judges again, so one tree serves every
candidate. Files are APFS clones; `.git`, caches, `node_modules` contents, `target` and ticket folders are left out, and
cloning stops below 10 GB of free space."""
import argparse, ctypes, json, os, pathlib, re, shutil, subprocess, sys, time

TICKET = pathlib.Path(__file__).resolve().parent
LIVE = TICKET.parents[6]
CACHE = LIVE / ".cache"
SKIP = {".git", "target", "dist", "node_modules", ".cache", ".nx", ".venv", ".🧬semio", ".🧪semio", "__pycache__", "🗑️generated"}
FLOOR = 10 * 10**9
CHECKS = ("link-distribution.ts", "raster-browser-source-audit.ts")
libc = ctypes.CDLL(None, use_errno=True)


def quiet(seconds):
    """🤫️ Returns once no workspace source has changed for `seconds`."""
    while True:
        newest = 0.0
        for folder, names, files in os.walk(LIVE):
            names[:] = [name for name in names if name not in SKIP]
            for name in files + names:
                try:
                    newest = max(newest, os.lstat(os.path.join(folder, name)).st_ctime)
                except OSError:
                    pass
        idle = time.time() - newest
        print(time.strftime("%T"), f"live idle {idle:.0f}s", flush=True)
        if idle >= seconds:
            return
        time.sleep(max(20, seconds + 2 - idle))


def relink(source, target, out):
    """🔗️ The same link; one that points at a workspace source points at its copy, one into the cache stays on live."""
    full = os.path.normpath(os.path.join(os.path.dirname(source), os.readlink(source)))
    inside = full == str(LIVE) or full.startswith(str(LIVE) + os.sep)
    cached = full.startswith(str(CACHE) + os.sep)
    os.symlink(str(out) + full[len(str(LIVE)):] if inside and not cached else full, target)


def modules(source, target, out):
    """📦️ A package folder of its own: workspace packages resolve inside the copy, third-party ones stay linked to live."""
    target.mkdir()
    for entry in os.scandir(source):
        if entry.is_symlink():
            relink(entry.path, target / entry.name, out)
        elif entry.name.startswith("@") or entry.name == ".bin":
            modules(entry.path, target / entry.name, out)
        else:
            os.symlink(entry.path, target / entry.name)


def room(folder):
    if shutil.disk_usage(folder).free < FLOOR:
        sys.exit(f"stopped: less than {FLOOR // 10**9} GB free; {folder} is incomplete")


def clone(source, target, out):
    room(out.parent)
    target.mkdir()
    for entry in os.scandir(source):
        if entry.name == "node_modules":
            modules(os.path.realpath(entry.path), target / entry.name, out)
        elif entry.name in SKIP:
            continue
        elif entry.is_symlink():
            relink(entry.path, target / entry.name, out)
        elif entry.is_dir():
            clone(entry.path, target / entry.name, out)
        elif entry.is_file() and libc.clonefile(os.fsencode(entry.path), os.fsencode(target / entry.name), 1) != 0:
            raise OSError(ctypes.get_errno(), entry.path)


def problems(root, check):
    """🔎️ What one check reports for one tree, as a set of lines without the tree's own location."""
    script = root / TICKET.relative_to(LIVE) / "site" / check
    if root != LIVE:
        script.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(TICKET / "site" / check, script)
    run = subprocess.run(["repo", "tools", "exec", "--light", "--language=en", f"--cwd={root}", "bun", "--", str(script)], cwd=LIVE, capture_output=True, text=True, timeout=600)
    body = re.search(r"^\{$.*^\}$", run.stdout, re.M | re.S)
    if not body:
        sys.exit(f"{check} on {root} gave no report:\n{run.stdout[-2000:]}{run.stderr[-2000:]}")
    report = json.loads(body.group(0))
    found = set(report.get("problems", []))
    found |= {f"missing {entry['path']} from {entry['example']}" for entry in report.get("missing", [])}
    found |= {f"syntax {entry['path']}:{entry['line']} {entry['message']}" for entry in report.get("syntax", [])}
    return {line.replace(str(root), "") for line in found}


def judge(tree):
    ours = []
    for check in CHECKS:
        alone, combined = problems(LIVE, check), problems(tree, check)
        print(f"{check}: live {len(alone)}, tree {len(combined)}, only in the tree {len(combined - alone)}")
        ours += sorted(combined - alone)
    for line in ours:
        print("added:", line)
    return not ours


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("dest", type=pathlib.Path)
    parser.add_argument("--candidate", action="append", default=[], help="a frozen candidate to land in the tree, in order")
    parser.add_argument("--quiet", type=int, default=120, help="seconds live must have been still before cloning")
    parser.add_argument("--compare", action="store_true")
    args = parser.parse_args()
    tree = args.dest.resolve()
    if not args.compare:
        if tree.exists():
            sys.exit(f"{tree} exists")
        quiet(args.quiet)
        tree.parent.mkdir(parents=True, exist_ok=True)
        free = shutil.disk_usage(tree.parent).free
        clone(str(LIVE), tree, tree)
        print(time.strftime("%T"), "cloned", tree, f"free space fell by {(free - shutil.disk_usage(tree).free) / 10**9:.1f} GB (all writers)", flush=True)
    for name in args.candidate:
        landed = subprocess.run([sys.executable, "-B", str(TICKET / "land.py"), name, "--root", str(tree), "--write"])
        if landed.returncode:
            sys.exit(f"{name} does not land in the tree; rebase it first")
    sys.exit(0 if judge(tree) else 1)


if __name__ == "__main__":
    main()
