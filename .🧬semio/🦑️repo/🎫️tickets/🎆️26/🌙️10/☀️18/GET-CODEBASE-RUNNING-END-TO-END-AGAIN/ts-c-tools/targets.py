import json, subprocess, sys, collections
files = subprocess.run(["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard", "--", "*project.json"], capture_output=True).stdout.decode().split("\0")
rows = []
for f in files:
    if not f or not f.endswith("project.json") or "node_modules" in f: continue
    try: d = json.load(open(f))
    except Exception: continue
    t = d.get("targets", {})
    rows.append((d.get("name"), f, "typecheck" in t, "test" in t, t.get("typecheck", {}).get("executor") or t.get("typecheck", {}).get("command") or ""))
sel = [r for r in rows if r[2] or r[3]]
print(len(rows), "projects;", len(sel), "with typecheck/test")
for r in sorted(sel): print(r[0], "typecheck" if r[2] else "-", "test" if r[3] else "-", r[1][-90:])
