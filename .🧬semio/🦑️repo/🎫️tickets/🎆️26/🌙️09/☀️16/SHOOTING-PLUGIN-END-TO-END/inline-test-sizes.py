"""📏 Lists the inline test modules of the crates that are nearly full, largest first. Usage: inline-test-sizes.py <manifest list> <crate>…"""
import os, re, sys

MOUNT = re.compile(r'#\[path\s*=\s*"([^"]+)"\]\s*(?:#\[[^\n]*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?mod\s+\w+\s*;')
INLINE = re.compile(r'^#\[cfg\((?:all\()?test[^\n]*\n(?:#\[[^\n]*\]\n)*mod (\w+) ?\{', re.M)
wanted = set(sys.argv[2:])
for manifest in filter(None, map(str.strip, open(sys.argv[1], encoding="utf8"))):
    text = open(manifest, encoding="utf8").read()
    name = re.search(r'^\s*name\s*=\s*"([^"]+)"', text, re.M)
    if name is None or name.group(1) not in wanted:
        continue
    library = re.search(r'\[lib\].*?path\s*=\s*"([^"]+)"', text, re.S)
    pending, seen, found = [os.path.normpath(os.path.join(os.path.dirname(manifest), library.group(1) if library else "src/lib.rs"))], set(), []
    while pending:
        path = pending.pop()
        if path in seen or not os.path.exists(path):
            continue
        seen.add(path)
        source = open(path, encoding="utf8").read()
        for module in INLINE.finditer(source):
            found.append((source.find("\n}", module.end()) - module.start(), module.group(1), os.path.relpath(path)))
        pending += [os.path.normpath(os.path.join(os.path.dirname(path), target)) for target in MOUNT.findall(source) if "🧪️tests" not in target]
    print(f"## {name.group(1)}: {sum(size for size, *_ in found)} characters")
    for size, module, path in sorted(found, reverse=True)[:6]:
        print(f"  {size} {module} {path}")
