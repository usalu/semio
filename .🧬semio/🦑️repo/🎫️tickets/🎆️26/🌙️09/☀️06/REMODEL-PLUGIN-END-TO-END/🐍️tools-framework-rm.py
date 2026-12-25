"""🧵️ Lays the merged framework delta ~/.rb/work/tools/framework/rm over ~/.rb/rm, or restores it. Usage (under build.lock): python3 -I <this file> apply|restore <backup dir>"""
import hashlib
import pathlib
import re
import shutil
import sys

mode, backup = sys.argv[1], pathlib.Path(sys.argv[2])
work = pathlib.Path.home() / ".rb/work/tools/framework"
frozen = pathlib.Path.home() / ".rb/rm"
files = sorted(path.relative_to(work / "rm") for path in (work / "rm").rglob("*") if path.is_file())
if mode == "restore":
    for file in files:
        saved = backup / "files" / file
        if saved.exists():
            shutil.copyfile(saved, frozen / file)
        elif (backup / "files").exists():
            (frozen / file).unlink(missing_ok=True)
    sys.exit(0)
recorded = dict((path, digest) for digest, path in re.findall(r"^- ([0-9a-f]{16}|absent) (.+)$", (work / "NOTES.md").read_text().split("### rm")[1], re.M))
stale = []
for file in files:
    target = frozen / file
    current = hashlib.sha256(target.read_bytes()).hexdigest()[:16] if target.exists() else "absent"
    expected = recorded.get(str(file))
    if expected and current != expected and not (target.exists() and target.read_bytes() == (work / "rm" / file).read_bytes()):
        stale.append(str(file))
if stale:
    sys.exit("changed since the merge:\n" + "\n".join(stale))
for file in files:
    target = frozen / file
    if target.exists():
        (backup / "files" / file).parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(target, backup / "files" / file)
    target.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(work / "rm" / file, target)
print(f"applied {len(files)} framework files")
