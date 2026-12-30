"""📦️ The third shared installation: three patches judged together on a scratch copy of the norm plugin, installed into live in one go and taken back.

`sh shared-install-3.sh --check | --go | --back`. --check writes no file of live; --go writes only while no run can start and adds the shared files to norm-shared-sync.only; --back restores the files --go wrote and that list.
"""
import concurrent.futures, hashlib, json, os, re, shutil, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.getcwd()
NORM = "✏️s/🔌️plugins/📕️norm"
PATCHES = ["rustB-drag-step.patch", "rustB-refusal-note.patch", "rustB-german-law.patch"]
ONLY = os.path.join(HERE, "norm-shared-sync.only")
FROZEN = os.path.expanduser("~/norm-frozen")
CHECKERS = ["rustB-names.py", "rustB-shapes.py", "rustB-visibility.py"]
STORE = os.path.expanduser("~/build-pause/shared-install-3")
STATE, INSTALLED = os.path.join(STORE, "green.json"), os.path.join(STORE, "installed.json")
SKIP = {"node_modules", "target", "🗑️generated", "__pycache__", ".cache"}
# A checker reads the patched files in place of the live ones.
OVERLAY = """import builtins, os, runpy, sys
over, script, *args = sys.argv[1:]
real = builtins.open
def opened(file, mode="r", *rest, **more):
    if isinstance(file, str) and "w" not in mode:
        other = os.path.join(over, os.path.relpath(os.path.abspath(file), os.getcwd()))
        if os.path.isfile(other): file = other
    return real(file, mode, *rest, **more)
builtins.open = opened
sys.argv = [script, *args]
runpy.run_path(script, run_name="__main__")
"""


def refuse(reason):
    """🛑️ Ends with the reason; nothing has been written to live."""
    sys.exit(f"REFUSED: {reason}")


def digest(path):
    """🔏️ The content hash of a file, or None when there is none."""
    return hashlib.sha256(open(path, "rb").read()).hexdigest() if os.path.isfile(path) else None


def shas():
    """🔏️ The hashes of the patches."""
    missing = [p for p in PATCHES if not os.path.isfile(os.path.join(HERE, p))]
    if missing:
        refuse(f"not in the ticket: {', '.join(missing)}")
    return {p: digest(os.path.join(HERE, p)) for p in PATCHES}


def git(where, *args):
    """🔧️ `git apply` in a folder that belongs to no repository."""
    env = {**os.environ, "GIT_CEILING_DIRECTORIES": os.path.dirname(where)}
    return subprocess.run(["git", "-c", "core.quotePath=false", "apply", *args], cwd=where, env=env, capture_output=True, text=True)


def touched():
    """📋️ Every file the patches change."""
    files = set()
    for p in PATCHES:
        listed = git(tempfile.gettempdir(), "--numstat", "-z", os.path.join(HERE, p))
        if listed.returncode:
            refuse(f"{p} cannot be read: {listed.stderr.strip()}")
        files |= {entry.split("\t", 2)[2] for entry in listed.stdout.split("\0") if entry}
    return sorted(files)


def copy(source, target):
    """📄️ One file with its folders."""
    os.makedirs(os.path.dirname(target), exist_ok=True)
    shutil.copy2(source, target)


def patched(where):
    """🩹️ Applies the patches in order to the copy in `where`."""
    for p in PATCHES:
        ran = git(where, "--whitespace=nowarn", os.path.join(HERE, p))
        if ran.returncode:
            refuse(f"{p} does not apply after the ones before it:\n{ran.stderr.strip()}")
        print(f"applies     {p}")


def clone(where):
    """🧬️ A copy of the live norm plugin without links, and of the files outside it that its TypeScript tests import."""
    tests = []
    for d, ds, fs in os.walk(os.path.join(ROOT, NORM)):
        ds[:] = [x for x in ds if x not in SKIP and not os.path.islink(os.path.join(d, x))]
        for f in fs:
            path = os.path.join(d, f)
            if not os.path.islink(path):
                copy(path, os.path.join(where, os.path.relpath(path, ROOT)))
                if f.endswith(".test.ts") or (f == "🟦️.ts" and "🧪️tests" in d):
                    tests.append(path)
    seen = set()
    while tests:
        path = tests.pop()
        if path in seen:
            continue
        seen.add(path)
        for name in re.findall(r"""(?:from|import)\s*\(?\s*["'](\.[^"']+)["']""", open(path, encoding="utf-8").read()):
            found = os.path.normpath(os.path.join(os.path.dirname(path), name))
            if os.path.isfile(found):
                if not found.startswith(os.path.join(ROOT, NORM)):
                    copy(found, os.path.join(where, os.path.relpath(found, ROOT)))
                if found.endswith(".ts"):
                    tests.append(found)


def run(command, cwd, timeout=300, env=None):
    """▶️ The exit code and the output of a command."""
    try:
        ran = subprocess.run(command, cwd=cwd, capture_output=True, text=True, timeout=timeout, env={**os.environ, **(env or {})})
    except subprocess.TimeoutExpired:
        return 124, "timeout"
    return ran.returncode, ran.stdout + ran.stderr


def static(work, over):
    """🔎️ The hits of the name, shape and visibility checks that only the patched files have."""
    wrapper = os.path.join(work, "overlay.py")
    open(wrapper, "w", encoding="utf-8").write(OVERLAY)
    def hits(checker, folder):
        return run([sys.executable, "-I", "-B", wrapper, folder, os.path.join(HERE, checker)], ROOT, 900)[1]
    fresh = []
    for checker in CHECKERS:
        sides = []
        with concurrent.futures.ThreadPoolExecutor(2) as pool:
            outputs = list(pool.map(hits, [checker] * 2, [os.path.join(work, "none"), over]))
        for out in outputs:
            if "Traceback" in out:
                refuse(f"{checker} failed:\n{out[-2000:]}")
            sides.append({re.sub(r":\d+", "", line): line for line in out.splitlines() if "🦀️.rs" in line})
        new = [sides[1][key] for key in sides[1].keys() - sides[0].keys()]
        print(f"{'ok' if not new else 'RED':11} {checker}: {len(sides[0])} hits live, {len(sides[1])} patched, {len(new)} new")
        fresh += new
    return fresh


def twins(work, base, over, files):
    """👯️ Every Python and TypeScript test of the plugin, on the patched copy and, where it fails, on the unpatched one."""
    tests = []
    for d, _, fs in os.walk(os.path.join(over, NORM)):
        for f in fs:
            entry = f == "🐍️.py" and "🧪️tests" in d
            if entry or f.endswith(".test.ts") or (f == "🟦️.ts" and "🧪️tests" in d and os.path.relpath(os.path.join(d, f), over) in files):
                tests.append(os.path.relpath(os.path.join(d, f), over))
    broken, both = [], []
    for test in sorted(tests):
        def judged(side):
            if test.endswith(".py"):
                return run([sys.executable, "-B", os.path.join(side, test)], side)
            return run(["bun", "test", "./" + test], side)
        code, out = judged(over)
        if code == 0:
            continue
        before = judged(base)[0] if os.path.isfile(os.path.join(base, test)) else 0
        (both if before else broken).append((test, out[-1200:]))
    print(f"{'ok' if not broken else 'RED':11} twins: {len(tests)} run, {len(broken)} fail only with the patches, {len(both)} fail with and without them")
    for test, _ in both:
        print(f"            fails in the copy either way, not judged: {test[len(NORM) + 1:]}")
    return broken


def repeats(files):
    """🔁️ The norms whose own files change."""
    return sorted({f.split("/")[4] for f in files if f.startswith(NORM + "/🗿️artifacts/")})


def shared(files):
    """🤝️ The files outside the norm folders, which reach the frozen tree through norm-shared-sync.only, relative to the plugin."""
    return [f[len(NORM) + 1:] for f in files if not f.startswith(NORM + "/🗿️artifacts/")]


def listing():
    """📃️ The lines of the sync list, or None while there is no list and every shared file is synced."""
    return open(ONLY, encoding="utf-8").read().splitlines() if os.path.isfile(ONLY) else None


def foreign(files):
    """👥️ The patched shared files that already differ from the frozen tree; syncing them brings those changes along."""
    return [name for name in shared(files) if digest(os.path.join(NORM, name)) != digest(os.path.join(FROZEN, NORM, name))]


def check():
    """🚦️ Judges the patches together; records the green state."""
    before = shas()
    files = touched()
    os.makedirs(STORE, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="s3-", dir=os.path.join(ROOT, ".cache")) as work:
        base, over = os.path.join(work, "base"), os.path.join(work, "over")
        clone(base)
        shutil.copytree(base, over)
        patched(over)
        hits = static(work, over)
        failed = twins(work, base, over, files)
    for line in hits:
        print("  " + line[:300])
    for test, out in failed:
        print(f"--- {test}\n{out}")
    if hits or failed:
        if os.path.exists(STATE):
            os.remove(STATE)
        refuse("the check is red")
    json.dump(before, open(STATE, "w"))
    print("shared files that differ from the frozen tree already: " + (", ".join(foreign(files)) or "none"))
    print(f"norm folders changed: {', '.join(repeats(files))}")
    print("GREEN")


def starting():
    """⏳️ Why a run could read live now, or None."""
    listed = subprocess.run(["ps", "axo", "command="], capture_output=True, text=True).stdout.splitlines()
    if any(re.search(r"norm-(shared|frozen)-sync\.py", line) for line in listed):
        return "a run is copying live into the frozen tree"
    queues = [m.group(1) for line in listed if (m := re.search(r"norm-queue\.sh (\S+)", line))]
    for queue in queues:
        limit = os.path.join(HERE, queue) if not os.path.isabs(queue) else queue
        text = open(limit + ".limit").read().strip() if os.path.isfile(limit + ".limit") else "2"
        if text != "0":
            return f"the queue can start a run; write 0 into {os.path.basename(limit)}.limit first"
    return None


def write(pairs):
    """✍️ Puts every `(source, target)` in place; a source of None removes the target."""
    for source, target in pairs:
        if source is None:
            os.remove(target)
            continue
        os.makedirs(os.path.dirname(target), exist_ok=True)
        shutil.copy2(source, target + ".installing")
        os.replace(target + ".installing", target)


def go():
    """🚀️ Installs the patches into live: every file is prepared first, then all are written."""
    if not os.path.isfile(STATE) or json.load(open(STATE)) != shas():
        refuse("no green --check of these patches")
    if os.path.isfile(INSTALLED):
        refuse(f"already installed ({INSTALLED}); --back first")
    files = touched()
    stamp = os.path.join(STORE, time.strftime("%Y%m%d%H%M%S"))
    before, after = os.path.join(stamp, "before"), os.path.join(stamp, "after")
    state = {}
    for f in files:
        if os.path.isfile(f):
            copy(f, os.path.join(before, f))
            copy(f, os.path.join(after, f))
    os.makedirs(after, exist_ok=True)
    patched(after)
    for f in files:
        state[f] = [digest(os.path.join(before, f)), digest(os.path.join(after, f))]
    if reason := starting():
        refuse(reason)
    if moved := [f for f in files if digest(f) != state[f][0]]:
        refuse(f"changed while preparing, run --go again: {', '.join(moved)}")
    lines = listing()
    added = [] if lines is None else [name for name in shared(files) if name not in lines]
    json.dump({"stamp": stamp, "files": state, "listed": added}, open(INSTALLED, "w"), ensure_ascii=False)
    write([(os.path.join(after, f) if state[f][1] else None, f) for f in files if state[f][0] != state[f][1]])
    if added:
        open(ONLY, "w", encoding="utf-8").write("".join(line + "\n" for line in lines + added))
    print(f"added to norm-shared-sync.only: {len(added)}")
    print(f"INSTALLED {len(files)} files; before and after in {stamp}")
    print(f"norm folders changed: {', '.join(repeats(files))}")


def back():
    """↩️ Restores the files as they were before --go; refuses when one was edited since."""
    if not os.path.isfile(INSTALLED):
        refuse("nothing is installed")
    record = json.load(open(INSTALLED))
    before = os.path.join(record["stamp"], "before")
    if reason := starting():
        refuse(reason)
    if edited := [f for f, (old, new) in record["files"].items() if digest(f) not in (old, new)]:
        refuse("edited since --go, take these back by hand:\n  " + "\n  ".join(edited))
    write([(os.path.join(before, f) if old else None, f) for f, (old, new) in record["files"].items() if digest(f) != old])
    if (lines := listing()) is not None and record["listed"]:
        open(ONLY, "w", encoding="utf-8").write("".join(line + "\n" for line in lines if line not in record["listed"]))
    os.remove(INSTALLED)
    print(f"RESTORED {len(record['files'])} files")


actions = {"--check": check, "--go": go, "--back": back}
if len(sys.argv) != 2 or sys.argv[1] not in actions:
    sys.exit(__doc__)
actions[sys.argv[1]]()
