"""🧷️ Makes one exact replacement in a file outside the package's own crates and records it for the patch of that package.
Usage: python3 -I edge.py <copy> <package, for example P9> <file below the copy> <old text file> <new text file>"""
import fcntl, json, pathlib, sys

copy, package, name, old, new = sys.argv[1:6]
root = pathlib.Path(copy).resolve()
target = (root / name).resolve()
if (root / ".git").exists() or root not in target.parents:
    sys.exit("only files of a copy")
old, new = pathlib.Path(old).read_text(encoding="utf8"), pathlib.Path(new).read_text(encoding="utf8")
with open(root.parent / f"{package}.edges.jsonl", "a+", encoding="utf8") as record, open(root.parent / "edges.lock", "w") as lock:
    fcntl.flock(lock, fcntl.LOCK_EX)
    text = target.read_text(encoding="utf8") if target.exists() else ""
    if not old and not target.exists():
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(new, encoding="utf8")
    elif not old or text.count(old) != 1:
        sys.exit(f"{text.count(old) if old else 0} places instead of one")
    else:
        target.write_text(text.replace(old, new), encoding="utf8")
    record.write(json.dumps({"file": name, "old": old, "new": new}, ensure_ascii=False) + "\n")
print("replaced and recorded")
