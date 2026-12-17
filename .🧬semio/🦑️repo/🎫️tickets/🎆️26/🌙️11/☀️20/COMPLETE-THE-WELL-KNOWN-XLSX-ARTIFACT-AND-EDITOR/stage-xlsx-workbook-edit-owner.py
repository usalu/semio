"""Stage the workbook edit-rule and command owner with its current Base facade."""
from hashlib import sha256
from pathlib import Path
import json
import os
import sys
import tomllib

ticket = Path(sys.argv[1])
standard = Path(sys.argv[2])
workspace = standard.parents[3]
editor = standard / "✏️editor"
rules = editor / "🧭️edit-rules"
package_at = Path("📦️packages/🦀️rust")
old_manifest = standard / package_at / "Cargo.toml"
workspace_manifest = workspace / "Cargo.toml"
old_root = editor / "🦀️.rs"
owner = rules / package_at
manifest = owner / "Cargo.toml"
assembly = owner / "🦀️.rs"
rules_source = rules / "🦀️.rs"
workbook_source = editor / "🎮️commands/workbook.rs"
name = "semio-s-artifact-stdio-xlsx-base-workbook-edit"

variant = sys.argv[3] if len(sys.argv) > 3 else "local"
assert variant in ("local", "coordinator")
output = ticket / "🗑️generated/workbook-edit-owner"
peer_inputs = output / "peer"
peer = {
    old_root: "d0abbb3db7fe0f315892be2cea489512c5bb4f474ab70ad567fd680291de3287",
    old_manifest: "bb2265cdc32907ed98d7c427049f7e1844c4165164954181dde128de81ff8f36",
    workspace_manifest: "9c6f2d6d529abfd661d0d7d4dd5f3d186c7d67eb5df6df5baeb685ab8228371d",
}

def read_bytes(path):
    if variant == "coordinator" and path in peer:
        digest = peer[path]
        data = (peer_inputs / digest).read_bytes()
        assert sha256(data).hexdigest() == digest, path
        return data
    return path.read_bytes()

def read(path):
    return read_bytes(path).decode()

def relative(target, anchor):
    return os.path.relpath(target, anchor).replace(os.sep, "/")

def change(text, before, after):
    assert text.count(before) == 1, before
    return text.replace(before, after, 1)

def dependency(line):
    if ' path = "' not in line:
        return line
    prefix, path = line.split(' path = "', 1)
    return prefix + ' path = "' + relative(old_manifest.parent / path.removesuffix('" }'), owner) + '" }'

old_manifest_text = read(old_manifest)
needs = [
    "semio-framework-value", "semio-plugin", "semio-s-artifact-stdio-contract",
    "semio-s-artifact-stdio-xlsx-base-commands", "semio-s-artifact-stdio-xlsx-base-inferences",
    "semio-s-artifact-stdio-xlsx-base-model", "semio-s-artifact-stdio-xlsx-base-mutations",
    "semio-s-artifact-stdio-xml", "semio-s-artifact-stdio-zip", "semio-ui-locale",
]
source = f'''[package]
workspace = "{relative(workspace, owner)}"
name = "{name}"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
description = "🧭️ Workbook structural edit rules and worksheet commands."

[package.metadata.semio]
role = "artifact"

[lints]
workspace = true

[lib]
path = "🦀️.rs"

[dependencies]
''' + "\n".join(dependency(next(line for line in old_manifest_text.splitlines() if line.startswith(key + " = ")))
                 for key in needs) + "\n"
parsed = tomllib.loads(source)
assert set(parsed["dependencies"]) == set(needs)
assert (owner / parsed["package"]["workspace"]).resolve() == workspace.resolve()
for dependency_name, spec in parsed["dependencies"].items():
    if "path" in spec:
        resolved = (owner / spec["path"] / "Cargo.toml").resolve()
        assert tomllib.loads(resolved.read_text())["package"]["name"] == dependency_name

owner_root = '''//! 🧭️ Workbook structural edit rules, worksheet commands, and localized faults.

use semio_s_artifact_stdio_xlsx_base_commands::XlsxEditorCommand;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::XlsxMutation;
use semio_ui_locale::Locale;

#[path = "../../🦀️.rs"]
pub mod edit_rules;
#[path = "../../../🎮️commands/workbook.rs"]
pub mod workbook_commands;
'''
facade = change(read(old_root), '#[path = "🧭️edit-rules/🦀️.rs"]\npub mod edit_rules;',
    'pub use semio_s_artifact_stdio_xlsx_base_workbook_edit::edit_rules;')
facade = change(facade, '#[path = "🎮️commands/workbook.rs"]\npub mod workbook_commands;',
    'pub use semio_s_artifact_stdio_xlsx_base_workbook_edit::workbook_commands;')
commands = '    "' + (editor / "🎮️commands" / package_at).relative_to(workspace).as_posix() + '",'
member = '    "' + owner.relative_to(workspace).as_posix() + '",'
workspace_changed = change(read(workspace_manifest), commands, commands + "\n" + member)
rules_changed = read(rules_source)
for constant in ("CLIPBOARD_DISJOINT_SELECTION", "CLIPBOARD_DISJOINT_SELECTION_EN"):
    rules_changed = change(rules_changed, f"pub(super) const {constant}:", f"pub const {constant}:")
workbook = change(read(workbook_source), "pub(super) fn plan(", "pub fn plan(")
base_manifest = change(old_manifest_text, "[dependencies]\n",
    f'[dependencies]\n{name} = {{ path = "{relative(owner, old_manifest.parent)}" }}\n')
changes = {
    old_root: facade, old_manifest: base_manifest, rules_source: rules_changed,
    workbook_source: workbook, workspace_manifest: workspace_changed, manifest: source, assembly: owner_root,
}
if variant == "coordinator":
    output = output / variant
output.mkdir(exist_ok=True)
paths = {}
for path, candidate in changes.items():
    original = read_bytes(path) if path.exists() else None
    if path in (manifest, assembly):
        assert original is None, path
    assert len(str(path.resolve()).encode("utf-16-le")) // 2 <= 256, path
    old = sha256(original).hexdigest() if original is not None else None
    digest = sha256(candidate.encode()).hexdigest()
    assert old != digest, path
    if old is not None:
        (output / old).write_bytes(original)
    (output / digest).write_text(candidate)
    paths[path.as_posix()] = {"base": old, "candidate": digest}
(output / "paths.json").write_text(json.dumps(paths, ensure_ascii=False, indent=2) + "\n")
print(f"{len(paths)} exact paths staged for workbook edit ownership")
