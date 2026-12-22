"""🕰️ Read-only: lists every published version of the paths containing one of the given fragments. Usage: published-versions.py <fragment>..."""
import json, glob, os, sys, time, unicodedata
S = "/Volumes/semio-store/v1"
needles = [a.encode() for a in sys.argv[1:]]
rows = {}
for seg in glob.glob(S + "/origins/*/segments/[0-9]*.jsonl"):
    with open(seg, "rb") as f:
        for line in f:
            if any(n in line for n in needles):
                try: e = json.loads(line)
                except ValueError: continue
                if any(n.decode() in e.get("path", "") for n in needles): rows[(e["path"], e["hlc"])] = e
for (path, hlc), e in sorted(rows.items()): print(path[-90:], time.strftime("%d %H:%M:%S", time.localtime(int(hlc.split("-")[0]) / 1000)), hlc[14:], e["operation"], e.get("sha256"), (e.get("base") or "")[:12] if isinstance(e.get("base"), str) else "")
