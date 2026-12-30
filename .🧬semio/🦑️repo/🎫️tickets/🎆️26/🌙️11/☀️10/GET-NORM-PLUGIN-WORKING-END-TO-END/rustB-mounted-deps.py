"""🔗️ Norm crates whose mounted files name the compliance crate without depending on it; reading only.

`python3 -I rustB-mounted-deps.py` from the repository root.
"""
import os, re, sys

HERE = os.path.dirname(os.path.abspath(__file__))
TOOL = open(os.path.join(HERE, "rustB-names.py"), encoding="utf-8").read()
sys.argv = sys.argv[:1]
exec(TOOL[:TOOL.index('print(f"packages ')])
NEEDED = "semio-s-plugin-norm-compliance"
USE = re.compile(r"\bsemio_s_plugin_norm_compliance\b|(?<![\w:.])(?:german_number|german_formula)\b")


def modules(module):
    yield module
    for child in module.children.values():
        yield from modules(child)


def tested(module):
    return any(getattr(m, "test", False) for m in module.ancestors())


found = {}
for name, package in sorted(PACKAGES.items()):
    if not package["dir"].startswith(NORM) or not package["lib"]:
        continue
    declared = open(os.path.join(package["dir"], "Cargo.toml"), encoding="utf-8").read()
    sections = {s.split("]")[0]: s for s in re.split(r"(?m)^\[", declared)}
    holds = lambda key: re.search(rf"(?m)^{NEEDED}(?:\.workspace)?\s*=|package\s*=\s*\"{NEEDED}\"", sections.get(key, "")) is not None
    normal, dev = holds("dependencies"), holds("dev-dependencies")
    if name == NEEDED or normal:
        continue
    for root in [None, *package["tests"]]:
        for module in modules(crate(name, root)):
            source = getattr(module, "source", "")
            hit = USE.search(source)
            if not hit or "semio_s_plugin_norm_compliance" not in hit.group(0) and (re.search(rf"\bfn\s+{hit.group(0)}\b", source) or module.items.get(hit.group(0))):
                continue
            test = root is not None or tested(module)
            if test and dev:
                continue
            line = source.count("\n", 0, hit.start()) + 1
            found.setdefault((name, os.path.relpath(module.file, NORM)), ("test" if test else "lib", hit.group(0), line))
for (name, path), (kind, word, line) in sorted(found.items(), key=lambda x: (not x[0][1].startswith("🗿️artifacts/🪵️en1995"), x[0][1])):
    print(kind, name, path, word, line)
print(f"{len(found)} hits")
