"""🧾️ Finds dependencies a crate inherits with `workspace = true` although its workspace root does not declare them. With --apply it declares each at the root by the path of the one crate that has this name. The framework workspace is left out, because this check misreads its root. Exits 1 while any is left."""
import collections, os, re, sys

manifests, names = {}, collections.defaultdict(set)
for root in ("✏️s", "🌎️hub", "🧰️framework"):
    for folder, folders, files in os.walk(root):
        folders[:] = [name for name in folders if name not in ("node_modules", "target", ".cache", "🗑️generated")]
        if "Cargo.toml" in files:
            text = open(os.path.join(folder, "Cargo.toml"), encoding="utf8").read()
            manifests[folder] = text
            package = re.search(r'(?ms)^\[package\][^\[]*?^name\s*=\s*"([^"]+)"', text)
            if package:
                names[package.group(1)].add(folder)


def tables(text):
    for table in re.split(r"(?m)^\s*(?=\[)", text):
        head = re.match(r"\[([^\[\]]+)\]", table)
        if head:
            yield head.group(1).strip().replace('"', ""), table.split("\n", 1)[-1]


def declared(text):
    found = set()
    for head, body in tables(text):
        if head == "workspace.dependencies":
            found |= set(re.findall(r"(?m)^\s*\"?([\w-]+)\"?\s*(?:\.[\w-]+)*\s*=", body))
        elif head.startswith("workspace.dependencies."):
            found.add(head.split(".")[2])
    return found


def inherited(text):
    for head, body in tables(text):
        parts = head.split(".")
        if head.startswith("workspace"):
            continue
        if re.search(r"dependencies$", head):
            yield from re.findall(r"(?m)^\s*\"?([\w-]+)\"?\s*(?:\.workspace\s*=\s*true|=\s*\{[^}\n]*\bworkspace\s*=\s*true)", body)
        elif len(parts) > 1 and parts[-2].endswith("dependencies") and re.search(r"(?m)^\s*workspace\s*=\s*true", body):
            yield parts[-1]


repository = open("Cargo.toml", encoding="utf8").read()
roots = {folder for folder, text in manifests.items() if re.search(r"(?m)^\[workspace[\].]", text)}
missing = collections.defaultdict(set)
for folder, text in manifests.items():
    root = folder
    while root and root not in roots:
        root = os.path.dirname(root)
    known = declared(manifests[root] if root else repository)
    for name in inherited(text):
        if name not in known:
            missing[root].add((name, folder))
left = 0
for root, rows in sorted(missing.items()):
    if root == "🧰️framework":
        continue
    for name in sorted({name for name, _ in rows}):
        homes = names.get(name, set())
        print(root or ".", name, sorted(homes) if len(homes) == 1 else f"{len(homes)} crates", "used by", next(f for n, f in rows if n == name)[-90:])
        if "--apply" in sys.argv and root and len(homes) == 1:
            path = os.path.relpath(next(iter(homes)), root)
            with open(os.path.join(root, "Cargo.toml"), "a", encoding="utf8") as out:
                out.write(f'\n[workspace.dependencies.{name}]\npath = "{path}"\n')
        else:
            left += 1
sys.exit(bool(left))
