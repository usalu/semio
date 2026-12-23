"""🧊️ Brings the files the web engines need in the frozen copy to the fixed commit; keeps our own files and everything compiled into the CAD component.
Usage: python3 -I freeze-web-engines.py <ticket folder> <closures.json> <copy> [--write]"""
import collections, json, os, subprocess, sys

ticket, closures, copy = sys.argv[1:4]
write = "--write" in sys.argv
engines = ("node graph", "spatial session", "flow")
guard = set(json.load(open(os.path.expanduser("~/.cache/semio-cad-ours/index.json"))))
path = lambda row: row if isinstance(row, str) else row.get("path", "")
ours = {path(row) for name in ("consistent-stage.json", "web-stage.json") for row in json.load(open(f"{ticket}/{name}"))["ours"]} - {""}
mine = lambda p: p in guard or any(p == o or p.startswith(o.rstrip("/") + "/") for o in ours) or "/🧊️3d/" in p or "🗄️stdio/" in p
rows = {p: h for name in engines for h, p in json.load(open(closures))[name]}
kept = [p for p in rows if mine(p)]
chosen = {p: h for p, h in rows.items() if not mine(p)}
print("needed", len(rows), "ours, kept", len(kept), "to set back", len(chosen))
for p in kept:
    print("   kept", p[-105:])
for name, count in collections.Counter("/".join(p.split("/")[1:6]) for p in chosen).most_common(14):
    print("  ", count, name)
if write:
    for p, h in chosen.items():
        data = subprocess.run(["git", "--no-optional-locks", "cat-file", "blob", h], capture_output=True, check=True).stdout
        target = f"{copy}/{p}"
        with open(target + ".tmp-freeze", "wb") as file:
            file.write(data)
        os.replace(target + ".tmp-freeze", target)
    record = f"{ticket}/frozen-for-browser.json"
    merged = sorted(set(json.load(open(record))) | set(chosen))
    json.dump(merged, open(record, "w"), ensure_ascii=False, indent=1)
    print("written", len(chosen))
