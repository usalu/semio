"""📸️ Clones every file of a worktree (without caches and generated output) copy-on-write into a folder outside it and writes a manifest with size, mtime and sha256 of each file."""
import ctypes, hashlib, json, os, sys
source, target = map(os.path.abspath, sys.argv[1:3])
libc = ctypes.CDLL(None, use_errno=True)
skip = {".cache", ".git", "node_modules", "target", "🗑️generated", ".nx"}
rows, failed = 0, []
with open(target + ".manifest.jsonl", "w") as manifest:
    for folder, folders, files in os.walk(source):
        folders[:] = [n for n in folders if n not in skip and not (n == "implementation" and folder.endswith("⚡️cache"))]
        relative = os.path.relpath(folder, source)
        os.makedirs(os.path.join(target, relative), exist_ok=True)
        for name in files + [n for n in folders if os.path.islink(os.path.join(folder, n))]:
            origin, path = os.path.join(folder, name), os.path.normpath(os.path.join(relative, name))
            goal = os.path.join(target, path)
            try:
                info = os.lstat(origin)
                if os.path.islink(origin):
                    os.symlink(os.readlink(origin), goal)
                    digest = "link:" + os.readlink(origin)
                else:
                    if libc.clonefile(origin.encode(), goal.encode(), 1):
                        raise OSError(ctypes.get_errno(), "clonefile")
                    with open(goal, "rb") as data:
                        digest = hashlib.file_digest(data, "sha256").hexdigest() if hasattr(hashlib, "file_digest") else hashlib.sha256(data.read()).hexdigest()
                manifest.write(json.dumps({"path": path, "size": info.st_size, "mtimeNs": info.st_mtime_ns, "sha256": digest}, ensure_ascii=False) + "\n")
                rows += 1
            except OSError as error:
                failed.append([path, str(error)])
print("files", rows, "failed", len(failed), failed[:20])
sys.exit(bool(failed))
