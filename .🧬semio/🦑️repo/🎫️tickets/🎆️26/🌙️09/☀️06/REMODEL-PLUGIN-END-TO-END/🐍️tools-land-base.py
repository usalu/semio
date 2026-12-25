"""🧩️ Lands one staged track three-way into ~/.rb/work/base only. Usage: python3 -I <this file> <track> (reads ~/.rb/work/<track>/new and /base). Writes nothing when a file conflicts."""
import os
import pathlib
import subprocess
import sys

work = pathlib.Path.home() / ".rb/work"
new, ancestors = work / sys.argv[1] / "new", work / sys.argv[1] / "base"
plan, conflicts = [], []
for source in sorted(path for path in new.rglob("*") if path.is_file()):
    relative = source.relative_to(new)
    target, ancestor = work / "base" / relative, ancestors / relative
    data = source.read_bytes()
    if target.exists() and target.read_bytes() != data:
        if not ancestor.exists():
            conflicts.append(f"both new: {relative}")
            continue
        merged = subprocess.run(["git", "merge-file", "-p", str(target), str(ancestor), str(source)], capture_output=True)
        if merged.returncode:
            conflicts.append(f"{merged.returncode} conflicts: {relative}")
            continue
        data = merged.stdout
    plan.append((target, data))
if conflicts:
    sys.exit("nothing written\n" + "\n".join(conflicts))
for target, data in plan:
    os.makedirs(target.parent, exist_ok=True)
    target.write_bytes(data)
print(f"landed {len(plan)} files into work/base")
