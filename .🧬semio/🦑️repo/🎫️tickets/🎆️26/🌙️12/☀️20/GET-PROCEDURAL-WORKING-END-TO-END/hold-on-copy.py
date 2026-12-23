"""⏸️ Holds a half-delivered batch of another machine in a capture only, never in the live tree: every file of the whole live tree that arrived within a second of one of the given times and differs in the capture from the last complete capture gets that version there.

Usage: python3 hold-on-copy.py <capture> <last complete capture> <HH:MM:SS> …
"""
import os, sys, time

root = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), *[".."] * 7))
copy, good = sys.argv[1], sys.argv[2]
seconds = [time.mktime(time.strptime(time.strftime("%Y-%m-%d ") + each, "%Y-%m-%d %H:%M:%S")) for each in sys.argv[3:]]


def text(path):
    try:
        with open(path, "rb") as source:
            return source.read()
    except OSError:
        return None


held = []
for directory, names, files in os.walk(root):
    names[:] = [name for name in names if name not in ("node_modules", ".git", ".cache", "target", "🗑️generated")]
    for name in files:
        live = os.path.join(directory, name)
        if os.path.islink(live) or not any(abs(int(os.stat(live).st_mtime) - int(second)) <= 1 for second in seconds):
            continue
        relative = os.path.relpath(live, root)
        mine, complete = os.path.join(copy, relative), os.path.join(good, relative)
        before = text(complete)
        if not os.path.exists(mine) or text(mine) == before:
            continue
        if before is None:
            os.remove(mine)
        else:
            with open(mine + ".hold", "wb") as target:
                target.write(before)
            os.replace(mine + ".hold", mine)
        held.append(("removed " if before is None else "held    ") + relative)
print(f"[hold-on-copy] {len(held)} file(s) of {copy}", *sorted(held), sep="\n  ")
