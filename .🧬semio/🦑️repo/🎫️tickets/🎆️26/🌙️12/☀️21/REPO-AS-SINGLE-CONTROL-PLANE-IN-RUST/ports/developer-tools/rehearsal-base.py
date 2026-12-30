"""🎭️ A rehearsal base by APFS clones: the listed roots whole, from every other root only what `cargo metadata` reads. Usage: python3 -I rehearsal-base.py <tree> <base> <ticket>"""
import ctypes, os, sys
from pathlib import Path

tree, base, ticket = Path(sys.argv[1]).resolve(), Path(sys.argv[2]), sys.argv[3]
whole = {"🧰️framework", ".devcontainer", ".cargo", ".config", ".github", "🧪️tests"}
skipped = {".git", ".cache", "node_modules", "target", "🗑️generated", ".venv", ".nx"}
clonefile = ctypes.CDLL(None, use_errno=True).clonefile


def clone(source: Path) -> None:
    target = base / source.relative_to(tree)
    target.parent.mkdir(parents=True, exist_ok=True)
    if clonefile(os.fsencode(source), os.fsencode(target), 1) != 0:
        raise OSError(ctypes.get_errno(), str(source))


def walk(top: Path, everything: bool) -> None:
    for folder, names, files in os.walk(top):
        names[:] = [name for name in names if name not in skipped]
        for name in files:
            if everything or name.endswith(".rs") or name in ("Cargo.toml", "Cargo.lock"):
                clone(Path(folder) / name)


for entry in tree.iterdir():
    if entry.is_file():
        clone(entry)
    elif entry.name in whole:
        walk(entry, True)
    elif entry.name not in skipped and entry.name != ".🧬semio":
        walk(entry, False)
walk(tree / ticket, True)
print("base ready")
