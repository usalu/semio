from pathlib import Path
import hashlib
import json
import re

root = Path(__file__).parent
note = (root / "📝️held-back-unlocated.md").read_text()
wanted = set(re.findall(r"\| `[^`]+` \| `([0-9a-f]{64})`", note))
home = Path.home()
claude = home / ".claude/projects/-Users-ueli-Documents-semio"
codex = home / ".codex/sessions"
files = list(claude.rglob("*.jsonl"))
for p in codex.rglob("*.jsonl"):
    try:
        with p.open() as stream:
            first = json.loads(stream.readline())
        if first.get("payload", {}).get("cwd") == "/Users/ueli/Documents/semio":
            files.append(p)
    except (OSError, ValueError, AttributeError):
        pass
count = 0
malformed = 0
found = []
for index, path in enumerate(files, 1):
    try:
        with path.open() as stream:
            for line_number, line in enumerate(stream, 1):
                try:
                    obj = json.loads(line)
                except ValueError:
                    malformed += 1
                    continue
                stack = [(obj, "$")]
                while stack:
                    value, position = stack.pop()
                    if isinstance(value, str):
                        count += 1
                        digest = hashlib.sha256(value.encode("utf-8", "surrogatepass")).hexdigest()
                        if digest in wanted:
                            found.append((digest, str(path), line_number, position))
                            print("MATCH", digest, str(path), line_number, position, flush=True)
                    elif isinstance(value, dict):
                        stack.extend((item, position + "." + str(key)) for key, item in value.items())
                    elif isinstance(value, list):
                        stack.extend((item, position + "[" + str(i) + "]") for i, item in enumerate(value))
    except OSError as error:
        print("READ_ERROR", str(path), type(error).__name__, flush=True)
    if index % 10 == 0 or index == len(files):
        print("checked", index, "of", len(files), "files", count, "strings", len(found), "matches", malformed, "malformed lines", flush=True)
print("complete", len(files), "files", count, "strings", len(found), "matches", malformed, "malformed lines", flush=True)
