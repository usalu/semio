"""Three-way merge of the grid2d constraints batch into the live wfc plugin (base and mine are kept under ~/.cache/semio-wfc).
Usage: python3 grid2d-constraints-to-live.py [--write]; without --write it only reports."""
import filecmp, os, subprocess, sys

HOME = os.path.expanduser("~/.cache/semio-wfc")
LIVE = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🀄️wfc"
PARTS = [(f"{HOME}/grid2d-base/🔲️grid2d", f"{HOME}/grid2d-mine", f"{LIVE}/🗿️artifacts/🔲️grid2d"), (f"{HOME}/grid2d-base/⚙️engine", f"{HOME}/grid2d-mine-engine", f"{LIVE}/⚙️engine")]

write = "--write" in sys.argv
planned, conflicts = [], []
for base, mine, live in PARTS:
    for root, dirs, files in os.walk(mine):
        dirs[:] = [d for d in dirs if d not in ("node_modules", "target")]
        for name in files:
            source = os.path.join(root, name)
            relative = os.path.relpath(source, mine)
            held, target = os.path.join(base, relative), os.path.join(live, relative)
            if name == "Cargo.lock" or (os.path.exists(held) and filecmp.cmp(source, held, shallow=False)):
                continue
            if os.path.exists(target) and os.path.exists(held):
                merged = subprocess.run(["diff3", "-m", target, held, source], capture_output=True)
                content = merged.stdout
                if merged.returncode:
                    conflicts.append(relative)
                    continue
            else:
                content = open(source, "rb").read()
            planned.append((target, content))
print(len(planned), "files,", len(conflicts), "conflicts", conflicts)
if write and not conflicts:
    for target, content in planned:
        os.makedirs(os.path.dirname(target), exist_ok=True)
        open(target, "wb").write(content)
    print("written; now run grid2d-constraints-literals.py on the live grid2d folder")
