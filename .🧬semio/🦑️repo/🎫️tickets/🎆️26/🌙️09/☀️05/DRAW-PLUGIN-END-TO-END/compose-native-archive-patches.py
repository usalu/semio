from pathlib import Path
import difflib
import json
import re
import sys

ticket = Path(__file__).parent.resolve()
workspace = Path.cwd().resolve()
helper = (ticket / "check-staged-draw-graph.py").read_text()
scope = {"Path": Path, "re": re, "staged": {}}
exec(helper[helper.index("def changed_files(patch):"):helper.index("for patch in patches:")], scope)
output, *paths = sys.argv[1:]
edits = {}

for filename in paths:
    scope["staged"] = {}
    raw = Path(filename).read_text()
    raw = re.sub(r"(?m)^--- /dev/null\n\+\+\+ b/([^\n]+)$", r"--- a/\1\n+++ b/\1", raw)
    scope["changed_files"](raw)
    for path, destination in scope["staged"].items():
        assert path.is_relative_to(workspace) and path.name != "AGENTS.md" and ".git" not in path.relative_to(workspace).parts
        assert len(str(path).encode("utf-16-le")) // 2 <= 256, path
        base = path.read_text().splitlines(keepends=True) if path.exists() else []
        after = destination.splitlines(keepends=True)
        for opcode, start, end, lower, upper in difflib.SequenceMatcher(None, base, after, autojunk=False).get_opcodes():
            if opcode != "equal":
                edit = start, end, after[lower:upper]
                bucket = edits.setdefault(path, [])
                if edit not in bucket:
                    bucket.append(edit)

combined = {}
overlay = {}
for path, entries in edits.items():
    base = path.read_text().splitlines(keepends=True) if path.exists() else []
    result = []
    position = 0
    for start, end, replacement in sorted(entries, key=lambda row: (row[0], row[1])):
        if position > start:
            raise ValueError(f"{path}: conflicting original lines {start+1}–{end}")
        result.extend(base[position:start])
        result.extend(replacement)
        position = end
    result.extend(base[position:])
    overlay[str(path)] = "".join(result)
    relative = path.relative_to(workspace)
    combined[path] = difflib.unified_diff(base, result, fromfile=f"a/{relative}", tofile=f"b/{relative}")

Path(output).write_text("".join(line for lines in combined.values() for line in lines))
Path(output + ".overlay.json").write_text(json.dumps(overlay, ensure_ascii=False))
print(f"{len(combined)} separately verified source entries")
