"""📦️ Lists the source files in which ~/.frz/ccy differs from the 1223e sources (and from its published interface in ~/.frz/site-1223e/src) and packs them to ~/.frz/backup-1223/ccy-<time>.tar.gz."""
import filecmp, io, os, tarfile, time
home = os.path.expanduser("~/.frz")
ccx, base, site = home + "/ccy", home + "/bim-1223e", home + "/site-1223e/src"
SKIP = {"node_modules", "target", "dist", ".git", ".cache", ".claude", ".nx", ".venv", "__pycache__", "🗑️generated", ".🧬semio"}
SOURCE = {".rs", ".ts", ".tsx", ".js", ".jsx", ".mjs", ".cjs", ".json", ".toml", ".lock", ".py", ".md", ".wit", ".css", ".html", ".sh", ".ps1", ".yaml", ".yml", ".csv", ".ifc", ".txt", ".svg", ".xml", ".dxf", ".wgsl", ".sql", ".proto", ".idf", ".bcf", ".ids"}
def walk(root):
    found = set()
    for folder, folders, files in os.walk(root):
        folders[:] = [name for name in folders if name not in SKIP and not os.path.islink(os.path.join(folder, name))]
        for name in files:
            path = os.path.join(folder, name)
            if os.path.splitext(name)[1].lower() in SOURCE and not os.path.islink(path) and os.path.getsize(path) <= 8_000_000:
                found.add(os.path.relpath(path, root))
    return found
mine, old, web = walk(ccx), walk(base), walk(site)
differs = lambda other, path: not filecmp.cmp(os.path.join(ccx, path), os.path.join(other, path), shallow=False)
rows = []
for path in sorted(mine):
    if path not in old: rows.append(("added", path))
    elif differs(base, path): rows.append(("changed", path))
    elif path in web and differs(site, path): rows.append(("site-only", path))
rows += [("absent", path) for path in sorted(old - mine)]
stamp = time.strftime("%Y%m%d-%H%M")
os.makedirs(home + "/backup-1223", exist_ok=True)
target = f"{home}/backup-1223/ccy-{stamp}.tar.gz"
listing = "".join(f"{kind}\t{path}\n" for kind, path in rows).encode()
with tarfile.open(target, "x:gz") as archive:
    info = tarfile.TarInfo("ccy-differences.tsv"); info.size = len(listing); info.mtime = int(time.time())
    archive.addfile(info, io.BytesIO(listing))
    for kind, path in rows:
        if kind != "absent": archive.add(os.path.join(ccx, path), arcname=path, recursive=False)
with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "ccy-differences-1224.tsv"), "wb") as out: out.write(listing)
counts = {kind: sum(1 for k, _ in rows if k == kind) for kind in ("added", "changed", "site-only", "absent")}
print(target, os.path.getsize(target), counts)
with tarfile.open(target) as archive: print("members", len(archive.getmembers()))
