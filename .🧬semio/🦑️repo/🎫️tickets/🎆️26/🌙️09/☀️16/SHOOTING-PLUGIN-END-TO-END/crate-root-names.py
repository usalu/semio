"""🧾️ Lists names that files of a Shooting crate take from `crate::` although the crate's root does not pass them on: every crate mounts files by path and re-exports a chosen list, so a new use compiles in one crate and fails in another. Non-test code only. Usage (repo root): python3 -I <this file>"""
import os, re

base = "✏️s/🔌️plugins/🎥️shooting"
mount = re.compile(r'((?:#\[[^\]]*\]\s*)*)(?:pub(?:\([a-z]+\))?\s+)?mod\s+(\w+)\s*(;|\{)')


def files(path, folder, text, seen):
    for match in mount.finditer(text):
        attributes, name, end = match.groups()
        if "cfg(test)" in attributes or end == "{":
            continue
        chosen = re.search(r'#\[path\s*=\s*"([^"]+)"\]', attributes)
        target = os.path.normpath(os.path.join(folder, chosen[1] if chosen else name + ".rs"))
        if os.path.isfile(target) and target not in seen and "🧪️tests/🔬️unit/🦀️.rs" not in target:
            seen[target] = open(target, encoding="utf8").read()
            files(target, os.path.dirname(target), seen[target], seen)
    return seen


for folder, folders, names in os.walk(base):
    folders[:] = [name for name in folders if name not in ("target", "node_modules")]
    if "Cargo.toml" not in names:
        continue
    manifest = open(os.path.join(folder, "Cargo.toml"), encoding="utf8").read()
    package, library = re.search(r'^name\s*=\s*"([^"]+)"', manifest, re.M), re.search(r'^\[lib\][^\[]*?^path\s*=\s*"([^"]+)"', manifest, re.M | re.S)
    if not package or not library:
        continue
    root = os.path.normpath(os.path.join(folder, library[1]))
    if not os.path.isfile(root):
        continue
    text = open(root, encoding="utf8").read()
    mounted = files(root, os.path.dirname(root), text, {})
    mirror = "".join(body for path, body in mounted.items() if "🪞️mirror" in path)
    offered = set(re.findall(r"\w+", text)) | set(re.findall(r"\b(?:mod|fn|struct|enum|const|macro_rules!)\s+(\w+)", mirror)) | set(re.findall(r"\w+", " ".join(re.findall(r"^pub use [^;]+;", mirror, re.M))))
    for path, body in mounted.items():
        used = set(re.findall(r"\bcrate::(\w+)\b(?!::)", body))
        for group in re.findall(r"\bcrate::\{([^{}]*)\}", body):
            used |= {part.strip().split(" ")[0].split("::")[0] for part in group.split(",") if part.strip()}
        lost = sorted(name for name in used if name not in offered and name != "self")
        if lost:
            print(package[1], "|", path[-90:], "|", ", ".join(lost))
