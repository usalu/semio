"""⛔️ The paths that no standing permission of 27 December covers, one list for all tools here. `NEVER`: not even a missing file. `CHANGED`: no change of a file that exists.

Usage: python3 -I forbidden.py --stage <stage> | <path> … ; exit 1 names the forbidden ones."""
import json
import os
import re
import sys

NEVER = re.compile(r"(^|/)(AGENTS|CLAUDE)\.md$|(^|/)\.git(/|$)|/✋️holds/|/📥️installation/🏛️native|/🔁️replica/🧷️sidecars/|/🔁️replica/🥾️entry/|\.(dylib|so|dll|node|exe)$")
CHANGED = re.compile(r"/🚉️land/|/🔏️authorizers|/🔁️replica/|/🔌️mcp/📥️installation/")


def forbidden(path, exists):
    return bool(NEVER.search("/" + path) or exists and CHANGED.search("/" + path))


def main():
    if sys.argv[1] == "--stage":
        stage = json.load(open(os.path.expanduser(f"~/.local/share/semio/{sys.argv[2]}/stage.json"), encoding="utf8"))
        rows = [(path, base is not None) for path, base in stage["bases"].items()] + [(path, True) for path in stage.get("deletes", [])]
    else:
        rows = [(path, os.path.exists(path)) for path in sys.argv[1:]]
    found = [path for path, exists in rows if forbidden(path, exists)]
    for path in found:
        print("FORBIDDEN", path)
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())
