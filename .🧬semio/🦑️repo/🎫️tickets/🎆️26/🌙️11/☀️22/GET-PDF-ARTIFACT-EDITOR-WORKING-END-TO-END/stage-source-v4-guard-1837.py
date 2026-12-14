"""🛡️ Replace the two ticket-stage draft inputs only when their witnessed bases match."""
import hashlib, json
from pathlib import Path
import re

ticket = Path(__file__).parent
root = Path.cwd()
stage = ticket / "🗑️generated/s"
patch = (ticket / "🗑️generated/regrow-diagnostic/draft-pages-v4.patch").read_text().splitlines()
kit = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits/📝️text/🦀️.rs"
fixture = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits/📝️text/source-pages.json"
sha = lambda b: hashlib.sha256(b).hexdigest()
expected = {kit: "b7fec4a5b9290a3bc36db742159ca92e349f10dfb3c8714a7736974787987a44", fixture: "50fc830b6741f8c3183f32ebcc7c417cd3410eb5422fea404693ea20efaa16ce"}
bases = json.loads((stage / "stage.json").read_text())["bases"]
base = (stage / "base" / bases[kit]).read_bytes()
if sha(base) != bases[kit] or sha((root / kit).read_bytes()) != bases[kit] or (root / fixture).exists(): raise SystemExit("Live or staged base differs")
for path, digest in expected.items():
    if sha((stage / "tree" / path).read_bytes()) != digest: raise SystemExit(f"Stage changed: {path}")
output = {}
i = 0
while i < len(patch):
    if not patch[i].startswith("--- "): i += 1; continue
    old, new = patch[i][4:], patch[i + 1][4:]; i += 2
    if not new.startswith("b/") or new[2:] not in expected: raise SystemExit("Unexpected patch path")
    path = new[2:]
    if (path == kit and old != "a/" + kit) or (path == fixture and old != "/dev/null"): raise SystemExit("Unexpected patch preimage")
    source = base.decode().splitlines() if path == kit else []
    result, cursor = [], 0
    while i < len(patch) and not patch[i].startswith("--- "):
        match = re.match(r"@@ -(\d+)(?:,\d+)? \+\d+(?:,\d+)? @@", patch[i])
        if not match: i += 1; continue
        start = max(0, int(match.group(1)) - 1)
        if start < cursor or start > len(source): raise SystemExit("Invalid hunk offset")
        result.extend(source[cursor:start]); cursor = start; i += 1
        while i < len(patch) and patch[i].startswith((" ", "+", "-")) and not patch[i].startswith("--- "):
            line = patch[i]; i += 1
            if line[0] != "+":
                if cursor >= len(source) or source[cursor] != line[1:]: raise SystemExit(f"Hunk mismatch: {path}:{cursor + 1}")
                cursor += 1
            if line[0] != "-": result.append(line[1:])
    result.extend(source[cursor:]); output[path] = ("\n".join(result) + "\n").encode()
if set(output) != set(expected): raise SystemExit("Incomplete candidate")
for path, digest in expected.items():
    if sha((stage / "tree" / path).read_bytes()) != digest: raise SystemExit(f"Stage changed before write: {path}")
for path, data in output.items():
    (stage / "tree" / path).write_bytes(data)
    print(path, sha(data))
