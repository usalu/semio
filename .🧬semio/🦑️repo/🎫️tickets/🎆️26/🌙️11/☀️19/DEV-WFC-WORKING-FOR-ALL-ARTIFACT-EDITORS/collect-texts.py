import os, re, sys, json
ROOT = "/Users/ueli/Documents/semio"
ART = os.path.join(ROOT, "✏️s/🔌️plugins/🀄️wfc/🗿️artifacts")
EDITORS = ["🖼️bitmap", "🔲️grid2d", "◻️2d", "🧱️grid3d", "🧊️3d"]
TICKET = os.path.dirname(os.path.abspath(__file__))
STR = r'"((?:[^"\\]|\\.)*)"'
NATIVE = re.compile(r'LocalizedLabel::native\(\s*' + STR + r'\s*,\s*' + STR + r'\s*\)')
NATIVE_VAR = re.compile(r'LocalizedLabel::native\(\s*([A-Za-z_][\w:]*)\s*,\s*' + STR + r'\s*\)')
WORD = re.compile(r'word\(\s*locale\s*,\s*' + STR + r'\s*,\s*' + STR + r'\s*\)')
REFUSAL = re.compile(r'notice:\s*' + STR + r'\s*,\s*en:\s*' + STR + r'\s*,\s*de:\s*' + STR)
NOTICE_CODE = re.compile(r'^\s*\(\s*"([^"]+)"')
rows = []
def scan(editor, path):
    rel = os.path.relpath(path, ART)
    lines = open(path, encoding="utf-8").read().split("\n")
    for i, line in enumerate(lines):
        if "#[cfg(test)]" in line:
            break
        if line.lstrip().startswith("//"):
            continue
        cm = NOTICE_CODE.search(line)
        code = cm.group(1) if cm else ""
        found = False
        for m in NATIVE.finditer(line):
            rows.append((editor, f"{rel}:{i+1}", "native", m.group(1), m.group(2), code)); found = True
        for m in NATIVE_VAR.finditer(line):
            rows.append((editor, f"{rel}:{i+1}", "native-const", m.group(1), m.group(2), code)); found = True
        for m in WORD.finditer(line):
            rows.append((editor, f"{rel}:{i+1}", "word", m.group(1), m.group(2), code)); found = True
        for m in REFUSAL.finditer(line):
            rows.append((editor, f"{rel}:{i+1}", "refusal", m.group(2), m.group(3), m.group(1))); found = True
        if not found and "LocalizedLabel::" in line and "native(" not in line:
            rows.append((editor, f"{rel}:{i+1}", "UNPARSED", line.strip()[:120], "", code))
for ed in EDITORS:
    base = os.path.join(ART, ed)
    for r, d, f in os.walk(base):
        if any(x in r for x in ("/target", "/node_modules", "🧪", "/tests", "/test")):
            continue
        for x in sorted(f):
            p = os.path.join(r, x)
            if x.endswith(".rs") and "/✏️editor" in p:
                scan(ed, p)
out = os.path.join(TICKET, "🗑️generated", "texts.tsv")
with open(out, "w", encoding="utf-8") as fh:
    fh.write("editor\tlocation\tkind\ten\tde\tnotice\n")
    for row in rows:
        fh.write("\t".join(c.replace("\t", " ").replace("\n", " ") for c in row) + "\n")
counts = {}
for row in rows:
    counts[row[0]] = counts.get(row[0], 0) + 1
print(json.dumps(counts, ensure_ascii=False))
print("rows", len(rows), "->", out)
