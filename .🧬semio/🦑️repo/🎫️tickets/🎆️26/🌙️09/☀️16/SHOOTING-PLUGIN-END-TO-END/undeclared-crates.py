"""🧾️ Lists crates whose production source names a workspace crate that their manifest declares nowhere; macro crates that only quote a name are listed too. Usage: undeclared-crates.py <manifest list>"""
import os, re, sys

MOUNT = re.compile(r'((?:^[ \t]*#\[[^\n]*\]\s*)*)^[ \t]*(?:pub(?:\([^)]*\))?[ \t]+)?mod[ \t]+(\w+)[ \t]*;', re.M)
INLINE_TEST = re.compile(r'^#\[cfg\((?:all\()?test\b[^\n]*\n(?:#\[[^\n]*\]\n)*(?:pub )?mod \w+ ?\{.*?^\}', re.M | re.S)
QUOTED = re.compile(r'//[^\n]*|/\*.*?\*/|r#*"[\s\S]*?"#*|"(?:\\.|[^"\\])*"', re.S)
manifests = [row for row in open(sys.argv[1], encoding="utf8").read().split("\n") if row.strip()]
read = lambda path: open(path, encoding="utf8").read()
crates = {}
for manifest in manifests:
    name = re.search(r'^\s*name\s*=\s*"([^"]+)"', read(manifest), re.M)
    if name:
        crates[name.group(1).replace("-", "_")] = manifest

def sources(root):
    pending, seen = [root], set()
    while pending:
        path = pending.pop()
        if path in seen or not os.path.exists(path):
            continue
        seen.add(path)
        text = INLINE_TEST.sub("", read(path))
        for attributes, module in MOUNT.findall(text):
            if re.search(r"cfg\((all\()?(any\()?test", attributes) or "🧪️tests" in attributes:
                continue
            target = re.search(r'path\s*=\s*"([^"]+)"', attributes)
            folder = os.path.dirname(path)
            pending += [os.path.normpath(os.path.join(folder, target.group(1)))] if target else [os.path.join(folder, module + ".rs"), os.path.join(folder, module, "mod.rs")]
        yield path, text

problems = 0
for own, manifest in sorted(crates.items()):
    text = read(manifest)
    library = re.search(r'\[lib\].*?^\s*path\s*=\s*"([^"]+)"', text, re.S | re.M)
    root = os.path.normpath(os.path.join(os.path.dirname(manifest), library.group(1) if library else "src/lib.rs"))
    declared = set()
    for section in re.split(r"^(?=\[)", text, flags=re.M):
        header = re.match(r"\[(?:target\..*\.)?(?:build-|dev-)?dependencies(?:\.([\w-]+))?\]", section)
        if header:
            declared |= {header.group(1).replace("-", "_")} if header.group(1) else {row.replace("-", "_") for row in re.findall(r"^\s*([\w-]+)(?:\.workspace)?\s*=", section, re.M)}
    for path, source in sources(root):
        for used in sorted(set(re.findall(r"(?<![\w:$])(?:::)?(semio_\w+)::", QUOTED.sub("", source)))):
            if used in crates and used != own and used not in declared and not re.search(rf"\bas {used}\b|\bmod {used}\b", source):
                problems += 1
                print("UNDECLARED", used, "in", own, os.path.relpath(path)[-120:])
print(len(crates), "crates,", problems, "undeclared uses")
