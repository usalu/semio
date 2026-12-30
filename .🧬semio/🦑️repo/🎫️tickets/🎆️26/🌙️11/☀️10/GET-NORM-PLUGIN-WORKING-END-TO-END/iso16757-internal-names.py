"""🙈 Lists the sentences in the ISO 16757 sources that show an internal field name, a path or a type name of the model."""
import json, pathlib, re, sys

base = pathlib.Path(sys.argv[1])
names = set()

def walk(value):
    if isinstance(value, dict):
        for key, item in value.items():
            if key == "properties" and isinstance(item, dict): names.update(item)
            walk(item)
    elif isinstance(value, list):
        for item in value: walk(item)

walk(json.loads((base / "🧬️schema/📸️snapshot/🔣️.json").read_text()))
camel = {n for n in names if re.search("[A-Z]", n)}
literal = re.compile(r'"((?:[^"\\]|\\.)*)"', re.S)
word = re.compile(r"[A-Za-z][A-Za-z0-9]*")
total = 0
for path in sorted(base.rglob("*.rs")):
    where = str(path.relative_to(base))
    if ("🧪️tests" in where) != ("--tests" in sys.argv) or "🧭️spec-trace" in where or "node_modules" in where: continue
    text = path.read_text()
    text = "\n".join("" if re.match(r"\s*(///|//!|//)", line) else line for line in text.split("\n"))
    for match in literal.finditer(text):
        s = match.group(1)
        if " " not in s.strip(): continue
        bare = re.sub(r"\{[^{}]*\}", " ", s)
        hits = {w for w in word.findall(bare) if w in camel or re.fullmatch(r"[a-z]+(?:[A-Z][a-z0-9]+)+", w) or re.fullmatch(r"[a-z]+(?:_[a-z]+)+", w)}
        if "[id=" in bare or "[]" in bare or re.search(r"\b[a-z]+\.[a-z]+[A-Z]", bare): hits.add("PATH")
        if hits:
            total += 1
            print(f"{where}:{text.count(chr(10), 0, match.start()) + 1}: {sorted(hits)} | {s[:420]}")
print(total, "sentences;", len(camel), "names")
