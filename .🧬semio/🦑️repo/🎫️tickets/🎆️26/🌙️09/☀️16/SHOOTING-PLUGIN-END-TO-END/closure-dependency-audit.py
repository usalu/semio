"""🧭 Report crates that non-test sources use but their manifest does not declare, for whole build closures."""
import os, re, subprocess, sys

root = os.getcwd()
found = subprocess.run(["git", "ls-files", "-co", "--exclude-standard", "-z", "--", "*Cargo.toml"], capture_output=True).stdout.decode().split("\0")
packages, owners = {}, {}
for relative in found:
    path = os.path.join(root, relative)
    if not relative or "/🎫️tickets/" in relative or not os.path.isfile(path):
        continue
    text = open(path, encoding="utf8").read()
    name = re.search(r'^name *= *"([^"]+)"', text, re.M)
    library = re.search(r'^\[lib\]\n(?:(?!\[).*\n)*?path *= *"([^"]+)"', text, re.M)
    if name and library:
        packages[name[1]] = (path, os.path.normpath(os.path.join(os.path.dirname(path), library[1])), text)
        owners[os.path.dirname(path)] = name[1]
crates = {name.replace("-", "_") for name in packages}


def declared(path, text):
    names, edges, section = set(), set(), ""
    for line in text.splitlines():
        head = re.match(r"^\[([^\]]+)\]", line)
        if head:
            section = head[1]
            continue
        entry = re.match(r"^([A-Za-z0-9_-]+)(?:\.workspace)? *=(.*)", line)
        if not entry or not section.endswith("dependencies") or "dev-dependencies" in section:
            continue
        names.add(entry[1].replace("-", "_"))
        target = re.search(r'path *= *"([^"]+)"', entry[2])
        edges.add(owners.get(os.path.normpath(os.path.join(os.path.dirname(path), target[1])), entry[1]) if target else entry[1])
    return names, edges


def sources(entry):
    seen, queue = set(), [entry]
    while queue:
        file = queue.pop()
        if file in seen or not os.path.isfile(file):
            continue
        seen.add(file)
        text = open(file, encoding="utf8", errors="replace").read()
        text = re.sub(r'#\[cfg\((?:test|all\(test[^\]]*|feature = "testkit")\)\]\s*(?:#\[[^\]]*\]\s*)*(?:pub(?:\([^)]*\))? )?(?:mod \w+;|mod \w+ \{.*?^\}|use [^;]+;)', "", text, flags=re.S | re.M)
        yield file, text
        for target in re.findall(r'path *= *"([^"]+\.rs)"', text) + re.findall(r'include!\("([^"]+\.rs)"\)', text):
            queue.append(os.path.normpath(os.path.join(os.path.dirname(file), target)))


pending, visited, gaps = list(sys.argv[1:]), set(), 0
while pending:
    name = pending.pop()
    if name in visited or name not in packages:
        continue
    visited.add(name)
    path, entry, text = packages[name]
    names, edges = declared(path, text)
    pending.extend(edges)
    for file, body in sources(entry):
        body = re.sub(r"//[^\n]*", "", body)
        local = set(re.findall(r"\b(?:mod|as) ([a-z_][a-z0-9_]*)", body))
        used = {match for match in re.findall(r"(?<![\w:$])(?:::)?([a-z][a-z0-9_]+)::", body) if match in crates}
        used |= {match for match in re.findall(r"\buse ([a-z][a-z0-9_]+) as ", body) if match in crates}
        for missing in sorted(used - names - local - {name.replace("-", "_")}):
            gaps += 1
            print(name, "lacks", missing, "in", os.path.relpath(file, root))
print(len(visited), "packages,", gaps, "gaps")
