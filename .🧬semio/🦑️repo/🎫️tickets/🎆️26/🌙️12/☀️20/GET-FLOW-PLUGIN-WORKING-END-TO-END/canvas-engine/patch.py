"""✏️ Exact, all-or-nothing source replacements used by the canvas engine edits: every anchor must occur exactly once."""
import json

ROOT = "/Users/ueli/Documents/semio/"
OS = ROOT + "🧰️framework/🛍️products/💻️os/🔨️modules/"
DAG = OS + "♾️infinite/🎲️board/🔌️ports/➡️directed/🕸️dag/"
MODEL = DAG + "🗃️model/"
PRESENTATION = OS + "♾️infinite/🎲️board/🔌️ports/➡️directed/🧬️schema/🖼️presentation/🦀️.rs"
CANVAS = ROOT + "🧰️framework/🔨️modules/🖼️canvas/"
STYLING = ROOT + "🧰️framework/🔨️modules/🖱️ui/🎨️styling/"

_files = {}
files = _files

def read(path):
    if path not in _files:
        with open(path, encoding="utf-8") as handle:
            _files[path] = handle.read()
    return _files[path]

def sub(path, old, new):
    text = read(path)
    count = text.count(old)
    if count != 1:
        raise SystemExit(f"anchor occurs {count} times in {path}:\n{old[:200]}")
    _files[path] = text.replace(old, new)

def cut(path, start, end, new=""):
    """Replaces from `start` (inclusive) to `end` (exclusive; None for the file's end)."""
    text = read(path)
    if text.count(start) != 1:
        raise SystemExit(f"start anchor occurs {text.count(start)} times in {path}:\n{start[:200]}")
    first = text.index(start)
    last = len(text) if end is None else text.index(end, first + len(start))
    _files[path] = text[:first] + new + text[last:]

def append(path, text):
    _files[path] = read(path) + text

def commit():
    import os
    if os.environ.get("DRY"):
        print("dry run ok", len(_files), "files")
        return
    for path, text in _files.items():
        with open(path, "w", encoding="utf-8") as handle:
            handle.write(text)
    print("patched", len(_files), "files")
