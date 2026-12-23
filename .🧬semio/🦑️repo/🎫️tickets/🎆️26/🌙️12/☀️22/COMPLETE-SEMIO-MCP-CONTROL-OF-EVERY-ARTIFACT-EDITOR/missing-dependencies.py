"""🔎️ Lists plugin crates whose library sources name a `semio_*` or `pack` crate their manifest does not declare. python3 missing-dependencies.py [root...]"""
import os, re, sys
def walk(path, seen):
    path = os.path.normpath(path)
    if path in seen or not os.path.isfile(path): return
    text = open(path, encoding='utf8', errors='replace').read()
    seen[path] = text
    base = os.path.dirname(path)
    for match in re.finditer(r'(#\[cfg\(test\)\]\s*)?#\[path\s*=\s*"([^"]+)"\]|include!\("([^"]+\.rs)"\)', text):
        if not match[1]: walk(os.path.join(base, match[2] or match[3]), seen)
for root in sys.argv[1:] or ['✏️s']:
    for folder, folders, files in os.walk(root):
        folders[:] = [x for x in folders if x not in ('target', 'node_modules', '.cache')]
        if 'Cargo.toml' not in files: continue
        manifest = open(folder + '/Cargo.toml', encoding='utf8').read()
        lib = re.search(r'^\[lib\][^\[]*?^path\s*=\s*"([^"]+)"', manifest, re.M | re.S)
        name = re.search(r'^\[package\][^\[]*?^name\s*=\s*"([^"]+)"', manifest, re.M | re.S)
        if not lib or not name: continue
        declared = {name[1]}
        for table in re.finditer(r'^\[(?:target\.[^\]]+\.)?(?:dev-)?dependencies(?:\.([\w-]+))?\]\n((?:(?!\[).*\n?)*)', manifest, re.M):
            declared |= {table[1]} if table[1] else set(re.findall(r'^([\w-]+)\s*(?:=|\.)', table[2], re.M))
        declared = {d.replace('-', '_') for d in declared}
        seen = {}
        walk(os.path.join(folder, lib[1]), seen)
        for path, text in seen.items():
            code = re.sub(r'//.*|"(?:\\.|[^"\\])*"', '', text)
            used = set(re.findall(r'(?<![\w:])(semio_[a-z0-9_]+)::', code)) | ({'pack'} if re.search(r'(?:\bas |^\s*use )pack::', code, re.M) else set())
            local = set(re.findall(r'\b(?:mod|as)\s+(\w+)', code))
            for crate in sorted(used - declared - local):
                print(f'{name[1]}\t{crate}\t{path}')
