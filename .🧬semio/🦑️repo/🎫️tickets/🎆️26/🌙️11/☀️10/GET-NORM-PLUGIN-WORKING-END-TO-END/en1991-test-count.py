"""🧮 Counts the Rust tests every target of the EN 1991 workspace reaches, from `cargo metadata` JSON: `en1991-test-count.py <metadata.json> <norm folder>`."""
import json, pathlib, re, sys

ATTRIBUTE = re.compile(r"^\s*#\[\s*(?:[\w:]+::)?(?:test|async_test)\b[^\]]*\]", re.M)
MODULE = re.compile(r"((?:^[ \t]*#\[[^\n]*\][ \t]*\n)*)^[ \t]*(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*([;{])", re.M)
INCLUDE = re.compile(r'include!\(\s*"([^"]+)"\s*\)')
PATH = re.compile(r'path\s*=\s*"([^"]+)"')


def walk(file, root, seen):
    file = file.resolve()
    if file in seen or not file.is_file():
        return
    text = file.read_text(encoding="utf-8")
    seen[file] = len(ATTRIBUTE.findall(text))
    owner = file.parent if root or file.name in ("mod.rs", "🦀️.rs") else file.parent / file.stem
    for attributes, name, end in MODULE.findall(text):
        given = PATH.search(attributes)
        if given:
            walk(file.parent / given[1], False, seen)
        elif end == ";":
            for candidate in (owner / f"{name}.rs", owner / name / "mod.rs"):
                walk(candidate, False, seen)
    for given in INCLUDE.findall(text):
        walk(file.parent / given, False, seen)


def main():
    line = next(l for l in open(sys.argv[1], encoding="utf-8") if l.startswith('{"packages"'))
    folder = pathlib.Path(sys.argv[2]).resolve()
    reached, total = set(), 0
    for package in sorted(json.loads(line)["packages"], key=lambda p: p["name"]):
        if "norm-en1991" not in package["name"]:
            continue
        for target in package["targets"]:
            seen = {}
            walk(pathlib.Path(target["src_path"]), True, seen)
            reached |= set(seen)
            count = sum(seen.values())
            total += count if target["test"] else 0
            if count:
                print(f"{package['name']}\t{target['kind'][0]}\t{target['name']}\t{count if target['test'] else 'off:' + str(count)}\t{','.join(target.get('required-features', []))}")
    print(f"total\t\t\t{total}")
    for file in sorted(folder.rglob("*.rs")):
        count = len(ATTRIBUTE.findall(file.read_text(encoding="utf-8")))
        if count and file.resolve() not in reached:
            print(f"unreached\t{count}\t{file.relative_to(folder)}")


main()
