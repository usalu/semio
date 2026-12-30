"""📊 Reads the saved answers of the mesh verb `status` (one file per worker) and prints the disk classes per worker in GiB, the regions the count names and the images. Usage: disk-classes.py <folder>"""
import glob, json, os, sys, time
G = 2 ** 30; rows = {}
for path in sorted(glob.glob(sys.argv[1] + "/*.json")):
    text = open(path, errors="replace").read(); at = text.find('{"ok"')
    if at < 0: print(os.path.basename(path), "no answer"); continue
    answer = json.JSONDecoder().raw_decode(text[at:])[0].get("result") or {}
    disk = answer.get("disk") or {}
    if "categories" not in disk: print(os.path.basename(path), "no count:", {k: disk[k] for k in list(disk)[:4]}); continue
    rows[os.path.basename(path)[:-5]] = answer
names = ["worktree-source", "build-views", "placed-images", "build-images", "retained-births", "user-cache", "user-data", "replica-state", "worktree-cache", "run-logs", "install-generations", "launcher-caches", "entry", "entry-code", "rebuildable-caches", "build-outputs"]
print("| Worker | free | " + " | ".join(names) + " | count |"); print("|---" * (len(names) + 3) + "|")
for name, answer in rows.items():
    disk = answer["disk"]; by = {row["name"]: row for row in disk["categories"]}; census = disk.get("census") or {}
    cells = [f"{by[n]['bytes'] / G:.1f}" + ("+" if by[n].get("partial") else "") if by.get(n, {}).get("bytes") is not None else "?" for n in names]
    print(f"| {name} | {disk['freeBytes'] / G:.1f} | " + " | ".join(cells) + f" | {'complete' if census.get('complete') else 'incomplete'} {time.strftime('%H:%M', time.localtime((census.get('updatedMs') or 0) / 1000))} |")
if len(sys.argv) > 2:
    for name, answer in rows.items():
        census = answer["disk"].get("census") or {}; print("==", name, [k for k in census])
        for key in ("regions", "largest", "top", "images"):
            for row in (census.get(key) or [])[:14]: print("  ", key, f"{(row.get('bytes') or 0) / G:.1f}", str(row.get("path") or row.get("id"))[:110], {k: v for k, v in row.items() if k not in ("bytes", "path", "id")})
