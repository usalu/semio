"""🔒️ Compares the dependency names in every manifest with the entries of a Cargo.lock, without running cargo: lock-consistency.py <Cargo.lock> [--fix]"""
import os, re, sys

lock_path, fix = sys.argv[1], "--fix" in sys.argv
name_of = lambda block: re.search(r'name = "(.*?)"', block)[1]


def manifest(path):
    text = open(path, encoding="utf-8").read()
    package = re.search(r'^\[package\]\n((?:(?!\[).*\n?)*)', text, re.M)
    name = package and re.search(r'^name\s*=\s*"(.*?)"', package[1], re.M)
    if not name:
        return None
    version = re.search(r'^version\s*=\s*"(.*?)"', package[1], re.M)
    dependencies, shipped, section, open_name = {}, set(), "", None
    for line in text.splitlines():
        header = re.match(r"\[+(.+?)\]+\s*$", line)
        if header:
            section, open_name = header[1], None
            table = re.search(r"(?:^|\.)(?:dev-|build-)?dependencies\.([\w-]+)$", section)
            if table:
                open_name = table[1]
                dependencies[open_name] = open_name
                "dev-dependencies" in section or shipped.add(open_name)
            continue
        if open_name and (alias := re.match(r'package\s*=\s*"(.*?)"', line)):
            dependencies[open_name] = alias[1]
        elif re.search(r"(?:^|\.)(?:dev-|build-)?dependencies$", section) and not section.startswith("workspace") and (entry := re.match(r'"?([\w-]+)"?(?:\.workspace)?\s*=(.*)', line)):
            alias = re.search(r'package\s*=\s*"(.*?)"', entry[2])
            dependencies[entry[1]] = alias[1] if alias else entry[1]
            "dev-dependencies" in section or re.search(r"optional\s*=\s*true", entry[2]) or shipped.add(entry[1])
    return name[1], version[1] if version else None, dependencies, shipped


manifests, aliases = {}, {}
for base in ["🧰️framework", "✏️s", "🌎️hub", "🏢️semio-tech", os.path.dirname(lock_path)]:
    for folder, folders, files in os.walk(base or "🧰️framework"):
        folders[:] = [f for f in folders if f not in {"node_modules", "target", ".git", ".cache", "🗑️generated"}]
        if "Cargo.toml" in files and (row := manifest(os.path.join(folder, "Cargo.toml"))):
            manifests[row[0]] = row
for workspace in ["Cargo.toml", "🧰️framework/Cargo.toml", os.path.join(os.path.dirname(lock_path), "Cargo.toml")]:
    text = open(workspace, encoding="utf-8").read()
    for row in re.finditer(r'^([\w-]+)\s*=.*package\s*=\s*"(.*?)"', text, re.M):
        aliases[row[1]] = row[2]
    for row in re.finditer(r'^\[workspace\.dependencies\.([\w-]+)\]\n(?:(?!\[).*\n)*?package\s*=\s*"(.*?)"', text, re.M):
        aliases[row[1]] = row[2]

head, *blocks = open(lock_path, encoding="utf-8").read().split("[[package]]")
locked = {name_of(b) for b in blocks}
wanted = {aliases.get(manifests[n][2][k], manifests[n][2][k]) for n in locked & manifests.keys() for k in manifests[n][3]}
while fix and (new := (wanted & manifests.keys()) - locked):
    for name in new:
        blocks.append(f'\nname = "{name}"\nversion = "{manifests[name][1] or "0.1.0"}"\n\n')
        locked.add(name)
        wanted |= {aliases.get(manifests[name][2][k], manifests[name][2][k]) for k in manifests[name][3]}
blocks = [b.rstrip("\n") + "\n\n" for b in blocks]
blocks.sort(key=name_of)
wrong = 0
for index, block in enumerate(blocks):
    name = name_of(block)
    if "\nsource = " in block or name not in manifests:
        continue
    have = {row.split(" ")[0]: row for row in re.findall(r'^ "(.*?)",', block, re.M)}
    known = {key: aliases.get(d, d) for key, d in manifests[name][2].items()}
    want = {known[key] for key in manifests[name][3]} | (have.keys() & set(known.values()))
    if have.keys() == want:
        continue
    wrong += 1
    print(name, "add", sorted(want - have.keys()), "drop", sorted(have.keys() - want), "unknown", sorted(want - locked))
    if fix and want <= locked:
        rows = sorted(have.get(d, d) for d in want)
        body = re.sub(r"\ndependencies = \[.*?\]\n", "\n", block, flags=re.S).rstrip("\n")
        blocks[index] = body + "\n" + ("dependencies = [\n" + "".join(f' "{r}",\n' for r in rows) + "]\n" if rows else "") + "\n"
print(lock_path[-60:], "packages", len(blocks), "different", wrong)
if fix and wrong:
    with open(lock_path + ".next", "w", encoding="utf-8") as target:
        target.write((head + "[[package]]" + "[[package]]".join(blocks)).rstrip("\n") + "\n")
    os.replace(lock_path + ".next", lock_path)
