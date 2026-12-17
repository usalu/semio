"""Stage the worksheet XML support crate and its lock graph without editing source files."""
from difflib import unified_diff
from hashlib import sha256
from pathlib import Path
import json
import os
import re
import sys
import tarfile
import tomllib

ticket = Path(sys.argv[1])
standard = Path(sys.argv[2])
variant = sys.argv[3] if len(sys.argv) > 3 else None
assert variant in (None, "peer")
workspace = standard.parents[3]
inferences = standard / "🧬️schema" / "💡️inferences"
package = Path("📦️packages/🦀️rust")
old_manifest = inferences / package / "Cargo.toml"
old_root = inferences / package / "🦀️.rs"
xml_root = inferences / "🌿️worksheet-xml"
xml_manifest = xml_root / package / "Cargo.toml"
xml_entry = xml_root / "🦀️.rs"
artifact_name = "semio-s-artifact-stdio-xlsx-base-"
inference_name = artifact_name + "inferences"
xml_name = artifact_name + "worksheet-xml"
diff_name = "semio-framework-mutation-diff"
dependencies = [diff_name, artifact_name + "model", "semio-s-artifact-stdio-xml", "semio-s-artifact-stdio-zip"]
teams = Path("✏️s/🔌️plugins")
lockfiles = [
    Path("🌎️hub/Cargo.lock"),
    workspace / "Cargo.lock",
    teams / "🏛️architect/🏭️bridge/Cargo.lock",
    teams / "🏛️architect/🗿️artifacts/🏛️program/Cargo.lock",
    teams / "📋️forms/🗿️artifacts/📋️forms/Cargo.lock",
    teams / "🌿️vcs/🗿️artifacts/🌿️vcs/Cargo.lock",
    teams / "🎪️demonstrator/🏭️bridge/Cargo.lock",
    teams / "🎪️demonstrator/🗿️artifacts/🎪️playground/Cargo.lock",
]
assembly = {
    "🧮️cell-nodes": "cell_nodes",
    "📐️cell-placement": "cell_placement",
    "🌿️xml-edits": "xml_edits",
    "📚️inventory": "inventory",
}
before = {}
after = {}
if variant == "peer":
    generated = ticket / "🗑️generated"
    receipt = json.loads((generated / "split-peer-fold.json").read_text())
    with tarfile.open(generated / "split-peer.tar.gz") as archive:
        for record in receipt["rows"]:
            path = Path(record["path"])
            assert sha256(path.read_bytes()).hexdigest() == record["local"], f"local source changed: {path}"
            digest = record["store"]["sha256"]
            if digest != record["local"]:
                payload = archive.extractfile(digest).read()
                assert sha256(payload).hexdigest() == digest
                before[path] = payload.decode()


def read(path):
    if path not in before:
        before[path] = path.read_bytes().decode() if path.exists() else None
    return before[path]

def replace_once(text, previous, following):
    assert text.count(previous) == 1, previous
    return text.replace(previous, following, 1)

facade = read(old_root)
for slug, module in assembly.items():
    facade = replace_once(facade, f'                        #[path = "../../{slug}/🦀️.rs"]\n                        pub mod {module};\n', "")
insertion = "                        #[path = \"../../🧮️array-edit/🦀️.rs\"]"
facade = replace_once(facade, insertion, "                        pub use semio_s_artifact_stdio_xlsx_base_worksheet_xml::{cell_nodes, cell_placement, inventory, xml_edits};\n" + insertion)
after[old_root] = facade

manifest = read(old_manifest)
mutation_diff = re.search(rf"^{diff_name} = .+$", manifest, re.MULTILINE).group()
anchor = f'{artifact_name}scratch-growth = {{ path = "../../💾️scratch/📦️packages/🦀️rust" }}'
after[old_manifest] = replace_once(replace_once(manifest, mutation_diff + "\n", ""), anchor, anchor + f'\n{xml_name} = {{ path = "../../🌿️worksheet-xml/📦️packages/🦀️rust" }}')
workspace_manifest = workspace / "Cargo.toml"
inference_member = f'    "{(inferences / package).relative_to(workspace).as_posix()}",'
xml_member = f'    "{(xml_root / package).relative_to(workspace).as_posix()}",'
after[workspace_manifest] = replace_once(read(workspace_manifest), inference_member, inference_member + "\n" + xml_member)

framework_path = Path("🧰️framework/🔨️modules/📡️replication/🎮️mutation/🔺️diff/📦️packages/🦀️rust")
dep_lines = [f'{diff_name} = {{ path = "{os.path.relpath(framework_path, xml_manifest.parent).replace(os.sep, "/")}" }}']
dep_lines += [f"{name} = {{ workspace = true }}" for name in dependencies[1:]]
workspace_relative = os.path.relpath(workspace, xml_manifest.parent).replace(os.sep, "/")
after[xml_manifest] = f'''[package]
workspace = "{workspace_relative}"
name = "{xml_name}"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
description = "🌿️ SpreadsheetML worksheet structure and physical XML edit helpers."

[package.metadata.semio]
role = "artifact"

[lints]
workspace = true

[lib]
path = "../../🦀️.rs"

[dependencies]
''' + "\n".join(dep_lines) + "\n"
after[xml_entry] = "//! 🌿️ SpreadsheetML worksheet structure and physical XML edit helpers.\n\n" + "\n".join(
    f'#[path = "{slug}/🦀️.rs"]\npub mod {module};' for slug, module in assembly.items()
) + "\n"
for slug in assembly:
    for source in sorted((inferences / slug).rglob("*.rs")):
        target = xml_root / source.relative_to(inferences)
        after[target] = read(source).rstrip("\n") + "\n"
        after[source] = None

package_head = re.compile(r'^\[\[package\]\]\nname = "([^"]+)"\n', re.MULTILINE)
for path in lockfiles:
    original = read(path)
    entries = list(package_head.finditer(original))
    own, = [index for index, entry in enumerate(entries) if entry.group(1) == inference_name]
    assert all(entry.group(1) != xml_name for entry in entries), path
    start, stop = entries[own].start(), entries[own + 1].start()
    package_text = original[start:stop]
    line = f' "{diff_name}",\n'
    version = re.search(r'^version = "([^"]+)"$', package_text, re.MULTILINE).group(1)
    assert 'source = ' not in package_text, path
    end = f' "{artifact_name}scratch-growth",\n'
    if end not in package_text:
        end = f' "{artifact_name}model",\n'
    replacement = replace_once(replace_once(package_text, line, ""), end, end + f' "{xml_name}",\n')
    assert replacement.endswith("\n\n")
    new_package = f'[[package]]\nname = "{xml_name}"\nversion = "{version}"\ndependencies = [\n'
    new_package += "".join(f' "{name}",\n' for name in dependencies) + "]\n\n"
    position = next(entry.start() for entry in entries if entry.group(1) > xml_name)
    assert stop <= position
    result = original[:start] + replacement + original[stop:position] + new_package + original[position:]
    original_graph = tomllib.loads(original)
    graph = tomllib.loads(result)
    from copy import deepcopy
    expected = deepcopy(original_graph)
    own_entry = expected["package"][own]
    own_entry["dependencies"] = sorted([d for d in own_entry["dependencies"] if d != diff_name] + [xml_name])
    expected["package"].insert(sum(entry.start() < position for entry in entries),
        {"name": xml_name, "version": version, "dependencies": dependencies})
    assert graph == expected, path
    after[path] = result

stage = ticket / "🗑️generated" / "worksheet-xml"
if variant is not None:
    stage = stage / variant
stage.mkdir(parents=True, exist_ok=True)
payloads = stage / "blobs"
payloads.mkdir(exist_ok=True)
patch = []
items = {}
for path, candidate in sorted(after.items()):
    assert len(str(path.resolve()).encode("utf-16-le")) // 2 <= 256, path
    original = read(path)
    if path.is_relative_to(xml_root):
        assert original is None, f"new crate path already exists: {path}"
    assert original != candidate, path
    previous = sha256(original.encode()).hexdigest() if original is not None else None
    following = sha256(candidate.encode()).hexdigest() if candidate is not None else None
    if following is not None:
        (payloads / following).write_bytes(candidate.encode())
    items[path.as_posix()] = {"base": previous, "candidate": following}
    patch += unified_diff(original.splitlines(keepends=True) if original is not None else [],
        candidate.splitlines(keepends=True) if candidate is not None else [],
        f"a/{path.as_posix()}" if original is not None else "/dev/null",
        f"b/{path.as_posix()}" if candidate is not None else "/dev/null")
(stage / "paths.json").write_text(json.dumps(items, ensure_ascii=False, indent=2) + "\n")
(stage / "worksheet-xml.patch").write_text("".join(patch))
print(f"{len(items)} staged changes, {len(lockfiles)} verified lock graph deltas")
