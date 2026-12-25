"""Applies one staged set (a folder of ~/.rb/work with base/ and new/) to ~/.rb/rm, or puts the base files back. Usage: staged-set.py <folder> check|apply|restore"""
import pathlib, shutil, sys
home = pathlib.Path.home(); rm = home / ".rb/rm"; work = home / ".rb/work" / sys.argv[1]
staged = sorted(p.relative_to(work / "new") for p in (work / "new").rglob("*") if p.is_file())
mode = sys.argv[2]
moved = [str(r) for r in staged if (work / "base" / r).exists() and (rm / r).read_bytes() not in ((work / "base" / r).read_bytes(), (work / "new" / r).read_bytes())]
if moved:
    sys.exit("changed in rm since staging, stage again or merge by hand:\n" + "\n".join(moved))
for r in staged:
    if mode == "apply":
        (rm / r).parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(work / "new" / r, rm / r)
    elif mode == "restore":
        if (work / "base" / r).exists():
            shutil.copyfile(work / "base" / r, rm / r)
        elif (rm / r).is_file():
            (rm / r).unlink()
print(f"{mode}: {len(staged)} files")
