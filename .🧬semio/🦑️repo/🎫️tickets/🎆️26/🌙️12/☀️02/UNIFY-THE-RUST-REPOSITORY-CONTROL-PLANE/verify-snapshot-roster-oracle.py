"""Independent physical filesystem roster of a checkout generation."""
import json, os, sys
from pathlib import Path

rows=json.loads(Path(sys.argv[1]).read_text())
def roster(root, snapshot=False):
    found=[]
    for base, dirs, files in os.walk(root, followlinks=False):
        dirs.sort(); files.sort()
        for name in dirs: found.append((Path(base)/name).relative_to(root).as_posix()+"/")
        for name in files:
            path=(Path(base)/name).relative_to(root).as_posix()
            if snapshot and path in (".snapshot.json", ".snapshot.rows"): continue
            found.append(path)
    return sorted(found)
for row in rows:
    source=roster(row["workspace"])
    snapshot=roster(row["snapshot"],True) if "snapshot" in row else None
    print(json.dumps({"name":row["name"],"source":source,"snapshot":snapshot,"equal":source==snapshot if snapshot is not None else False,"error":row.get("error"),"attempts":row.get("attempts")},ensure_ascii=False))
