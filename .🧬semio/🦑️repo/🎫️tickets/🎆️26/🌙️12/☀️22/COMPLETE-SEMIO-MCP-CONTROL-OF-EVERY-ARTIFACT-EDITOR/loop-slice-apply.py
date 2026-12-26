#!/usr/bin/env python3
"""⏲️Puts the guest input loop with its slice rule and laws, as held in 🗑️generated/loop-slice, into the build copy; `--check` writes nothing."""
import pathlib, sys
here = pathlib.Path(__file__).resolve().parent
state = here / "🗑️generated/loop-slice"
folder = pathlib.Path("/Users/ueli/Documents/semio/.cache/native-mcp/src/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🎟️context/🌉️call/📥️input")
remove = pathlib.Path(__file__).name == "loop-slice-remove.py"
source, target = ("after", "before") if remove else ("before", "after")
files = [(folder / "🦀️.rs", "source"), (folder / "🧪️tests/📏️decode-turns/🦀️.rs", "law")]
for path, name in files:
    if path.read_bytes() not in ((state / f"{source}-{name}").read_bytes(), (state / f"{target}-{name}").read_bytes(), (state / f"old-{name}").read_bytes()):
        sys.exit(f"{path} is in neither known state, nothing written")
if "--check" not in sys.argv:
    for path, name in files:
        path.write_bytes((state / f"{target}-{name}").read_bytes())
print("states hold" if "--check" in sys.argv else "removed" if remove else "applied")
