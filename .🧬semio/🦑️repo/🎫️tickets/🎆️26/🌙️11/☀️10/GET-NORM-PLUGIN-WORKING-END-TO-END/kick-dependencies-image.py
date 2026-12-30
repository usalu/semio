"""👟️ Guards kick-dependencies-image.ts: no process may use .cache/b/d/m directly before, the image stays mounted, and the file count and a sample of file hashes are identical before and after; stops at the first deviation."""
import hashlib, os, pathlib, shutil, subprocess, sys, time

root = pathlib.Path.cwd()
mount = str(root / ".cache/b/d/m")
image = root / ".cache/b/d/fixed.dmg"
SKIPPED = {".fseventsd", ".Spotlight-V100", ".Trashes", ".TemporaryItems"}


def files():
    found = []
    for directory, names, leaves in os.walk(mount):
        names[:] = [name for name in names if name not in SKIPPED]
        found += [os.path.join(directory, leaf) for leaf in leaves]
    return sorted(found)


def digest(path):
    if os.path.islink(path):
        return "link " + os.readlink(path)
    hashed = hashlib.sha256()
    with open(path, "rb") as source:
        for chunk in iter(lambda: source.read(1 << 20), b""):
            hashed.update(chunk)
    return hashed.hexdigest()


def users():
    opened = subprocess.run(["lsof", "-F", "pc", "+f", "--", mount], capture_output=True, text=True).stdout.split()
    rows = {int(row[0]): (int(row[1]), row[2]) for row in (line.split(None, 2) for line in subprocess.run(["ps", "axo", "pid=,ppid=,command="], capture_output=True, text=True).stdout.splitlines()) if len(row) == 3}
    own, pid = set(), os.getpid()
    while pid in rows:
        own.add(pid)
        pid = rows[pid][0]
    return opened + [f"{pid} {command[-200:]}" for pid, (_, command) in rows.items() if pid not in own and ".cache/b/d/m" in command]


def mounted():
    return os.path.ismount(mount)


def state():
    return f"image holds {os.lstat(image).st_blocks * 512 // 1048576} MB, volume uses {(lambda s: (s.total - s.free) // 1048576)(shutil.disk_usage(mount))} MB, host free {shutil.disk_usage(root).free // 1048576} MB"


if not mounted() or users():
    sys.exit(f"stop: mounted={mounted()} users={users()}")
before = files()
sample = before[::max(1, len(before) // 200)][:200]
hashes = {path: digest(path) for path in sample}
print(time.strftime("%T"), "before:", len(before), "files,", len(sample), "hashed;", state(), flush=True)
if users():
    sys.exit(f"stop: users={users()}")
kick = subprocess.run([sys.argv[1], str(pathlib.Path(__file__).with_suffix(".ts"))], capture_output=True, text=True, timeout=600)
print(time.strftime("%T"), "kick exit", kick.returncode, kick.stdout.strip(), kick.stderr.strip()[-1500:], flush=True)
after = files()
changed = [path for path, value in hashes.items() if not os.path.lexists(path) or digest(path) != value]
print(time.strftime("%T"), "after:", len(after), "files;", state(), "; mounted", mounted())
if kick.returncode or not mounted() or after != before or changed:
    sys.exit(f"stop: deviation, lost={len(set(before) - set(after))} new={len(set(after) - set(before))} changed={changed[:5]}")
print("identical: file list and", len(hashes), "hashes")
