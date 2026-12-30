"""🧹️ The entries of the type check cache whose checkout folder is gone (read only): typecheck-cache-orphans.py <minimum hours since the last write> [list file]
An entry names its folder in the `extends` of its generated configurations; it counts as an orphan only when it names at least one folder and none of them exists."""
import json, os, re, sys, time
base, hours = os.path.expanduser("~/Library/Caches/semio/typecheck"), float(sys.argv[1])
now, groups, roots, orphans = time.time(), {}, {}, []
def root_of(path):
    i = path.find("/🧰️framework/")
    for mark in ("/🧰️framework/", "/✏️s/", "/🌎️hub/", "/🎓️teaching/", "/node_modules/", "/.🧬semio/"):
        k = path.find(mark)
        if k > 0 and (i < 0 or k < i): i = k
    return path[:i] if i > 0 else os.path.dirname(path)
for entry in os.scandir(base):
    if not entry.is_dir(follow_symlinks=False): continue
    size = written = files = 0; named = set(); unread = 0
    for file in os.scandir(entry.path):
        s = file.stat(follow_symlinks=False); files += 1; size += s.st_blocks * 512; written = max(written, s.st_mtime)
        if file.name.endswith(".tsconfig.json"):
            try:
                e = json.load(open(file.path, encoding="utf8")).get("extends")
                for x in ([e] if isinstance(e, str) else e or []):
                    if x.startswith("/"): named.add(root_of(x))
            except Exception: unread += 1
    young = (now - written) / 3600 < hours
    kind = "names no folder" if not named else "folder exists" if any(os.path.exists(r) for r in named) else "folder gone"
    if unread: kind += ", one file unreadable"
    key = (kind, "young" if young else "old"); g = groups.setdefault(key, [0, 0, 0]); g[0] += 1; g[1] += size; g[2] += files
    if kind == "folder gone" and not young: orphans.append((entry.name, size, files, written, sorted(named)))
for k, (n, b, f) in sorted(groups.items()): print(k, n, "entries", round(b / 2**20), "MiB", f, "files")
orphans.sort(key=lambda r: -r[1])
for o in orphans[:6]: print(o[0], round(o[1] / 2**20), "MiB", time.strftime("%d.%m. %H:%M", time.localtime(o[3])), o[4][:2])
if len(sys.argv) > 2: open(sys.argv[2], "w", encoding="utf8").write("".join(f"{n}\t{s}\t{f}\t{time.strftime('%Y-%m-%dT%H:%M', time.localtime(w))}\t{' '.join(r)}\n" for n, s, f, w, r in orphans))
