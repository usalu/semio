"""Previews the example layout law over the live tree with the independent Python model (owners = dirs holding 📦️packages/<lang>/Cargo.toml)."""
import os, sys, json
root = sys.argv[1]
model_path = sys.argv[2]
src = open(model_path, encoding="utf8").read()
src = src[: src.index('cases = json.load')]
ns = {"__file__": model_path}
exec(compile(src, model_path, "exec"), ns)

class Files:
    def __getitem__(self, p):
        return open(os.path.join(root, p), "rb").read().decode("utf8", "replace")

class FsTree:
    files = Files()
    def exists(self, p): return os.path.exists(os.path.join(root, p))
    def children(self, d):
        try: return {n: os.path.isdir(os.path.join(root, d, n)) for n in os.listdir(os.path.join(root, d))}
        except OSError: return {}

ns["Tree"] = FsTree
SKIP = {"node_modules", "target", ".git", ".cache", "dist", "build"}
owners = []
for cur, dirs, files in os.walk(root):
    dirs[:] = [d for d in dirs if d not in SKIP and not d.startswith("target-")]
    if "📦️packages" in dirs and os.path.isdir(os.path.join(cur, "📦️packages", "🦀️rust")):
        owners.append(os.path.relpath(cur, root))
plug = "✏️s/🔌️plugins/"
def strip(s): return "".join(c for c in s if ord(c) < 128)
crates = []
for o in sorted(owners):
    pid = strip(o.split("/")[2]) if o.startswith(plug) else ""
    crates.append({"ownerRel": o, "pluginId": pid})
out = ns["examples"](FsTree(), crates)
json.dump(out, sys.stdout, ensure_ascii=False)
