#!/bin/sh
# 📮️ site-publish-copy.sh [source] [destination]: copies the assembled site into the publishing checkout and records what it wrote in <destination>/.site-files. Files that an earlier run wrote and the site no longer has are removed; nothing else ever is. .git, README.md, CNAME and a site.json that is already there are left as they are. Reports file count, total size, the largest file and whether every copied file equals its source.
# @see ./site-final.sh
set -eu
from=${1:-$HOME/norms-web/.out/norms/site-final-5}
to=${2:-/Users/ueli/Documents/norms.semio-tech.com}
[ -f "$from/index.html" ] || { echo "no site in $from" >&2; exit 2; }
[ -d "$to" ] || { echo "no destination $to" >&2; exit 2; }
python3 -I - "$from" "$to" <<'PY'
import filecmp, os, shutil, sys
source, target = (os.path.abspath(path) for path in sys.argv[1:])
record = ".site-files"
own = {"README.md", "CNAME", record}
mine = {"site.json"}
def files(root):
    for directory, folders, names in os.walk(root):
        if directory == root and ".git" in folders: folders.remove(".git")
        for name in names: yield os.path.relpath(os.path.join(directory, name), root)
def inside(path):
    parts = path.split(os.sep)
    real = os.path.realpath(os.path.join(target, os.path.dirname(path)))
    return not os.path.isabs(path) and ".." not in parts and parts[0] != ".git" and (real + os.sep).startswith(os.path.realpath(target) + os.sep)
listed = os.path.join(target, record)
earlier = open(listed, encoding="utf-8").read().split("\n") if os.path.isfile(listed) else []
copied = sorted(path for path in files(source) if path not in own and not (path in mine and os.path.exists(os.path.join(target, path))))
present = set(files(source))
stale = [path for path in earlier if path and path not in present and path not in own | mine and inside(path) and os.path.isfile(os.path.join(target, path))]
with open(listed, "w", encoding="utf-8") as out: out.write("\n".join(sorted(set(copied) - mine | (set(earlier) - {""}))) + "\n")
for path in copied:
    os.makedirs(os.path.dirname(os.path.join(target, path)), exist_ok=True)
    shutil.copyfile(os.path.join(source, path), os.path.join(target, path))
if not os.path.exists(os.path.join(target, "CNAME")): shutil.copyfile(os.path.join(source, "CNAME"), os.path.join(target, "CNAME"))
for path in stale:
    os.remove(os.path.join(target, path))
    directory = os.path.dirname(path)
    while directory and not os.listdir(os.path.join(target, directory)):
        os.rmdir(os.path.join(target, directory))
        directory = os.path.dirname(directory)
with open(listed, "w", encoding="utf-8") as out: out.write("\n".join(sorted(path for path in present - own - mine)) + "\n")
differing = [path for path in copied if not filecmp.cmp(os.path.join(source, path), os.path.join(target, path), shallow=False)]
sizes = {path: os.path.getsize(os.path.join(target, path)) for path in files(target)}
largest = max(sizes, key=sizes.get)
print(f"files {len(sizes)}, total {sum(sizes.values())} bytes, largest {largest} {sizes[largest]} bytes")
print(f"copied {len(copied)} files, differing from source: {len(differing)}; removed from an earlier copy: {len(stale)}")
for path in differing[:20]: print(f"  differs: {path}")
others = sorted(set(sizes) - present - own)
print(f"in the destination but not in the site (left as they are): {len(others)}")
for path in others[:20]: print(f"  {path}")
for path in sorted(mine & present - set(copied)): print(f"{path} kept as it is in the destination")
same = open(os.path.join(source, "CNAME")).read().strip() == open(os.path.join(target, "CNAME")).read().strip()
print(f"CNAME kept, {'names the same host' if same else 'NAMES ANOTHER HOST than the site'}")
sys.exit(1 if differing else 0)
PY
