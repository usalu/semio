"""🗒️ Plan list of the stage overlays of this machine: owner stage, last use, holder. Reads markers and side files only, changes nothing. Usage: overlay-plan.py [base]"""
import hashlib, json, os, re, subprocess, sys, time
B = os.path.expanduser(sys.argv[1] if len(sys.argv) > 1 else "~/.l/3f08"); S = os.path.expanduser("~/.local/share/semio"); now = time.time(); names = set(os.listdir(B))
def stat(path):
    try: return os.lstat(path)
    except OSError: return None
def read(path):
    try: return open(path, encoding="utf8", errors="replace").read(4000)
    except OSError: return ""
opened = subprocess.run(["lsof", "-n", "-P", "-Fpn", *[os.path.join(B, n) for n in names if re.match(r"^st-.*\.lock$", n)]], capture_output=True, text=True).stdout
held = {}; pid = None
for line in opened.splitlines():
    if line[0] == "p": pid = line[1:]
    elif line[0] == "n": held.setdefault(os.path.basename(line[1:])[:-5], []).append(pid)
stages = {}
for folder in (e.path for e in os.scandir(S) if e.is_dir()):
    for path in [folder, *(e.path for e in os.scandir(folder) if e.is_dir(follow_symlinks=False))]: stages[hashlib.sha256(os.path.realpath(path).encode()).hexdigest()[:6]] = path
rows = []
for name in sorted(n for n in names if re.match(r"^st-[\w-]+$", n) and os.path.isdir(os.path.join(B, n))):
    path = os.path.join(B, name); marker = read(os.path.join(path, ".land-overlay")); times = {k: s.st_mtime for k, p in (("folder", path), ("marker", path + "/.land-overlay"), ("sync", path + ".sync.json"), ("real", path + ".real"), ("lock", path + ".lock")) if (s := stat(p))}
    stage = stages.get(name[-6:], ""); used = max(times.values())
    rows.append((used, name, os.path.basename(stage.rstrip("/")), marker, held.get(name), ".real" if name + ".real" in names else ""))
rows.sort()
print("| Overlay | last use | age h | stage | stage folder | held by | |"); print("|---|---|---|---|---|---|---|")
for used, name, stage, marker, pids, real in rows: print(f"| {name} | {time.strftime('%d %H:%M', time.localtime(used))} | {(now - used) / 3600:.0f} | {stage or '?'} | {'there' if stage and os.path.isdir(os.path.join(S, stage)) else 'gone or renamed'} | {','.join(pids) if pids else '-'} | {real} |")
print("overlays", len(rows), "older than 72 h:", sum(now - r[0] > 72 * 3600 for r in rows), "older than 24 h:", sum(now - r[0] > 24 * 3600 for r in rows))
