"""🧹️ Lists (default) or removes (--remove) the wasm units one lane keeps for passes whose working folder is named on the command line.
Usage: python3 -I finished-pass-units.py <lane folder> <working folder hash>... [--remove]"""
import collections, os, re, shutil, sys

lane = os.path.join(sys.argv[1], "wasm32-wasip2", "prototype", "build")
wanted = {value for value in sys.argv[2:] if re.fullmatch(r"[0-9a-f]{10}", value)}
remove = "--remove" in sys.argv
size, count, rows = collections.Counter(), collections.Counter(), []
for crate in os.scandir(lane):
    for unit in os.scandir(crate.path) if crate.is_dir() else ():
        out = os.path.join(unit.path, "out")
        if not os.path.isdir(out):
            continue
        folders = set()
        total = 0
        for file in os.scandir(out):
            info = file.stat(follow_symlinks=False)
            total += info.st_blocks * 512 // max(info.st_nlink, 1)
            if file.name.endswith(".d"):
                folders |= set(re.findall(r"\.cache/w/([0-9a-f]{10})", open(file.path, errors="replace").read()))
        owner = next(iter(folders)) if len(folders) == 1 else "shared" if folders else "none"
        size[owner] += total
        count[owner] += 1
        if owner in wanted:
            rows.append(unit.path)
for owner in size:
    print(owner, count[owner], "units", f"{size[owner] / 2**30:.2f} GiB", "selected" if owner in wanted else "")
if remove:
    for path in rows:
        shutil.rmtree(path)
    print("removed", len(rows), "units")
