"""Splits the drawing editor's largest test crate by area into four crates. `check` writes nothing; `apply` writes."""
import json
import os
import re
import sys

ROOT = os.path.abspath(__file__).split("/.🧬semio/")[0]
ARTIFACT = "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing"
EDITOR = f"{ARTIFACT}/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor"
TESTS = f"{EDITOR}/🧪️tests"
OLD = "semio-s-artifact-draw-drawing-editor-tests"
STEM = "semio-s-artifact-draw-drawing-editor"
ARCHIVE, GESTURE, COMMAND, SURFACE = (f"{STEM}-{area}-tests" for area in ("archive", "gesture", "command", "surface"))
CRATE = "📦️packages/🦀️rust"
WINDOW_CONFIG = "🎭️modes/✏️edit/🪟️windows/🖼️canvas/🎚️config/🧪️tests/🔬️window/🦀️.rs"
LAWS = {"gesture_laws": "✋️gesture-laws", "canvas_laws": "🖼️canvas-laws", "utility_laws": "🧰️utility-laws",
        "window_laws": "🪟️window-laws", "command_laws": "⌨️command-laws", "image_import_laws": "🖼️image-import-laws"}
HISTORY_LAW = 'semio_plugin::history_edit_acceptance_law!("draw", DrawingPlayApp, || semio_plugin::App { definition: create_drawing_app(), examples: Vec::new() }, "../../../../../../../../..");\n'
PARTS = [
    {"folder": "🍱️companion-4", "name": GESTURE, "unit": "🔬️unit-4", "laws": ["gesture_laws", "utility_laws"], "area": "gesture and utility laws, the fill laws among them"},
    {"folder": "🍛️companion-5", "name": COMMAND, "unit": "🔬️unit-5", "laws": ["command_laws", "image_import_laws"], "area": "command and image import laws and the history edit sweeps", "history": True},
    {"folder": "🍜️companion-6", "name": SURFACE, "unit": "🔬️unit-6", "laws": ["canvas_laws", "window_laws"], "area": "canvas, panel and window laws", "window_config": True},
]

files, removed, problems = {}, [], []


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


def create(path, body):
    if os.path.exists(f"{ROOT}/{path}"):
        problems.append(f"{path}: exists already")
    files[path] = body


def unit(title, laws, history=False, harness=True):
    body = f'//! 🔬️ {title}\n\n#[path = "../🔬️unit/🧬️prelude/🦀️.rs"]\npub mod prelude;\npub use prelude::context;\n'
    if harness:
        body += 'use prelude::*;\n\n#[path = "../🔬️unit/🧩️harness/🦀️.rs"]\nmod harness;\nuse harness::*;\n'
    if history:
        body += "\n" + HISTORY_LAW
    if laws:
        body += "\n" + "".join(f'#[path = "../🔬️unit/{LAWS[law]}/🦀️.rs"]\nmod {law};\n' for law in laws)
    return body


def root(title, mounts):
    return (f"//! 🥣️ {title}\n\n#![cfg(test)]\n#![recursion_limit = \"256\"]\n#![allow(unused_imports, dead_code)]\n\n"
            "use semio_framework_value_testing_allocator as _;\n\nextern crate semio_os_kernel as protocol;\nextern crate semio_os_kernel as store;\n\n" + mounts)


def mount(path, name):
    return f'#[path = "{path}"]\npub mod {name};\n'


def tests_of(path):
    with open(f"{ROOT}/{path}", encoding="utf-8") as source:
        lines = source.read().split("\n")
    names, pending = [], False
    for line in lines:
        stripped = line.strip()
        if re.match(r"#\[([\w:]*async_)?test\b", stripped) or stripped.endswith("::async_test]"):
            pending = True
        found = re.match(r"(pub(\([^)]*\))? )?(async )?fn (\w+)", stripped)
        if pending and found:
            names.append(found.group(4))
            pending = False
    return names


manifest = read(f"{TESTS}/🥣️companion/{CRATE}/Cargo.toml")
lock_path = f"{ARTIFACT}/Cargo.lock"
lock = read(lock_path)
lock_entry = re.search(rf'\[\[package\]\]\nname = "{OLD}"\n.*?\n\]\n', lock, re.S)
if lock_entry is None:
    problems.append(f"{lock_path}: no entry of {OLD}")
description = re.search(r'^description = ".*"$', manifest, re.M).group(0)

create(f"{TESTS}/🔬️unit-context/🦀️.rs", unit("The mounted drawing fixture context alone, for the archive-load law.", [], harness=False))
replace(f"{TESTS}/🥣️companion/🦀️.rs", '#[path = "../🔬️unit/🦀️.rs"]\npub mod unit_tests;\n', mount("../🔬️unit-context/🦀️.rs", "unit_tests"))
replace(f"{TESTS}/🥣️companion/🦀️.rs", mount(f"../../{WINDOW_CONFIG}", "window_ownership_tests"), "")
replace(f"{TESTS}/🥣️companion/🦀️.rs", "the shared unit context of the drawing editor (commands, envelopes, gestures, selection, pointer, nodes, canvas, utilities, windows, clipboard runtime) and the archive-load law", "the archive-load and check-in laws with their fixtures")
replace(f"{TESTS}/🥣️companion/{CRATE}/Cargo.toml", f'name = "{OLD}"', f'name = "{ARCHIVE}"')
replace(f"{TESTS}/🥣️companion/{CRATE}/Cargo.toml", description, f'description = "Companion test crate of semio-s-artifact-draw-drawing-editor: the archive-load and check-in laws with their fixtures"')
removed.append(f"{TESTS}/🔬️unit/🦀️.rs")

for part in PARTS:
    create(f"{TESTS}/{part['unit']}/🦀️.rs", unit(f"Drawing editor unit laws: {part['area']}, over the shared prelude and harness.", part["laws"], part.get("history", False)))
    mounts = mount(f"../{part['unit']}/🦀️.rs", "unit_tests")
    if part.get("window_config"):
        mounts += mount(f"../../{WINDOW_CONFIG}", "window_ownership_tests")
    create(f"{TESTS}/{part['folder']}/🦀️.rs", root(f"Companion test crate of `semio-s-artifact-draw-drawing-editor`: {part['area']}. The test files stay at their taxonomy nodes and are mounted here.", mounts))
    crate = manifest.replace(f'name = "{OLD}"', f'name = "{part["name"]}"').replace(description, f'description = "Companion test crate of semio-s-artifact-draw-drawing-editor: {part["area"]}"')
    create(f"{TESTS}/{part['folder']}/{CRATE}/Cargo.toml", crate)

member = '    "🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/{}/📦️packages/🦀️rust",\n'
replace(f"{ARTIFACT}/Cargo.toml", member.format("🥣️companion"), member.format("🥣️companion") + "".join(member.format(part["folder"]) for part in PARTS))

def placed(path, blocks, pattern, additions):
    """Removes nothing: inserts each addition before the first block whose name sorts after it."""
    source = read(path)
    for name, body in sorted(additions, reverse=True):
        later = [found for found in re.finditer(pattern, source) if found.group(1) > name]
        if not later:
            problems.append(f"{path}: no place for {name}")
            continue
        at = later[0].start()
        source = source[:at] + body + source[at:]
    files[path] = source


NEW = [ARCHIVE] + [part["name"] for part in PARTS]

if lock_entry is not None:
    replace(lock_path, lock_entry.group(0) + "\n", "")
    placed(lock_path, None, r'\[\[package\]\]\nname = "([^"]+)"\n', [(name, lock_entry.group(0).replace(f'name = "{OLD}"', f'name = "{name}"') + "\n") for name in NEW])

listing = f"{ARTIFACT}/📦️packages/🦀️rust/📋️native/🔣️.json"
entry = re.search(rf'    \{{\n      "name": "{OLD}",\n      "manifest": "[^"]*",\n      "check": true,\n      "test": true\n    \}},\n', read(listing))
if entry is None:
    problems.append(f"{listing}: no entry of {OLD}")
else:
    added = entry.group(0).replace(f'"{OLD}"', f'"{ARCHIVE}"') + "".join(entry.group(0).replace(f'"{OLD}"', f'"{part["name"]}"').replace("🥣️companion", part["folder"]) for part in PARTS)
    replace(listing, entry.group(0), added)

fixture = f"{ARTIFACT}/📦️packages/🦀️rust/📋️native/🧪️tests/🔣️.json"
replace(fixture, '"expectedPackages": 52,', f'"expectedPackages": {52 + len(PARTS)},')
replace(fixture, f'    "{OLD}",\n', "".join(f'    "{name}",\n' for name in NEW))

owners = "📋️build-owners.json"
owner = re.search(rf'    \{{\n      "name": "{OLD}",\n      "root": "[^"]*",\n      "manifest": "[^"]*",\n      "packages": \[\]\n    \}},\n', read(owners))
if owner is None:
    problems.append(f"{owners}: no entry of {OLD}")
else:
    replace(owners, owner.group(0), "")
    entries = [(ARCHIVE, owner.group(0).replace(f'"{OLD}"', f'"{ARCHIVE}"'))] + [(part["name"], owner.group(0).replace(f'"{OLD}"', f'"{part["name"]}"').replace("🥣️companion", part["folder"])) for part in PARTS]
    placed(owners, None, r'    \{\n      "name": "([^"]+)",\n      "root": ', entries)

dependencies = "🔒️dependencies.json"
old_manifest = f"{TESTS}/🥣️companion/{CRATE}/Cargo.toml"


def widened(found):
    indent, comma = found.group(1), found.group(2)
    return ",\n".join(f'{indent}"{path}"' for path in [old_manifest] + [f"{TESTS}/{part['folder']}/{CRATE}/Cargo.toml" for part in PARTS]) + comma


files[dependencies], widenings = re.subn(rf'^( +)"{re.escape(old_manifest)}"(,?)$', widened, read(dependencies), flags=re.M)
if not widenings:
    problems.append(f"{dependencies}: the manifest is not listed")

commands = f"{ARTIFACT}/🧪️tests/🔬️rust-package-commands/🟦️.ts"
replace(commands, f'"{OLD}", context.repoRoot, ["long", "--lib", "window_ownership_tests"', f'"{SURFACE}", context.repoRoot, ["long", "--lib", "window_ownership_tests"')

unit_file = read(f"{TESTS}/🔬️unit/🦀️.rs")
mounted_before = sorted(re.findall(r'^mod (\w+);$', unit_file, re.M))
mounted_after = sorted(law for part in PARTS for law in part["laws"])
if sorted(set(mounted_before) - {"harness"}) != mounted_after:
    problems.append(f"law modules before {mounted_before} and after {mounted_after} differ")
if HISTORY_LAW not in unit_file:
    problems.append("the history edit sweeps are invoked differently in the unit root")


def law_file(law):
    return f"{TESTS}/🔬️unit/{LAWS[law]}/🦀️.rs"


shared = [("archive_load_tests", f"{TESTS}/🔬️archive-load/🦀️.rs"), ("window_ownership_tests", f"{EDITOR}/{WINDOW_CONFIG}")]
before = [f"{module}::{name}" for module, path in shared for name in tests_of(path)]
before += [f"unit_tests::{law}::{name}" for law in mounted_before if law in LAWS for name in tests_of(law_file(law))]
per_crate = {ARCHIVE: [f"archive_load_tests::{name}" for name in tests_of(shared[0][1])]}
for part in PARTS:
    names = [f"unit_tests::{law}::{name}" for law in part["laws"] for name in tests_of(law_file(law))]
    if part.get("window_config"):
        names += [f"window_ownership_tests::{name}" for name in tests_of(shared[1][1])]
    per_crate[part["name"]] = names
after = [name for names in per_crate.values() for name in names]
if sorted(before) != sorted(after):
    problems.append(f"tests differ: lost {sorted(set(before) - set(after))}, new {sorted(set(after) - set(before))}")

mode = sys.argv[1] if len(sys.argv) > 1 else "check"
for crate, names in per_crate.items():
    print(f"{crate}: {len(names)} tests by name" + (" + the history edit sweeps of the law macro" if crate == COMMAND else ""))
print(f"before {len(before)}, after {len(after)}, both + the sweeps of the macro")
if mode == "names":
    print("\n".join(f"{crate} {name}" for crate, names in per_crate.items() for name in names))
if problems:
    print("\n".join(problems))
    sys.exit(1)
for path in (listing, fixture, owners, dependencies):
    json.loads(files[path])
if mode == "apply":
    for path, body in files.items():
        os.makedirs(os.path.dirname(f"{ROOT}/{path}"), exist_ok=True)
        with open(f"{ROOT}/{path}", "w", encoding="utf-8") as target:
            target.write(body)
    for path in removed:
        os.remove(f"{ROOT}/{path}")
    print(f"apply: wrote {len(files)} files, removed {len(removed)}")
else:
    print(f"check: every anchor matches, {len(files)} files read or new, {len(removed)} to remove")
