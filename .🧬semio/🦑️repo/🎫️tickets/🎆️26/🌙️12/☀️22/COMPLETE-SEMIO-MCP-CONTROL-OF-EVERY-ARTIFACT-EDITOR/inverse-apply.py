#!/usr/bin/env python3
"""↩️Brings the gateway's inverse rule into the build copy (after sync-mcp): artifact-app-frames with its fixtures, taken whole from live when the
copy holds nothing live does not. `--check`, `--list`."""
import pathlib, shutil, sys

LIVE = pathlib.Path("/Users/ueli/Documents/semio"); COPY = LIVE / ".cache/native-mcp/src"
W = "🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🧩️artifact-app-frames/"
FILES = [W + "🦀️.rs"] + [W + "🧪️tests/🧫️fixtures/" + name for name in ["history-containment.json", "records-appendable.json", "records-overlap.json", "history-digest.json", "revision-part.json"]]
if "--list" in sys.argv:
    print("\n".join(FILES)); sys.exit()
if "--check" not in sys.argv:
    for path in FILES:
        (COPY / path).parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(LIVE / path, COPY / path)
print("would copy" if "--check" in sys.argv else "copied", len(FILES), "files")
