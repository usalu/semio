"""🧱️ Lays the full source of play's small site into a new folder outside the checkout: the named roots of one stored state of the repository (read with `git archive`, nothing in the repository changes), the frozen Rust source laid over it, then the files of a stage. Every file is compared afterwards with what it came from; where the export only turned the line endings (`.gitattributes`), the stored bytes are put back. Refuses an existing folder and less than 30 GiB of free disk.
Usage, from anywhere: nice -n 19 python3 -I lay-site-source.py <checkout> <commit> <frozen folder> <stage files folder> <new folder>"""
import hashlib, os, shutil, subprocess, sys, tarfile

root, commit, frozen, stage, target = sys.argv[1:]
ROOTS = ("🧰️framework", "✏️s", "🌎️hub", "🏢️semio-tech", ".cargo")
if os.path.exists(target):
    sys.exit(f"{target} exists already")
if shutil.disk_usage(os.path.dirname(target)).free < 30 * 2**30:
    sys.exit("less than 30 GiB free")
git = lambda *words: subprocess.run(["git", "-C", root, *words], capture_output=True, check=True).stdout
tree = {}
for entry in git("ls-tree", "-r", "-z", commit).split(b"\0"):
    if entry:
        facts, path = entry.split(b"\t", 1)
        mode, kind, name = facts.split()
        path = path.decode()
        if kind == b"blob" and ("/" not in path or path.split("/")[0] in ROOTS):
            tree[path] = (mode.decode(), name.decode())
single = [path for path in tree if "/" not in path]
part = target + ".part"
os.makedirs(part)
archive = subprocess.Popen(["git", "-C", root, "archive", "--format=tar", commit, "--", *ROOTS, *single], stdout=subprocess.PIPE)
with tarfile.open(fileobj=archive.stdout, mode="r|") as tar:
    for member in tar:
        tar.extract(member, part, filter="tar") if sys.version_info >= (3, 12) else tar.extract(member, part)
if archive.wait():
    sys.exit("git archive failed")


def files(folder):
    for base, folders, names in os.walk(folder):
        folders[:] = [name for name in folders if name not in ("target", ".git")]
        for name in names:
            yield os.path.relpath(os.path.join(base, name), folder)


laid = {}
for source in (frozen, stage):
    count = 0
    for path in files(source):
        origin, goal = os.path.join(source, path), os.path.join(part, path)
        if os.path.islink(origin):
            continue
        data = open(origin, "rb").read()
        if not os.path.exists(goal) or open(goal, "rb").read() != data:
            os.makedirs(os.path.dirname(goal), exist_ok=True)
            open(goal, "wb").write(data)
            count += 1
        laid[path] = hashlib.sha256(data).hexdigest()
    print(source, count, "files changed or added", flush=True)
wrong = [path for path, digest in laid.items() if hashlib.sha256(open(os.path.join(part, path), "rb").read()).hexdigest() != digest]
for path, (mode, name) in tree.items():
    if path in laid or mode == "120000":
        continue
    goal = os.path.join(part, path)
    data = open(goal, "rb").read() if os.path.exists(goal) else None
    if data is None or hashlib.sha1(b"blob %d\0" % len(data) + data).hexdigest() != name:
        raw = git("cat-file", "blob", name)
        if data is None or data.replace(b"\r\n", b"\n") != raw.replace(b"\r\n", b"\n"):
            wrong.append(path)
        else:
            open(goal, "wb").write(raw)
print(len(tree), "files of the state,", len(laid), "laid over,", len(wrong), "wrong", wrong[:10], flush=True)
if wrong:
    sys.exit(1)
os.rename(part, target)
print("laid", target, flush=True)
