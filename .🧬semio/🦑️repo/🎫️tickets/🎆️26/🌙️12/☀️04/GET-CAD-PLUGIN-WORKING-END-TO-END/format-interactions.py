"""🧹️ Lays out interaction JSON one way: two-space indentation, and every value that fits in 160 columns on one line. Usage: python3 -I format-interactions.py [--check] <file or folder>…"""
import json
import pathlib
import sys

WIDTH = 160


def layout(value, indent=0, lead=0):
    flat = json.dumps(value, ensure_ascii=False)
    if not isinstance(value, (dict, list)) or not value or indent + lead + len(flat) <= WIDTH:
        return flat
    pad, end = " " * (indent + 2), " " * indent
    if isinstance(value, list):
        rows = [pad + layout(item, indent + 2) for item in value]
        return "[\n" + ",\n".join(rows) + f"\n{end}]"
    rows = [f"{pad}{json.dumps(key, ensure_ascii=False)}: " + layout(item, indent + 2, len(key) + 4) for key, item in value.items()]
    return "{\n" + ",\n".join(rows) + f"\n{end}}}"


check = "--check" in sys.argv
changed = 0
for argument in (a for a in sys.argv[1:] if a != "--check"):
    root = pathlib.Path(argument)
    for path in [root] if root.is_file() else sorted(root.glob("**/🕹️interactions/*.json")):
        text = path.read_text()
        value = json.loads(text)
        wanted = layout(value) + "\n"
        assert json.loads(wanted) == value
        if wanted != text:
            changed += 1
            print(("needs layout " if check else "laid out ") + path.name)
            if not check:
                path.write_text(wanted)
sys.exit(1 if check and changed else 0)
