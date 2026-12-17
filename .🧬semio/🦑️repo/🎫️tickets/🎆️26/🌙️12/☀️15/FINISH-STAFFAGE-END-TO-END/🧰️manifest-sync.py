"""🔁️ Sets each manifest row's `representations` to the statuses of its asset file, editing only those lines of the manifest."""
import json, os, re, sys
C = os.path.join(sys.argv[1] if len(sys.argv) > 1 else "🎓️teaching/🏛️architecture/🧍️staffage", "🗂️catalog")
paths = {a: os.path.join(C, c, a, "🔣️.json") for c in os.listdir(C) if os.path.isdir(os.path.join(C, c)) for a in os.listdir(os.path.join(C, c)) if os.path.isfile(os.path.join(C, c, a, "🔣️.json"))}
M = os.path.join(C, "🔣️.json")
text = open(M, encoding="utf-8").read()
changed = []
for e in json.loads(text)["entries"]:
    want = {k: v["status"] for k, v in json.load(open(paths[e["id"]], encoding="utf-8"))["asset"]["representations"].items()}
    if want == e["representations"]:
        continue
    start = text.index(f'"id": "{e["id"]}"')
    block = re.compile(r'"representations": \{[^}]*\}').search(text, start)
    new = block.group(0)
    for k, v in want.items():
        new = re.sub(rf'"{k}": "[a-z-]+"', f'"{k}": "{v}"', new)
    text = text[:block.start()] + new + text[block.end():]
    changed.append(e["id"])
if changed:
    json.loads(text)
    open(M, "w", encoding="utf-8").write(text)
print(len(changed), "rows synced:", ", ".join(changed))
