"""Brings the split hub composition of the live tree into ~/norm-frozen, whose framework has no group tags yet."""
import os, re, shutil, sys
live, frozen = "/Users/ueli/Documents/semio", os.path.expanduser("~/norm-frozen")
rel = "🌎️hub/🧩️compositions/📕️norm"
shutil.rmtree(f"{frozen}/{rel}"); shutil.copytree(f"{live}/{rel}", f"{frozen}/{rel}")
for d, _, fs in os.walk(f"{frozen}/{rel}"):
    for f in fs:
        if f != "🦀️.rs": continue
        p = os.path.join(d, f); t = open(p, encoding="utf8").read()
        n = "".join(l for l in t.splitlines(True) if not re.match(r"\s*\.tags\(|\s*assert_eq!\(.*tags", l))
        if n != t: open(p, "w", encoding="utf8").write(n); print("tags out", p.split("📕️norm/")[1])
s = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "split-composition.py"), encoding="utf8").read()
code = s[s.index("# --- hub workspace"):]; folder = re.search(r"^FOLDER = .*$", s, re.M).group(0)
exec(folder + "\ntree = frozen\nread = lambda p: open(p, encoding='utf8').read()\ndef put(p, t): open(p, 'w', encoding='utf8').write(t)\n" + code)
c = "✏️s/🔌️plugins/📕️norm/📇️registry/🧬️contract/🦀️.rs"; pick = lambda t: t[t.index("pub fn artifact_owner"):t.index("\n}\n", t.index("pub fn artifact_owner"))]
a, b = open(f"{live}/{c}", encoding="utf8").read(), open(f"{frozen}/{c}", encoding="utf8").read()
open(f"{frozen}/{c}", "w", encoding="utf8").write(b.replace(pick(b), pick(a)))
