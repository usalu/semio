#!/bin/sh
# ✂️ Assembles the final build state from its tested sides and names every file that came from another one.
#   Base and TypeScript: the playground copy's working state (~/.rb/pg).
#   Framework, ✏️s and 🌎️hub Rust, Cargo and JSON files: the frozen tested copy (~/.rb/rm).
#   Remodel: the last compiled sources (~/.rb/good). Hub: the files of 🧾️cut-hub-files.txt from the live tree.
#   On top: every 🩹️cut-*.patch of the ticket (memory grant; drop a further patch here for a late fix) and the grant module.
# Usage (repo root): sh <this file> [destination]     destination default ~/.rb/cut; give ~/.rb/pg for the real cut.
# A patch applies in file-name order: make a late one against ~/.rb/pg plus the earlier patches and name it to sort after them.
# After the component build publish the shard worker of the cut: sh <ticket>/🐍️publish-shard-worker.sh
# For ~/.rb/pg the state before is kept in ~/.rb/pg-before-cut and serves as the base of a repeated run.
# After the real cut build with: SEMIO_PLAYGROUND_REFRESH=off SEMIO_PLAYGROUND_COPY="$HOME/.rb/pg" sh <ticket>/🐍️playground-component.sh
ticket="$(cd "$(dirname "$0")" && pwd)"
exec python3 -I - "$ticket" "$PWD" "${1:-$HOME/.rb/cut}" <<'PY'
import ctypes, glob, os, re, shutil, subprocess, sys, time

ticket, live, destination = sys.argv[1], sys.argv[2], os.path.abspath(sys.argv[3])
home = os.path.expanduser("~/.rb")
pg, rm, good = home + "/pg", home + "/rm", home + "/good"
before = home + "/pg-before-cut"
remodel = "✏️s/🔌️plugins/📸️remodel"
grant = "🧰️framework/🔨️modules/⏱️trace/🧮️memory/🎚️grant"
roots = ("Cargo.toml", "Cargo.lock", "rust-toolchain.toml")
skipped = ("node_modules", "target", "🗑️generated", ".cache", "__pycache__")
libc = ctypes.CDLL(None, use_errno=True)
started = time.time()


def fail(message):
    sys.exit("final-cut: " + message)


def files(root, top):
    for directory, names, entries in os.walk(os.path.join(root, top)):
        names[:] = [name for name in names if name not in skipped]
        for name in entries:
            path = os.path.join(directory, name)
            if not os.path.islink(path) and name != ".DS_Store":
                yield os.path.relpath(path, root)


def read(path):
    try:
        with open(path, "rb") as handle:
            return handle.read()
    except FileNotFoundError:
        return None


def same(left, right):
    a, b = read(left), read(right)
    return a is not None and b is not None and a.replace(b"\r\n", b"\n") == b.replace(b"\r\n", b"\n")


def put(source, relative):
    target = os.path.join(destination, relative)
    if same(source, target):
        return False
    os.makedirs(os.path.dirname(target), exist_ok=True)
    if os.path.lexists(target):
        os.remove(target)
    shutil.copyfile(source, target)
    return True


def clone(source, target):
    if os.path.lexists(target):
        shutil.rmtree(target)
    if libc.clonefile(os.fsencode(source), os.fsencode(target), 0) != 0:
        fail(f"clone {source}: {os.strerror(ctypes.get_errno())}")


def relink(root, origin):
    for directory, names, entries in os.walk(root):
        for name in names + entries:
            path = os.path.join(directory, name)
            if os.path.islink(path):
                target = os.readlink(path)
                if target == origin or target.startswith(origin + "/"):
                    os.remove(path)
                    os.symlink(root + target[len(origin):], path)


def compiled(relative):
    name = os.path.basename(relative)
    if name.endswith((".rs", ".toml", ".lock", ".wit")):
        return True
    return name.endswith(".json") and name not in ("package.json", "📋️project.json") and not name.startswith("tsconfig")


for needed in (pg, rm, good + "/" + remodel, ticket + "/🧾️cut-hub-files.txt"):
    if not os.path.exists(needed):
        fail("missing " + needed)
with open(ticket + "/🧾️cut-hub-files.txt", encoding="utf8") as handle:
    hub = [line.strip() for line in handle if line.strip()]
for path in hub:
    if not os.path.isfile(os.path.join(live, path)):
        fail("missing Hub file " + path)
if destination in (live, rm, good, before):
    fail("refusing destination " + destination)

if destination == pg:
    if not os.path.isdir(before):
        clone(pg, before)
    base = before
else:
    base = before if os.path.isdir(before) else pg
    clone(base, destination)
    relink(destination, pg)
if destination == pg:
    for top in ("🧰️framework", "✏️s", "🌎️hub"):
        for path in files(base, top):
            put(os.path.join(base, path), path)

taken = {}
for path in [*files(rm, "🧰️framework"), *files(rm, "✏️s"), *files(rm, "🌎️hub"), *roots]:
    if path.startswith(remodel + "/") or not os.path.isfile(os.path.join(rm, path)):
        continue
    if compiled(path) or not os.path.lexists(os.path.join(base, path)):
        if put(os.path.join(rm, path), path):
            taken[path] = "rm"

subprocess.run(["/usr/bin/rsync", "-a", "--checksum", "--delete", *(f"--exclude={name}" for name in skipped), f"{good}/{remodel}/", f"{destination}/{remodel}/"], check=True)
for path in hub:
    put(os.path.join(live, path), path)
for path in files(live, grant):
    put(os.path.join(live, path), path)

patched = []
for patch in sorted(glob.glob(glob.escape(ticket) + "/🩹️cut-*.patch")):
    command = ["/usr/bin/patch", "-p1", "-s", "-d", destination, "-i", patch]
    applies = lambda extra: subprocess.run(command + extra, capture_output=True).returncode == 0
    if applies(["--dry-run", "-R", "-f"]):
        print("already in the base: " + os.path.basename(patch))
        continue
    if not applies(["--dry-run", "-N", "-f"]):
        fail("patch does not apply: " + os.path.basename(patch))
    subprocess.run(command + ["-N", "-f", "--no-backup-if-mismatch"], check=True)
    with open(patch, encoding="utf8") as handle:
        patched += re.findall(r"^\+\+\+ b/([^\t\n]+)", handle.read(), re.M)

subprocess.run([sys.executable, "-I", ticket + "/🐍️playground-crates.py", destination], cwd=live, check=True)

report = {}


def note(section, path):
    report.setdefault(section, []).append(path)


everything = set()
for root in (destination, base, rm):
    for top in ("🧰️framework", "✏️s", "🌎️hub"):
        everything.update(files(root, top))
    everything.update(path for path in roots if os.path.isfile(os.path.join(root, path)))
contract = re.compile(r"wire|schema|🧬️|🤖️generated|protocol|replication|shard|app-channel|🎠️kernel|🎁️packs")
for path in sorted(everything):
    cut, old, tested = (os.path.join(root, path) for root in (destination, base, rm))
    if read(cut) is None:
        note("left out of the cut although base or rm have it", path)
    elif path.startswith(remodel + "/"):
        if not same(cut, os.path.join(good, path)):
            note("remodel file that is not from good", path)
    elif path in hub:
        if not same(cut, old):
            note("Hub file newer in the live tree than in the base", path)
    elif path in patched or path.startswith(grant + "/"):
        note("changed by a ticket patch or the grant module", path)
    elif compiled(path):
        if read(tested) is None:
            note("Rust, Cargo or JSON file that rm lacks (kept from base or filled)", path)
        elif not same(cut, tested):
            note("Rust, Cargo or JSON file that differs from rm", path)
    else:
        if not same(cut, old) and read(old) is not None:
            note("TypeScript or asset taken from rm over the base", path)
        elif read(tested) is not None and not same(cut, tested):
            note("contract-like TypeScript that differs from the rm side (check against the Rust cut)" if path.endswith((".ts", ".tsx")) and contract.search(path) else "other TypeScript or asset that differs from rm", path)

stamp = os.path.getmtime(good + "/stamp")
for path in files(live, remodel):
    if compiled(path) and os.path.getmtime(os.path.join(live, path)) > stamp and not same(os.path.join(live, path), os.path.join(good, path)):
        note("WARNING: live remodel source newer than good and NOT in the cut (compile it into good first)", path)
for path in files(live, "🌎️hub"):
    if compiled(path) and not path.endswith((".toml", ".lock")) and os.path.getmtime(os.path.join(live, path)) > stamp and not same(os.path.join(live, path), os.path.join(rm, path)):
        note("WARNING: live Hub source newer than good's stamp and NOT in rm (it reaches the cut only through a patch on rm)", path)

out = ticket + "/🗑️generated/final-cut"
os.makedirs(out, exist_ok=True)
name = f"{out}/{os.path.basename(destination)}.txt"
with open(name, "w", encoding="utf8") as handle:
    for section, paths in report.items():
        handle.write(f"## {section} ({len(paths)})\n" + "".join(path + "\n" for path in paths) + "\n")
print(f"cut at {destination} from base {base} in {time.time() - started:.0f} s; {len(taken)} files taken from rm")
for section, paths in report.items():
    print(f"{len(paths):5} {section}")
print("list: " + name)
PY
