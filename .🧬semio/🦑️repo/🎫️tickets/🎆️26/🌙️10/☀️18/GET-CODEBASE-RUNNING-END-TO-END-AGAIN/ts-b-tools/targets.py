import json, subprocess, sys
files = subprocess.run(["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard", "--", "*project.json"], capture_output=True).stdout.decode().split("\0")
want = set(sys.argv[1:])
for f in files:
    if not f.endswith("project.json") or "node_modules" in f: continue
    try: d = json.load(open(f))
    except Exception: continue
    if d.get("name") in want:
        print(d["name"], f)
        for k, t in d.get("targets", {}).items():
            print("   ", k, t.get("executor") or t.get("command") or "", str(t.get("dependsOn", ""))[:120])
