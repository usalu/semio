from pathlib import Path
import hashlib
import json
import re

root = Path(__file__).parent
note = (root / "📝️held-back-unlocated.md").read_text()
wanted = set(re.findall(r"\| `[^`]+` \| `([0-9a-f]{64})`", note))
wanted.discard("c1bd608824ab219859d6366149c1cc453255b517e131e2d6efd1bd0e006b1e75")
home = Path.home()
files = list((home / ".claude/projects/-Users-ueli-Documents-semio").rglob("*.jsonl"))
for p in (home / ".codex/sessions").rglob("*.jsonl"):
    try:
        with p.open() as stream:
            first = json.loads(stream.readline())
        if first.get("payload", {}).get("cwd") == "/Users/ueli/Documents/semio":
            files.append(p)
    except (OSError, ValueError, AttributeError):
        pass

def candidates(text):
    yield "newline-plus", text + "\n"
    if text.endswith("\n"):
        yield "newline-minus", text[:-1]
    for i, match in enumerate(re.finditer(r"(?:^|\n)(?:Final output|Output|stdout):\n", text)):
        yield "output-" + str(i), text[match.end():]
    for i, match in enumerate(re.finditer(r"(?m)^```[^\n]*\n([\s\S]*?)^```[ \t]*$", text)):
        yield "fence-" + str(i), match.group(1)
    for i, match in enumerate(re.finditer(r"<<-?['\"]?([A-Za-z_][A-Za-z0-9_]*)['\"]?[^\n]*\n", text)):
        end = re.search(r"(?m)^" + re.escape(match.group(1)) + r"[ \t]*$", text[match.end():])
        if end:
            yield "heredoc-" + str(i), text[match.end():match.end() + end.start()]
    for i, match in enumerate(re.finditer(r"(?m)^\*\*\* Add File: [^\n]+\n([\s\S]*?)(?=^\*\*\* (?:Add File:|Update File:|Delete File:|End Patch))", text)):
        lines = match.group(1).splitlines(keepends=True)
        if all(line.startswith("+") for line in lines):
            yield "addfile-" + str(i), "".join(line[1:] for line in lines)

count = 0
found = []
malformed = 0
skipped = 0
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
                        if len(value) < 20:
                            continue
                        if len(value) > 16000000:
                            skipped += 1
                            continue
                        for variant, data in candidates(value):
                            count += 1
                            digest = hashlib.sha256(data.encode("utf-8", "surrogatepass")).hexdigest()
                            if digest in wanted:
                                found.append((digest, str(path), line_number, position, variant))
                                print("MATCH", digest, str(path), line_number, position, variant, flush=True)
                    elif isinstance(value, dict):
                        stack.extend((item, position + "." + str(key)) for key, item in value.items())
                    elif isinstance(value, list):
                        stack.extend((item, position + "[" + str(i) + "]") for i, item in enumerate(value))
    except OSError as error:
        print("READ_ERROR", str(path), type(error).__name__, flush=True)
    if index % 10 == 0 or index == len(files):
        print("checked", index, "of", len(files), "files", count, "candidates", len(found), "matches", malformed, "malformed", skipped, "skipped", flush=True)
print("complete", len(files), "files", count, "candidates", len(found), "matches", malformed, "malformed", skipped, "skipped", flush=True)
