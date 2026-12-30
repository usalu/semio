"""🔏️ Recomputes the file sizes and build name of a site copy after a host file changed (twin of `siteBuild` in procedural-site/🔎️check): `fallback-seal.py <site>`."""
import hashlib, json, os, sys

root = sys.argv[1]
manifest = os.path.join(root, "🔣️site.json")
description = json.load(open(manifest))
files = []
for folder, _, names in os.walk(root):
    for name in names:
        path = os.path.relpath(os.path.join(folder, name), root).replace(os.sep, "/")
        if path != "🔣️site.json":
            files.append(path)
files.sort(key=lambda path: path.encode("utf-16-be"))
digest = hashlib.sha256()
for path in files:
    digest.update(f"{path}\0{hashlib.sha256(open(os.path.join(root, path), 'rb').read()).hexdigest()}\n".encode())


def build(paths):
    return paths.hexdigest()[:16]


description["files"] = [{"path": path, "bytes": os.path.getsize(os.path.join(root, path))} for path in files]
description["build"] = build(digest)
with open(manifest, "w") as out:
    out.write(json.dumps(description, indent=1, ensure_ascii=False) + "\n")
print(description["build"])
