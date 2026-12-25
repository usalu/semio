"""Lands the staged live export change three-way, after it has compiled. Usage (live repo root): document-reopen-speed-land.py check|land"""
import pathlib, subprocess, sys
work = pathlib.Path.home() / ".rb/work/reopen-speed/live"
staged = sorted(p.relative_to(work / "new") for p in (work / "new").rglob("*") if p.is_file())
merged, conflicts = {}, []
for rel in staged:
    run = subprocess.run(["git", "merge-file", "-p", str(rel), str(work / "base" / rel), str(work / "new" / rel)], capture_output=True)
    if run.returncode:
        conflicts.append(str(rel))
    merged[rel] = run.stdout
if conflicts:
    sys.exit("conflicts, merge by hand:\n" + "\n".join(conflicts))
if sys.argv[1] == "land":
    for rel, content in merged.items():
        rel.write_bytes(content)
print(f"{sys.argv[1]}: {len(merged)} files merge cleanly")
