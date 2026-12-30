"""📦️ Every dependency of every crate within reach of our locks exists: each `workspace = true` key is named by the crate's workspace manifest and each path dependency has its Cargo.toml. Catches a half-arrived batch of manifests in a second, without Cargo.
Usage: python3 manifest-completeness.py <root of the tree>"""
import glob, os, re, sys

root = os.path.abspath(sys.argv[1])
locks = [os.path.join(root, "🌎️hub", "Cargo.lock"), *(path for pattern in ("✏️s/🔌️plugins/🌊️flow/🧩️extensions/*/Cargo.lock", "✏️s/🔌️plugins/📖️playbook/🧩️extensions/*/Cargo.lock") for path in glob.glob(os.path.join(glob.escape(root), pattern)))]
reach = set()
for lock in locks:
    if os.path.exists(lock):
        for block in open(lock, encoding="utf-8").read().split("[[package]]")[1:]:
            if "\nsource = " not in block:
                reach.add(re.search(r'^name = "([^"]+)"', block, re.M)[1])


def sections(text):
    header, lines = "", []
    for line in text.splitlines():
        found = re.match(r"\s*\[+([^\[\]]+)\]+\s*(#.*)?$", line)
        if found:
            yield header, lines
            header, lines = found[1].strip(), []
        elif line.strip() and not line.lstrip().startswith("#"):
            lines.append(line.strip())
    yield header, lines


def dependencies(text, table):
    """📥️ Every `(key, specification)` below a table whose name matches `table`, inline or as its own sub-table."""
    for header, lines in sections(text):
        if re.fullmatch(table, header):
            for line in lines:
                found = re.match(r'"?([A-Za-z0-9_-]+)"?(\.workspace)?\s*=\s*(.*)', line)
                if found:
                    yield found[1], ("workspace = " if found[2] else "") + found[3]
        else:
            found = re.fullmatch(table + r'\."?([A-Za-z0-9_-]+)"?', header)
            if found:
                yield found[found.lastindex], " ".join(lines)


manifests, texts, keys = {}, {}, {}
for top in ("🧰️framework", "✏️s", "🌎️hub"):
    for directory, names, files in os.walk(os.path.join(root, top)):
        names[:] = [name for name in names if name not in ("node_modules", ".git", ".cache", "target", "🗑️generated")]
        if "Cargo.toml" in files:
            path = os.path.join(directory, "Cargo.toml")
            texts[path] = open(path, encoding="utf-8").read()
            found = re.search(r'^\[package\]\s*\n(?:(?!\[).*\n)*?name\s*=\s*"([^"]+)"', texts[path], re.M)
            if found:
                manifests.setdefault(found[1], []).append(path)


def workspace_of(manifest):
    named = re.search(r'^workspace\s*=\s*"([^"]+)"', texts[manifest], re.M)
    if named:
        return os.path.normpath(os.path.join(os.path.dirname(manifest), named[1], "Cargo.toml"))
    directory = os.path.dirname(manifest)
    while directory.startswith(root):
        path = os.path.join(directory, "Cargo.toml")
        if os.path.exists(path) and re.search(r"^\[workspace[\].]", texts.get(path) or open(path, encoding="utf-8").read(), re.M):
            return path
        directory = os.path.dirname(directory)
    return None


def workspace_keys(path):
    if path not in keys:
        text = texts.get(path) or (open(path, encoding="utf-8").read() if path and os.path.exists(path) else "")
        keys[path] = dict(dependencies(text, r"workspace\.dependencies"))
    return keys[path]


problems = []
for name in sorted(reach):
    for manifest in manifests.get(name, []):
        owner = workspace_of(manifest)
        for key, specification in dependencies(texts[manifest], r"(?:target\..+\.)?(?:dev-|build-)?dependencies"):
            base = os.path.dirname(manifest)
            if re.search(r"\bworkspace\s*=\s*true", specification):
                if key not in workspace_keys(owner):
                    problems.append(f"{os.path.relpath(manifest, root)}: `{key}` is not named by {os.path.relpath(owner, root) if owner else 'any workspace'}")
                    continue
                specification, base = workspace_keys(owner)[key], os.path.dirname(owner)
            path = re.search(r'\bpath\s*=\s*"([^"]+)"', specification)
            if path and not os.path.exists(os.path.join(base, path[1], "Cargo.toml")):
                problems.append(f"{os.path.relpath(manifest, root)}: path of `{key}` has no Cargo.toml: {path[1]}")
print("\n".join(problems))
print(f"[manifest-completeness] {len(reach)} packages in reach, {len(problems)} dependency without its target")
sys.exit(1 if problems else 0)
