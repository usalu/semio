"""🔏️ One checksum over names and bytes of every file a stage has below the mesh. Usage: mesh-text-sum.py <stage folder>"""
import hashlib, os, sys
root = os.path.join(sys.argv[1], "tree", "🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh"); rows = []
for at, _, names in os.walk(root):
    for name in names:
        path = os.path.join(at, name); rows.append(os.path.relpath(path, root) + " " + hashlib.sha256(open(path, "rb").read()).hexdigest())
print(hashlib.sha256("\n".join(sorted(rows)).encode()).hexdigest()[:16], len(rows))
