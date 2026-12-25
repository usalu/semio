"""🔏️ Records which sources are linked into a build: one `sha256  path` line for every file of the checkout that cargo's dep-info names,
and prints the digest of that list. Usage: site-source-digest.py <dep-info> <checkout> <record>"""
import hashlib
import re
import sys

info, checkout, record = sys.argv[1:]
with open(info, encoding="utf-8") as handle:
    listed = handle.readline().split(": ", 1)[1].strip()
paths = sorted({p.replace("\\ ", " ") for p in re.split(r"(?<!\\) ", listed) if p.startswith(checkout + "/")})
lines = []
for path in paths:
    with open(path, "rb") as handle:
        lines.append(f"{hashlib.sha256(handle.read()).hexdigest()}  {path[len(checkout) + 1:]}\n")
text = "".join(lines)
with open(record, "w", encoding="utf-8") as handle:
    handle.write(text)
wfc = [line for line in lines if "/🔌️plugins/🀄️wfc/" in line or "🧩️compositions/🀄️wfc/" in line]
print(f"{len(lines)} linked sources, digest {hashlib.sha256(text.encode()).hexdigest()}")
print(f"{len(wfc)} of them wfc, digest {hashlib.sha256(''.join(wfc).encode()).hexdigest()}")
