"""🚥️ Applies one group of exact replacements (`<group>.json`): `python3 -I convert.py <group>.json [--apply]`.

Without `--apply` it only reads and says what would not fit. Every replacement names its expected count, or `any` for every occurrence there is; a group is
applied whole or not at all. `crates` adds a path dependency on the outcome crate to a manifest and to the lock.
"""
import json, os, pathlib, re, sys

root = pathlib.Path.cwd()
CRATE = "semio-framework-repo-outcome"
HOME = root / "🧰️framework/🛍️products/🦑️repo/🔨️modules"
group = json.loads(pathlib.Path(sys.argv[1]).read_text(encoding="utf8"))
texts, problems = {}, []


def read(path):
    if path not in texts:
        texts[path] = path.read_text(encoding="utf8")
    return texts[path]


for edit in group["edits"]:
    path = HOME / edit["file"]
    text, count = read(path), edit.get("count", 1)
    if edit.get("whole"):
        lines = text.split("\n")
        hits = [at for at, line in enumerate(lines) if line == edit["old"]]
        if len(hits) == count:
            for at in hits:
                lines[at] = edit["new"]
            texts[path] = "\n".join(lines)
        elif lines.count(edit["new"]) < count:
            problems.append(f"{edit['file']}: {len(hits)} of {count} lines: {edit['old'].strip()[:100]!r}")
    elif count == "any" and edit["old"] in text:
        texts[path] = text.replace(edit["old"], edit["new"])
    elif text.count(edit["old"]) == count:
        texts[path] = text.replace(edit["old"], edit["new"])
    elif edit["new"] not in text:
        problems.append(f"{edit['file']}: {text.count(edit['old'])} of {count}: {edit['old'][:100]!r}")

lock_path = root / "Cargo.lock"
for manifest in group.get("crates", []):
    path = HOME / manifest
    text = read(path)
    if CRATE not in text:
        relative = os.path.relpath(HOME / "⌨️cli/🚥️outcome/📦️packages/🦀️rust", path.parent).replace(os.sep, "/")
        head = "[dependencies]\n"
        assert text.count(head) == 1, manifest
        texts[path] = text.replace(head, f'{head}{CRATE} = {{ path = "{relative}" }}\n')
    name = re.search(r'^name = "([^"]+)"', text, re.M)[1]
    lock = read(lock_path)
    block = re.search(rf'\[\[package\]\]\nname = "{re.escape(name)}"\nversion = "[^"]+"\ndependencies = \[\n(?P<rows>(?: "[^\n]+",\n)+)\]\n', lock)
    if block is None:
        problems.append(f"Cargo.lock: package {name}")
        continue
    rows = block["rows"].splitlines(keepends=True)
    if f' "{CRATE}",\n' not in rows:
        rows = sorted(rows + [f' "{CRATE}",\n'], key=lambda row: row.strip(' ",\n'))
        texts[lock_path] = lock[: block.start("rows")] + "".join(rows) + lock[block.end("rows") :]

if problems:
    print(*problems, sep="\n")
    sys.exit(1)
if "--apply" in sys.argv:
    for path, text in texts.items():
        if text != path.read_text(encoding="utf8"):
            path.write_text(text, encoding="utf8")
            print("wrote", path.relative_to(root))
else:
    print(f"fits: {len(group['edits'])} replacements, {len(group.get('crates', []))} manifests")
