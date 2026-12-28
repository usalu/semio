"""Names the four split drawing editor test crates by what they hold, on top of the applied split. `check` writes nothing; `apply` writes."""
import json
import os
import re
import sys

ROOT = os.path.abspath(__file__).split("/.🧬semio/")[0]
ARTIFACT = "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing"
TESTS = f"{ARTIFACT}/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests"
STEM = "semio-s-artifact-draw-drawing-editor"
CRATE = "📦️packages/🦀️rust/Cargo.toml"
NAMES = {f"{STEM}-tests": (f"{STEM}-archive-tests", "🥣️companion"), f"{STEM}-tests-4": (f"{STEM}-gesture-tests", "🍱️companion-4"),
         f"{STEM}-tests-5": (f"{STEM}-command-tests", "🍛️companion-5"), f"{STEM}-tests-6": (f"{STEM}-surface-tests", "🍜️companion-6")}
files, problems = {}, []


def read(path):
    if path not in files:
        with open(f"{ROOT}/{path}", encoding="utf-8") as source:
            files[path] = source.read()
    return files[path]


def replace(path, old, new):
    source = read(path)
    if source.count(old) != 1:
        problems.append(f"{path}: {source.count(old)} times {old[:90]!r}")
        return
    files[path] = source.replace(old, new)


def moved(path, pattern, block):
    """Renames each old block and puts it before the first block whose name sorts after the new one."""
    taken = []
    for old, (new, _) in NAMES.items():
        found = re.search(block.format(name=re.escape(old)), read(path), re.S)
        if found is None:
            problems.append(f"{path}: no entry of {old}")
            continue
        files[path] = files[path].replace(found.group(0), "", 1)
        taken.append((new, found.group(0).replace(f'"{old}"', f'"{new}"')))
    for new, body in sorted(taken, reverse=True):
        later = [found for found in re.finditer(pattern, files[path]) if found.group(1) > new]
        if not later:
            problems.append(f"{path}: no place for {new}")
            continue
        files[path] = files[path][:later[0].start()] + body + files[path][later[0].start():]


for old, (new, folder) in NAMES.items():
    replace(f"{TESTS}/{folder}/{CRATE}", f'name = "{old}"', f'name = "{new}"')

moved(f"{ARTIFACT}/Cargo.lock", r'\[\[package\]\]\nname = "([^"]+)"\n', r'\[\[package\]\]\nname = "{name}"\n.*?\n\]\n\n')
moved("📋️build-owners.json", r'    \{\n      "name": "([^"]+)",\n      "root": ', r'    \{{\n      "name": "{name}",\n      "root": "[^"]*",\n      "manifest": "[^"]*",\n      "packages": \[\]\n    \}},\n')

listing = f"{ARTIFACT}/📦️packages/🦀️rust/📋️native/🔣️.json"
fixture = f"{ARTIFACT}/📦️packages/🦀️rust/📋️native/🧪️tests/🔣️.json"
for old, (new, _) in NAMES.items():
    replace(listing, f'"name": "{old}",', f'"name": "{new}",')
    replace(fixture, f'    "{old}",\n', f'    "{new}",\n')

commands = f"{ARTIFACT}/🧪️tests/🔬️rust-package-commands/🟦️.ts"
replace(commands, f'"{STEM}-tests", context.repoRoot, ["long", "--lib", "window_ownership_tests"', f'"{STEM}-surface-tests", context.repoRoot, ["long", "--lib", "window_ownership_tests"')

dependencies = "🔒️dependencies.json"
first = f"{TESTS}/🥣️companion/{CRATE}"


def widened(found):
    indent, comma = found.group(1), found.group(2)
    return ",\n".join(f'{indent}"{TESTS}/{folder}/{CRATE}"' for _, folder in NAMES.values()) + comma


files[dependencies], widenings = re.subn(rf'^( +)"{re.escape(first)}"(,?)$', widened, read(dependencies), flags=re.M)
if not widenings:
    problems.append(f"{dependencies}: the manifest is not listed")

if problems:
    print("\n".join(problems))
    sys.exit(1)
for path in (listing, fixture, "📋️build-owners.json", dependencies):
    json.loads(files[path])
if len(sys.argv) > 1 and sys.argv[1] == "apply":
    for path, body in files.items():
        with open(f"{ROOT}/{path}", "w", encoding="utf-8") as target:
            target.write(body)
    print(f"apply: wrote {len(files)} files")
else:
    print(f"check: every anchor matches, {len(files)} files would change, {widenings} dependency lists widened")
