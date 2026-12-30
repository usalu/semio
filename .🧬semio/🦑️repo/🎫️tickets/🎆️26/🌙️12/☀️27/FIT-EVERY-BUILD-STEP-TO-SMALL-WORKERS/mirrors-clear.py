"""🪞️ Clears the test copies (`~/.local/share/semio/bounded-mirrors/<name>`) that `bounded-stage-test.sh` and `stage-types-7.sh` lay anew at every run. A copy goes only when nothing was laid in it for two hours and no process names or holds it; a file in it whose bytes are neither live's, nor in any stage's tree or base, nor a git object is saved first with its path. Links are never followed. The list of processes comes from a file, because the lock of `no-write-to-live.sh` refuses `ps`: ps -axo command= > <file>; MIRRORS_PS=<file>; MIRRORS_KEEP=<name>[:<name>] stay.
usage: no-write-to-live.sh python3 mirrors-clear.py dry|run [seconds]"""
import collections, glob, hashlib, json, os, shutil, subprocess, sys, time
mode, limit = sys.argv[1], float(sys.argv[2]) if len(sys.argv) > 2 else 100; assert mode in ("dry", "run"); end = time.time() + limit
S = os.path.expanduser("~/.local/share/semio/"); M = S + "bounded-mirrors/"; L = os.path.expanduser("~/Documents/semio/"); R = S + "mirror-rescue-2026-12-30/"
table = open(os.environ["MIRRORS_PS"], errors="replace").read(); assert len(table) > 2000 and time.time() - os.path.getmtime(os.environ["MIRRORS_PS"]) < 180; keep = set(os.environ.get("MIRRORS_KEEP", "types7-tool").split(":"))
held = {line[1:] for line in subprocess.run(["lsof", "-nP", "-w", "-Fn", "-u", str(os.getuid())], capture_output=True, text=True, errors="replace").stdout.split("\n") if line.startswith("n/") and "bounded-mirrors/" in line}
git = subprocess.Popen(["git", "-C", L, "cat-file", "--batch-check"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
def known_to_git(data):
    git.stdin.write(hashlib.sha1(b"blob %d\0" % len(data) + data).hexdigest() + "\n"); git.stdin.flush(); return " blob " in git.stdout.readline()
stages = collections.defaultdict(set)
def in_stage(name, rel, data):
    short = name[7:] if name.startswith("types7-") else name; d = S + short; sha = hashlib.sha256(data).hexdigest()
    for place in (f"{d}/tree/{rel}", f"{d}/base/{sha}"):
        try:
            if open(place, "rb").read() == data: return True
        except OSError: pass
    return False
seen, gone, bytes_, saved = {}, 0, 0, 0
for name in sorted(os.listdir(M), key=lambda n: os.lstat(M + n).st_mtime):
    path = M + name
    if os.path.islink(path) or not os.path.isdir(path): continue
    if time.time() > end: print("time spent, the rest stays for the next run"); break
    if name in keep: print(f"stays {name}: kept by name"); continue
    age = (time.time() - max(os.lstat(path).st_mtime, os.lstat(path).st_birthtime)) / 3600
    if age < 2 or f"bounded-mirrors/{name}" in table or any(f"bounded-mirrors/{name}/" in h for h in held): print(f"stays {name}: {'in use' if age >= 2 else f'{age:.1f} h old'}"); continue
    size = 0; only = []
    for folder, _, files in os.walk(path):
        for f in files:
            p = os.path.join(folder, f)
            if os.path.islink(p): continue
            info = os.lstat(p); size += info.st_blocks * 512; rel = os.path.relpath(p, path); data = open(p, "rb").read(); sha = hashlib.sha256(data).digest()
            if sha in seen: ok = seen[sha]
            else:
                try: ok = open(L + rel, "rb").read() == data
                except OSError: ok = False
                ok = ok or in_stage(name, rel, data) or known_to_git(data); seen[sha] = ok
                if not ok: only.append((rel, data))
    for rel, data in only:
        saved += 1
        if mode == "run":
            to = f"{R}{name}/{rel}"; os.makedirs(os.path.dirname(to), exist_ok=True); open(to, "wb").write(data)
            if open(to, "rb").read() != data: sys.exit("a saved file differs: " + to)
        elif saved <= 12: print("   only here:", rel[-110:])
    bytes_ += size; gone += 1
    if mode == "run": shutil.rmtree(path)
    print(f"{'removed' if mode == 'run' else 'would go'} {name}: {size / 2**20:.0f} MB, {age:.0f} h, {len(only)} files only here")
print(f"{mode}: {gone} copies, {bytes_ / 2**30:.2f} GiB, {saved} files only here")
