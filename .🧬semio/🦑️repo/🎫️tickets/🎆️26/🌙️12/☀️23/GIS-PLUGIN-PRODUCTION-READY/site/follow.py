"""🧭️ Takes every file into the frozen copy that a synced TypeScript file imports by a relative path and the copy lacks, transitively. Usage (repo root): python3 follow.py <copy> <path prefix>…"""
import os, re, subprocess, sys
live, copy = os.getcwd(), os.path.expanduser(sys.argv[1])
queue, seen, taken = [], set(), []
for prefix in sys.argv[2:]:
    if os.path.isfile(prefix):
        queue.append(prefix)
    for folder, names, files in os.walk(prefix):
        names[:] = [name for name in names if name not in ("🧪️tests", "node_modules")]
        queue += [os.path.join(folder, name) for name in files if name.endswith((".ts", ".tsx"))]
while queue:
    path = queue.pop()
    if path in seen or not os.path.exists(os.path.join(copy, path)):
        continue
    seen.add(path)
    for target in re.findall(r'''(?:from|import)\s*\(?\s*["'](\.[^"'?]+)''', open(os.path.join(copy, path), encoding="utf8").read()):
        wanted = os.path.normpath(os.path.join(os.path.dirname(path), target))
        if not os.path.exists(os.path.join(copy, wanted)) and os.path.isfile(wanted):
            taken.append(wanted)
            subprocess.run([sys.executable, os.path.join(os.path.dirname(os.path.abspath(__file__)), "clone.py"), copy, wanted], check=True, stdout=subprocess.DEVNULL)
            queue.append(wanted)
print("followed", len(taken), *(path[-70:] for path in taken), sep="\n  ")
