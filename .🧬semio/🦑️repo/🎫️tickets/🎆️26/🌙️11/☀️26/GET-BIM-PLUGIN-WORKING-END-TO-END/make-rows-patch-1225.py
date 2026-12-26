"""🩹️ Writes the patch from the snapshot ccy-rows-base to a working clone of it. usage: python3 -I make-rows-patch-1225.py <clone-name> <patch-file-name> (PATCH_BASE names another base clone)"""
import difflib, filecmp, os, sys
home = os.path.expanduser("~/.frz"); base, work = home + "/" + os.environ.get("PATCH_BASE", "ccy-rows-base"), f"{home}/{sys.argv[1]}"
skip = {"node_modules", "target", "dist", ".git", ".cache", ".nx", ".venv", "__pycache__", "🗑️generated", ".🧬semio"}
def files(root):
    found = set()
    for folder, folders, names in os.walk(root):
        folders[:] = [x for x in folders if x not in skip and not os.path.islink(os.path.join(folder, x))]
        found.update(os.path.relpath(os.path.join(folder, n), root) for n in names if not os.path.islink(os.path.join(folder, n)) and not n.endswith((".orig", ".rej", ".pyc")))
    return found
old, new = files(base), files(work)
out, touched = [], []
for path in sorted(old | new):
    a, b = os.path.join(base, path), os.path.join(work, path)
    if path in old and path in new:
        same_stat = os.path.getsize(a) == os.path.getsize(b) and int(os.path.getmtime(a)) == int(os.path.getmtime(b))
        if same_stat or filecmp.cmp(a, b, shallow=False):
            continue
    read = lambda p: open(p, encoding="utf-8", newline="").read().splitlines(keepends=True) if os.path.isfile(p) else []
    try:
        lines = list(difflib.unified_diff(read(a), read(b), f"a/{path}" if path in old else "/dev/null", f"b/{path}" if path in new else "/dev/null"))
    except UnicodeDecodeError:
        print("binary, not in patch:", path); continue
    if lines:
        touched.append(path)
        out += [x if x.endswith("\n") else x + "\n\\ No newline at end of file\n" for x in lines]
target = os.path.join(os.path.dirname(os.path.abspath(__file__)), sys.argv[2])
open(target, "w", encoding="utf-8", newline="").write("".join(out))
print(len(touched), "files", "framework:", sum(p.startswith("🧰️framework") for p in touched))
