"""📐️ Sums the non-test module sources of every crate in a manifest list, as the build provenance does, and lists those near the bounds they declare. Usage: production-source-bounds.py <manifest list> [percent]"""
import os, re, sys

LIMIT_FILES = 32
share = float(sys.argv[2]) if len(sys.argv) > 2 else 97
MOUNT = re.compile(r'((?:^[ \t]*#\[[^\n]*\]\s*\n?)*)^[ \t]*(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*;', re.M)
INLINE = re.compile(r'((?:#\[[^\n]*?\]\s*)+)(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*;')

def modules(path, root, mounted):
    text = open(path, encoding="utf8", errors="ignore").read()
    folder, stem = os.path.dirname(path), os.path.splitext(os.path.basename(path))[0]
    found = {}
    for pattern in (MOUNT, INLINE):
        for match in pattern.finditer(text):
            found.setdefault(match.group(2), match.group(1))
    for included in re.findall(r'(?<!#\[cfg\(test\)\]\n)^\s*include!\(\s*"([^"]+\.rs)"', text, re.M):
        yield os.path.normpath(os.path.join(folder, included))
    for name, attributes in found.items():
        if re.search(r'cfg\([^\]]*(?:\btest\b|testing)', attributes):
            continue
        given = re.search(r'#\[path\s*=\s*"([^"]+)"', attributes)
        if given:
            yield os.path.normpath(os.path.join(folder, given.group(1)))
        else:
            base = folder if root or stem in ("mod", "lib") or mounted else os.path.join(folder, stem)
            yield next((p for p in (f"{base}/{name}.rs", f"{base}/{name}/mod.rs") if os.path.isfile(p)), f"{base}/{name}.rs")

def inline_tests(path):
    text, total = open(path, encoding="utf8", errors="ignore").read(), 0
    for match in re.finditer(r'^#\[cfg\(test\)\]\s*\n?(?:pub(?:\([^)]*\))?\s+)?mod\s+\w+\s*\{.*?^\}', text, re.M | re.S):
        total += len(match.group(0).encode())
    return total

rows, broken = [], []
for manifest in filter(None, open(sys.argv[1], encoding="utf8").read().split("\n")):
    text = open(manifest, encoding="utf8").read()
    name = re.search(r'\[package\][^\[]*?^name\s*=\s*"([^"]+)"', text, re.M | re.S)
    lib = re.search(r'^\[lib\][^\[]*?^path\s*=\s*"([^"]+)"', text, re.M | re.S)
    start = os.path.normpath(os.path.join(os.path.dirname(manifest), lib.group(1) if lib else "src/lib.rs"))
    if not name or not os.path.isfile(start):
        continue
    declared = re.search(r'rust-source-boundary\][^\[]*?maxSourceBytes\s*=\s*(\d+)', text)
    bound = int(declared.group(1)) if declared else 0
    seen, queue = set(), [(start, True)]
    while queue:
        path, root = queue.pop()
        if path in seen:
            continue
        if not os.path.isfile(path):
            broken.append((name.group(1), path))
            continue
        seen.add(path)
        queue += [(child, False) for child in modules(path, root, True)]
    rows.append((sum(map(os.path.getsize, seen)), len(seen), name.group(1), bound, sum(map(inline_tests, seen))))
print(len(rows), "crates measured")
for size, count, crate, bound, tests in sorted(rows, reverse=True):
    if bound and (size * 100 >= bound * share or count > LIMIT_FILES):
        print(size, size - bound, count, tests, crate, "OVER" if size > bound or count > LIMIT_FILES else "")
for crate, path in broken[:15]:
    print("MISSING", crate, path)
