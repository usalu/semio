"""🪦️ Read-only: lists paths where an edit was published and later replaced by exactly the bytes Git HEAD holds, while the live file still has those bytes; `lost` marks an edit based directly on them. Usage: reverted-edits-audit.py <path-fragment>..."""
import json, glob, hashlib, os, subprocess, sys, time
S = "/Volumes/semio-store/v1"
needles = [a.encode() for a in sys.argv[1:]]
versions = {}
for seg in glob.glob(S + "/origins/*/segments/[0-9]*.jsonl"):
    with open(seg, "rb") as f:
        for line in f:
            if any(n in line for n in needles):
                try: e = json.loads(line)
                except ValueError: continue
                if any(n.decode() in e.get("path", "") for n in needles): versions.setdefault(e["path"], []).append(e)
def key(e): a = e["hlc"].split("-", 2); return int(a[0]), int(a[1]), a[2]
rows = []
for path, events in versions.items():
    events.sort(key=key)
    if not os.path.isfile(path): continue
    local = hashlib.sha256(open(path, "rb").read()).hexdigest()
    puts = [e for e in events if e["operation"] == "put"]
    other = [e for e in puts if e["sha256"] != local]
    if not other or not puts or puts[-1]["sha256"] != local: continue
    head = subprocess.run(["git", "show", "HEAD:" + path], capture_output=True, env=dict(os.environ, GIT_OPTIONAL_LOCKS="0"))
    if head.returncode == 0 and hashlib.sha256(head.stdout).hexdigest() == local: rows.append((key(other[-1]), path, other[-1], "lost" if other[-1].get("base") == local else "older"))
for k, path, e, verdict in sorted(rows, key=lambda r: r[0]): print(verdict, time.strftime("%d %H:%M:%S", time.localtime(k[0] / 1000)), k[2], e["sha256"], path)
print(len(versions), "paths with history,", len(rows), "reverted to HEAD")
