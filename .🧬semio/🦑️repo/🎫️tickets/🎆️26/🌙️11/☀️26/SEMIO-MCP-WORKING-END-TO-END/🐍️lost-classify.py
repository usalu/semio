"""🧮️ Classifies replica lost-store restore candidates by content: `superset` when every disk line also appears in the newer lost copy (restoring loses nothing), `conflict` when disk holds lines the lost copy lacks (needs a merge); prints JSON lines with the disk-only line count."""
import json, subprocess, sys
ROOT = "/Users/ueli/Documents/semio/"
out = subprocess.run([sys.executable, sys.argv[1], sys.argv[2]], capture_output=True, text=True).stdout.splitlines()
for line in out:
    if not line.startswith("would-restore "): continue
    _, d, rel = line.split(" ", 2)
    disk = open(ROOT + rel, encoding="utf-8", errors="replace").read().splitlines()
    lost = set(open(ROOT + ".cache/f/lost/" + d + "/" + rel, encoding="utf-8", errors="replace").read().splitlines())
    only = [l for l in disk if l not in lost and l.strip()]
    print(json.dumps({"kind": "superset" if not only else "conflict", "diskOnly": len(only), "lost": d, "path": rel}, ensure_ascii=False))
