"""🪞️ Clones the part of the tree the packages need into an empty folder, without build output: python3 -I copy-tree.py <real tree, read only> <new folder>"""
import ctypes, os, pathlib, sys

real, copy = map(pathlib.Path, sys.argv[1:3])
clone = ctypes.CDLL(None, use_errno=True).clonefile
TICKET = ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️21/REPO-AS-SINGLE-CONTROL-PLANE-IN-RUST"
SKIPPED = {"node_modules", ".git", ".cache", "target", "🗑️generated", ".venv"}
SECRET = ("secrets",)
copy.mkdir()
count = 0


def bring(source, target):
    global count
    if clone(os.fsencode(source), os.fsencode(target), 1):
        raise OSError(ctypes.get_errno(), str(source))
    count += 1


for entry in real.iterdir():
    if entry.is_file() and not entry.name.startswith(".env"):
        bring(entry, copy / entry.name)
for top in ["🧰️framework", ".devcontainer", ".cargo", ".config", ".github", "🧪️tests", TICKET]:
    for folder, folders, files in os.walk(real / top):
        here = pathlib.Path(folder)
        there = copy / here.relative_to(real)
        there.mkdir(parents=True, exist_ok=True)
        links = [name for name in folders if (here / name).is_symlink()]
        folders[:] = [name for name in folders if name not in SKIPPED and name not in SECRET and name not in links]
        for name in files + links:
            if not name.startswith(".env") and name not in SKIPPED:
                bring(here / name, there / name)
for folder, folders, files in os.walk(real / "✏️s"):
    here = pathlib.Path(folder)
    folders[:] = [name for name in folders if name not in SKIPPED and name not in SECRET and not (here / name).is_symlink()]
    for name in files:
        if name.endswith((".rs", ".toml")) and not (copy / (here / name).relative_to(real)).exists():
            (copy / here.relative_to(real)).mkdir(parents=True, exist_ok=True)
            bring(here / name, copy / (here / name).relative_to(real))
print(count, "files cloned")
