"""🔏️ Lists the Cargo.lock files whose entry for a recently changed crate lacks a dependency its manifest declares.

Usage: python3 stale-locks.py <repository root> <minutes>
"""
import os, re, sys, time

root, minutes = os.path.abspath(sys.argv[1]), float(sys.argv[2])
skip = {"node_modules", "target", ".git", ".cache", "🗑️generated"}
manifests, locks = [], [path for path in [os.path.join(root, "Cargo.lock")] if os.path.exists(path)]
for folder in ("✏️s", "🧰️framework", "🌎️hub"):
    for directory, names, files in os.walk(os.path.join(root, folder)):
        names[:] = [n for n in names if n not in skip]
        if "Cargo.toml" in files and time.time() - os.path.getmtime(os.path.join(directory, "Cargo.toml")) < minutes * 60:
            manifests.append(os.path.join(directory, "Cargo.toml"))
        if "Cargo.lock" in files:
            locks.append(os.path.join(directory, "Cargo.lock"))


def declared(path):
    text, name, section, found = open(path, encoding="utf8").read(), None, "", set()
    for line in text.splitlines():
        head = re.match(r"\s*\[([^\]]+)\]", line)
        if head:
            section = head[1].strip()
            table = re.match(r"(?:target\..*\.)?(?:build-)?dependencies\.(.+)$", section)
            if table:
                found.add(table[1].strip("\"'"))
            continue
        pair = re.match(r"\s*([A-Za-z0-9_\-\"']+)(?:\.workspace)?\s*=\s*(.*)", line)
        if not pair:
            continue
        key, value = pair[1].strip("\"'"), pair[2]
        if section == "package" and key == "name":
            name = value.strip().strip("\"'")
        elif re.search(r"(^|\.)(build-)?dependencies$", section) and not section.startswith("workspace"):
            renamed = re.search(r"package\s*=\s*\"([^\"]+)\"", value)
            found.add(renamed[1] if renamed else key)
    return name, found


aliases = {}
for workspace in locks:
    toml = os.path.join(os.path.dirname(workspace), "Cargo.toml")
    if os.path.exists(toml):
        for key, name in re.findall(r'^([A-Za-z0-9_-]+)\s*=\s*\{[^\n]*package\s*=\s*"([^"]+)"', open(toml, encoding="utf8").read(), re.M):
            aliases[key] = name
changed = {name: (deps, path) for name, deps, path in ((*declared(p), p) for p in manifests) if name}
stale = {}
for lock in locks:
    for block in open(lock, encoding="utf8").read().split("[[package]]")[1:]:
        name = re.search(r'name = "([^"]+)"', block)[1]
        if name not in changed or 'source = "' in block:
            continue
        listed = re.search(r"dependencies = \[(.*?)\]", block, re.S)
        have = {entry.split(" ")[0] for entry in re.findall(r'"([^"]+)"', listed[1])} if listed else set()
        missing = {aliases.get(entry, entry) for entry in changed[name][0]} - have - {name}
        extra = set()
        if missing or extra:
            stale.setdefault(os.path.relpath(lock, root), []).append((name, sorted(missing), sorted(extra)))
for lock, rows in sorted(stale.items()):
    print(lock)
    for name, missing, extra in rows:
        print("   ", name, "missing", missing, "extra", extra)
print(len(changed), "changed crates,", len(locks), "locks,", len(stale), "stale")
