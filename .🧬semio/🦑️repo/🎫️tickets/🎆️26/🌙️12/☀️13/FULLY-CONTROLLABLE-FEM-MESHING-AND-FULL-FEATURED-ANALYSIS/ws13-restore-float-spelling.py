"""ws13 P1: restores the exponent spelling of float tokens in the rewritten schema JSON from git HEAD (read-only git show)."""
import re, subprocess, sys
TOKEN = re.compile(r'(?<![\w.])-?\d+(?:\.\d+)?[eE][+-]?\d+(?![\w.])')
for path in sys.argv[1:]:
    head = subprocess.run(["git", "show", "HEAD:./" + path], capture_output=True, encoding="utf-8").stdout
    if not head: continue
    spell = {}
    for t in TOKEN.findall(head): spell.setdefault(float(t), set()).add(t)
    raw = open(path, encoding="utf-8", newline="").read()
    present = set(TOKEN.findall(head))
    def fix(m):
        t = m.group(0)
        if t in present: return t
        options = spell.get(float(t))
        return next(iter(options)) if options and len(options) == 1 else t
    out = TOKEN.sub(fix, raw)
    if out != raw: open(path, "w", encoding="utf-8", newline="").write(out); print("restored", path[-40:])
