"""🔀️ Brings the difference base→theirs into ours file by file: `merge-three-way-2026-12-24.py <base> <theirs> <ours> <report>`; a conflicted file keeps diff3 markers."""
import filecmp, os, shutil, subprocess, sys

SKIP = {"node_modules", "target", "dist", ".cache", ".🧬semio", "🗑️generated", ".git"}


def files(root):
    out = set()
    for folder, folders, names in os.walk(root):
        folders[:] = [name for name in folders if name not in SKIP and not os.path.islink(os.path.join(folder, name))]
        for name in names:
            path = os.path.join(folder, name)
            if not os.path.islink(path) and not name.endswith((".orig", ".rej", ".pyc")):
                out.add(os.path.relpath(path, root))
    return out


def same(a, b):
    return os.path.exists(a) and os.path.exists(b) and filecmp.cmp(a, b, shallow=False)


base, theirs, ours, report = sys.argv[1:]
rows = {"taken": [], "added": [], "deleted": [], "merged": [], "already": [], "conflict": []}
before, after = files(base), files(theirs)
for path in sorted(before | after):
    b, t, o = (os.path.join(root, path) for root in (base, theirs, ours))
    if same(b, t):
        continue
    if path not in after:
        if not os.path.exists(o):
            rows["already"].append(path)
        elif same(o, b):
            os.remove(o)
            rows["deleted"].append(path)
        else:
            rows["conflict"].append(path + "  [deleted by theirs, changed in ours]")
    elif not os.path.exists(o):
        if path in before:
            rows["conflict"].append(path + "  [changed by theirs, absent in ours]")
        else:
            os.makedirs(os.path.dirname(o) or ".", exist_ok=True)
            shutil.copy2(t, o)
            rows["added"].append(path)
    elif same(o, t):
        rows["already"].append(path)
    elif path in before and same(o, b):
        shutil.copy2(t, o)
        rows["taken"].append(path)
    else:
        done = subprocess.run(["diff3", "-m", "-L", "ours", "-L", "base", "-L", "theirs", o, b if path in before else os.devnull, t], capture_output=True)
        if done.returncode > 1:
            rows["conflict"].append(path + "  [diff3 failed]")
            continue
        with open(o, "wb") as out:
            out.write(done.stdout)
        rows["merged" if done.returncode == 0 else "conflict"].append(path)
with open(report, "w") as out:
    for key, paths in rows.items():
        out.write(f"## {key} ({len(paths)})\n\n" + "".join(f"- `{path}`\n" for path in paths) + "\n")
print({key: len(paths) for key, paths in rows.items()})
