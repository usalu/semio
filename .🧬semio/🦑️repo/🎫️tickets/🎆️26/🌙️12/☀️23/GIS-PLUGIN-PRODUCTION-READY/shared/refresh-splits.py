"""♻️ Regenerates every crate split whose live source files changed since its last run. Usage: refresh-splits.py <repository> <split ticket folder>"""
import hashlib, os, pathlib, re, shutil, subprocess, sys

root, ticket = pathlib.Path(sys.argv[1]).resolve(), pathlib.Path(sys.argv[2]).resolve()
sha = lambda path: hashlib.sha256(path.read_bytes()).hexdigest()
failed = False
for work in sorted((ticket / "work").iterdir()):
    bases = [(m[1], m[2].strip()) for m in re.finditer(r"^(\S+)  (.+)$", (work / "bases.txt").read_text(), re.M)]
    stale = [path for base, path in bases if base != "new" and (not (root / path).exists() or sha(root / path) != base)]
    if not stale and not (work / "failed").exists():
        continue
    (work / "failed").touch()
    print(work.name, "stale:", *(path[-70:] for path in stale), sep="\n  ")
    if work.name == "flow-host-core":
        rows = []
        for base, path in bases:
            if base != "new":
                shutil.copyfile(root / path, work / "tree" / path)
                base = sha(root / path)
            rows.append(f"{base}  {path}")
        (work / "bases.txt").write_text("\n".join(rows) + "\n")
    for script in ("split.py", "roots.py", "meta.py"):
        if script != "split.py" and work.name != "shell-actions":
            break
        run = subprocess.run([sys.executable, str(work / script)], cwd=root, env={**os.environ, "W": str(work)}, capture_output=True, text=True)
        if run.returncode:
            break
    print("  regenerated" if run.returncode == 0 else "  FAILED " + run.stderr[-600:])
    failed |= run.returncode != 0
    if run.returncode == 0:
        (work / "failed").unlink()
sys.exit(failed)
