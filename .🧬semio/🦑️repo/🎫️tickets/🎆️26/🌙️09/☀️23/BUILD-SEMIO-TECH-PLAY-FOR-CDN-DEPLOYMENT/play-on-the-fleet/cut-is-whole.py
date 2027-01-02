"""🔍️ Asks of a source cut out of a laid copy whether each of its crates still finds every file it mounts: follows `mod`, `#[path]` and the include macros from the crate roots of the named crates and their path dependencies, by its own reading, independent of the cutter, and lists what the copy has and the cut lacks. Test-only mounts are listed apart. With `--fill` it copies what is lacking, test files too, with the small data files beside them. Usage: python3 -I cut-is-whole.py <laid copy> <cut> <crate folders file> [--fill]"""
import os, re, shutil, sys

fill = "--fill" in sys.argv
copy, cut, listed = [word for word in sys.argv[1:] if word != "--fill"]
folders = [line.split("\t")[1] for line in open(listed, encoding="utf8").read().splitlines() if "\t" in line]
norm, lacking, tests, seen = os.path.normpath, set(), set(), set()
MOUNT = re.compile(r'((?:#\[[^\]]*\]\s*)*)(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*(;|\{)')
INCLUDE = re.compile(r'include(?:_str|_bytes)?!\(\s*"([^"]+)"')


def plain(text):
    return re.sub(r"(?m)^\s*//.*$", "", text)


def visit(path, folder, test):
    """📖️ Reads one mounted file; `folder` is where its plain `mod x;` lie."""
    if (path, folder) in seen:
        return
    seen.add((path, folder))
    if not os.path.isfile(os.path.join(copy, path)):
        return
    if not os.path.isfile(os.path.join(cut, path)):
        (tests if test else lacking).add(path)
    if not path.endswith(".rs"):
        return
    text, here = plain(open(os.path.join(copy, path), encoding="utf8", errors="replace").read()), os.path.dirname(path)
    for name in INCLUDE.findall(text):
        visit(norm(os.path.join(here, name)), here, test)
    for attributes, name, kind in MOUNT.findall(text):
        aside = test or "cfg(test)" in attributes
        named = re.search(r'path\s*=\s*"([^"]+)"', attributes)
        if kind == "{":
            continue
        if named:
            goal = norm(os.path.join(here, named[1]))
            visit(goal, os.path.dirname(goal), aside)
        else:
            for goal, below in ((f"{folder}/{name}.rs", f"{folder}/{name}"), (f"{folder}/{name}/mod.rs", f"{folder}/{name}")):
                visit(norm(goal), norm(below), aside)


for folder in folders:
    manifest = open(os.path.join(copy, folder, "Cargo.toml"), encoding="utf8").read()
    lib = re.search(r'(?ms)^\[lib\][^\[]*?^path\s*=\s*"([^"]+)"', manifest)
    root = norm(os.path.join(folder, lib[1] if lib else "src/lib.rs"))
    visit(root, os.path.dirname(root), False)
print(len(folders), "crates,", len({path for path, _ in seen}), "files mounted, lacking", len(lacking), "| only for tests", len(tests))
for path in sorted(lacking)[:30]:
    print("  ", path)
if fill:
    added = set(lacking | tests)
    for folder in {os.path.dirname(path) for path in added}:
        added |= {f"{folder}/{name}" for name in os.listdir(os.path.join(copy, folder)) if name.endswith((".json", ".txt", ".csv", ".toml", ".wit")) and os.path.getsize(os.path.join(copy, folder, name)) < 2**20}
    added = {path for path in added if os.path.isfile(os.path.join(copy, path)) and not os.path.exists(os.path.join(cut, path))}
    for path in added:
        os.makedirs(os.path.dirname(os.path.join(cut, path)), exist_ok=True)
        shutil.copyfile(os.path.join(copy, path), os.path.join(cut, path))
    print("added", len(added), "files")
sys.exit(bool(lacking) and not fill)
