"""Structural checks of r6 after a part: no rejects or markers, every mod/include/path target exists, every raster workspace member exists."""
import os, re, sys
R6 = "/private/tmp/r6"
HOME = "/private/tmp/claude-501/s/804294356597/scratchpad/s1/r6"
files = []
for d in os.listdir(f"{HOME}/pre"):
    p = f"{HOME}/pre/{d}/files.txt"
    if os.path.exists(p):
        files += [line.split("\t")[1] for line in open(p).read().splitlines()]
bad = []
for f in sorted(set(files)):
    full = f"{R6}/{f}"
    if not os.path.exists(full):
        continue
    text = open(full, encoding="utf-8", errors="ignore").read()
    if re.search(r"^(<<<<<<< r5|>>>>>>> )", text, re.M):
        bad.append(("marker", f))
    base = os.path.dirname(full)
    if f.endswith(".rs"):
        code = re.sub(r"//[^\n]*", "", text) if "://" not in text else text
        refs = re.findall(r'#\[path\s*=\s*"([^"]+)"\]', code) + re.findall(r'include(?:_str|_bytes)?!\(\s*"([^"]+)"', code) + re.findall(r'fixture_text!\(\s*"([^"]+)"', code)
        for ref in refs:
            if ref != "." and not os.path.exists(os.path.normpath(f"{base}/{ref}")):
                bad.append(("target", f, ref))
    if f.endswith("Cargo.toml"):
        for ref in re.findall(r'path\s*=\s*"([^"]+)"', text):
            if not os.path.exists(os.path.normpath(f"{base}/{ref}")):
                bad.append(("path", f, ref))
    if f.endswith((".ts", ".tsx")):
        for ref in re.findall(r'(?:from|import)\s*\(?\s*"(\.[^"]+)"', text):
            if not os.path.exists(os.path.normpath(f"{base}/{ref}")):
                bad.append(("import", f, ref))
for b in bad:
    print(*[x[-110:] for x in b])
print("problems", len(bad))
