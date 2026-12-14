"""🧩 Prepare and install only witnessed borrowed-resource stage files."""
import hashlib, json, re, sys
from pathlib import Path
root = Path.cwd()
ticket = Path(__file__).parent
stage = ticket / "🗑️generated/s"
kit = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits/📝️text/🦀️.rs"
specs = [(ticket / "🗑️generated/source-borrowed-draft-1842.patch", {kit}), (ticket / "🗑️generated/window-resource-digest-1809/resource-index.patch", None), (ticket / "🗑️generated/window-resource-digest-1809/borrowed-text-index.patch", None)]
sha = lambda b: hashlib.sha256(b).hexdigest()
files = {}
for patch, only in specs:
    lines = patch.read_text().splitlines(keepends=True)
    i = 0
    while i < len(lines):
        if not lines[i].startswith("--- "): i += 1; continue
        old, new = lines[i][4:].strip(), lines[i+1][4:].strip(); i += 2
        if old != "/dev/null" and old != new: raise SystemExit("Unexpected patch path")
        keep = only is None or new in only
        source_file = root / new
        if keep:
            if new in files: raise SystemExit(f"Duplicate path: {new}")
            if (old == "/dev/null") == source_file.exists(): raise SystemExit(f"Unexpected source existence: {new}")
            before = b"" if old == "/dev/null" else source_file.read_bytes()
            source = before.decode().splitlines(keepends=True)
            output, cursor = [], 0
        while i < len(lines) and not lines[i].startswith("--- "):
            match = re.match(r"@@ -(\d+)(?:,\d+)? \+\d+(?:,\d+)? @@", lines[i])
            if not match: i += 1; continue
            start = max(0, int(match.group(1))-1); i += 1
            if keep:
                if start < cursor or start > len(source): raise SystemExit(f"Invalid hunk: {new}")
                output.extend(source[cursor:start]); cursor = start
            while i < len(lines) and lines[i].startswith((" ", "+", "-")) and not lines[i].startswith("--- "):
                line = lines[i]; i += 1
                if keep:
                    if line[0] != "+":
                        if cursor >= len(source) or source[cursor] != line[1:]: raise SystemExit(f"Hunk mismatch: {new}:{cursor+1}")
                        cursor += 1
                    if line[0] != "-": output.append(line[1:])
        if keep:
            output.extend(source[cursor:]); files[new] = (before, "".join(output).encode(), old == "/dev/null")
if len(files) != 10: raise SystemExit(f"Expected 10 paths, got {len(files)}")
v4 = "2e4ef75ca47ffe9303de59f8907df41bda40aa50c3e280064852b1c5b1d41731"
if sha((stage / "tree" / kit).read_bytes()) != v4: raise SystemExit("Prior tested v4 stage changed")
if "--apply" in sys.argv:
    bases = json.loads((stage / "stage.json").read_text())["bases"]
    for path, (before, _, new) in files.items():
        target = stage / "tree" / path
        if path == kit:
            if bases.get(path) != sha(before) or sha(target.read_bytes()) != v4: raise SystemExit("Kit base or stage changed")
        elif new:
            if target.exists() or (root / path).exists(): raise SystemExit(f"New path already exists: {path}")
        elif bases.get(path) != sha(before) or not target.exists() or target.read_bytes() != before: raise SystemExit(f"Stage or base changed: {path}")
        if not new and (root / path).read_bytes() != before: raise SystemExit(f"Live changed: {path}")
    for path, (_, after, _) in files.items():
        target = stage / "tree" / path; target.parent.mkdir(parents=True, exist_ok=True); target.write_bytes(after)
for path, (before, after, new) in files.items(): print(json.dumps({"path": path, "base": None if new else sha(before), "candidate": sha(after), "new": new}, ensure_ascii=False))
