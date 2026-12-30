"""📊 One row per worker without counting an image twice: folders from the census rows, images from its image list, our small classes from the categories. Usage: disk-table.py <folder of saved mesh `status` answers>"""
import glob, json, os, sys, time
G = 2 ** 30; H = "/Users/ueli/"
print("| Worker | free | to 24 | compiler image `~/.l/…/x` | images `.cache/b` | rest of `~/.l` | `~/.cache/semio` | rest of `~/.cache` | `~/.local` | `~/Documents` without images | temp folders | logs, small caches | count |"); print("|---" * 13 + "|")
for path in sorted(glob.glob(sys.argv[1] + "/*.json")):
    text = open(path, errors="replace").read(); at = text.find('{"ok"'); name = os.path.basename(path)[:-5]
    if at < 0: print(f"| {name} | no answer |" + " |" * 11); continue
    disk = (json.JSONDecoder().raw_decode(text[at:])[0].get("result") or {}).get("disk") or {}; census = disk.get("census") or {}
    rows = {r["path"]: (r.get("bytes") or 0) / G for r in census.get("rows") or []}; images = {i["path"]: (i.get("bytes") or 0) / G for i in census.get("images") or []}; small = {c["name"]: (c.get("bytes") or 0) / G for c in disk.get("categories") or []}
    compiler = sum(v for p, v in images.items() if p.startswith(H + ".l/") and "/x/" in p); cache = sum(v for p, v in images.items() if p.startswith(H + "Documents/semio/.cache/b/")); lanes = sum(v for p, v in images.items() if p.startswith(H + ".l/")); documents = sum(v for p, v in images.items() if p.startswith(H + "Documents/"))
    home = lambda key: rows.get(H + key); show = lambda v: "?" if v is None else f"{max(v, 0):.1f}"; minus = lambda v, w: None if v is None else v - w; store = next((c["bytes"] / G if c.get("bytes") is not None else None for c in disk.get("categories") or [] if c["name"] == "user-cache"), None)
    temp = sum(v for p, v in rows.items() if p.startswith(("/private/tmp", "/var/folders", "/private/var/folders")))
    free = (disk.get("freeBytes") or 0) / G
    print(f"| {name} | {free:.1f} | {max(0, 24 - free):.1f} | {compiler:.1f} | {cache:.1f} | {show(minus(home('.l'), lanes))} | {show(store)} | {show(minus(home('.cache'), store or 0))} | {show(home('.local'))} | {show(minus(home('Documents'), documents))} | {temp:.1f} | {small.get('worktree-cache', 0) + small.get('run-logs', 0) + small.get('rebuildable-caches', 0) + small.get('build-outputs', 0):.1f} | {'complete' if census.get('complete') else 'incomplete'} {time.strftime('%H:%M', time.localtime((census.get('updatedMs') or 0) / 1000))} |")
