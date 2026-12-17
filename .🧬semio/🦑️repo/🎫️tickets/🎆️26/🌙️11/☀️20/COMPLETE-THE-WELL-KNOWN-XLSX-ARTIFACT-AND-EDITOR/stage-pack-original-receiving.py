"""Prepare the Pack original receiving boundary around compact span custody."""
from hashlib import sha256
from pathlib import Path
import json
import os
import tomllib
import re
import sys

ticket = Path(sys.argv[1])
generated = ticket / "🗑️generated"
pd = generated / "pd" / "tree"
pack = Path("🧰️framework/🔨️modules/🎒️pack/🔤️json")
package = Path("📦️packages/🦀️rust")
workspace = Path("🧰️framework/Cargo.toml")
receiving = pack / "📥️decode/🧳️receiving"
body = receiving / "🦀️.rs"
tests = receiving / "🧪️tests/🦀️.rs"
owner_test = receiving / "🧪️tests/🔬️owner/🦀️.rs"
extra_test = receiving / "🧪️tests/🧰️support/🔐️authorities/🦀️.rs"
new_crate = receiving / package / "Cargo.toml"
pack_manifest = pack / package / "Cargo.toml"
name = "semio-framework-pack-json-original-receiving"
pack_root = pack / "🦀️.rs"
span_file = pack / "🔤️lexer/original-json-value.rs"
old_facade = (pd / pack_root).read_text()
normal_dependencies = [
    "semio-framework-pack-json-core",
    "semio-framework-value",
    "semio-framework-value-factory",
    "semio-framework-value-native-owned",
    "semio-framework-value-native-receiving-original",
]
dev_dependencies = [
    "base64", "semio-framework-value-testing-admission", "semio-framework-value-testing-allocator",
    "serde", "serde_json",
]

def replace_once(text, previous, following):
    assert text.count(previous) == 1, previous
    return text.replace(previous, following, 1)

def relative(target, anchor):
    return os.path.relpath(target, anchor).replace(os.sep, "/")

def manifest_line(key, origin):
    original = next(row for row in (pd / pack_manifest).read_text().splitlines() if row.startswith(f"{key} = "))
    prefix = f'{key} = {{ path = "'
    if not original.startswith(prefix):
        return original
    path = original.removeprefix(prefix).removesuffix('" }')
    return prefix + relative(origin.parent / path, new_crate.parent) + '" }'

def collect_dependencies(keys):
    return "\n".join(manifest_line(key, pack_manifest) for key in keys) + "\n"

extra_source = extra_test.read_text()
assert "semio_framework_trace" not in extra_source and "semio_framework_value_shared_issuance" not in extra_source
manifest = f'''[package]
workspace = "{relative(workspace.parent, new_crate.parent)}"
name = "{name}"
version = "0.1.0"
edition = "2021"
rust-version.workspace = true
description = "📥️ Original JSON receiving under retained source and allocation authority."

[package.metadata.semio]
role = "framework"

[lints]
workspace = true

[lib]
path = "../../🦀️.rs"

[dependencies]
''' + collect_dependencies(normal_dependencies) + "\n[dev-dependencies]\n" + collect_dependencies(dev_dependencies)
manifest += '\n[[test]]\nname = "original-json-owner"\npath = "../../🧪️tests/🔬️owner/🦀️.rs"\n'

base_manifests = tomllib.loads(manifest)
assert base_manifests["package"]["name"] == name
for key, spec in (base_manifests["dependencies"] | base_manifests["dev-dependencies"]).items():
    if isinstance(spec, dict) and "path" in spec:
        dep = (new_crate.parent / spec["path"] / "Cargo.toml").resolve()
        assert tomllib.loads(dep.read_text())["package"]["name"] == key

old_decl = '#[path="📥️decode/🧳️receiving/🦀️.rs"]\npub mod original_receiving;'
root = replace_once(old_facade, old_decl, f'pub use {name.replace("-", "_")} as original_receiving;')
export = "pub use original_json_value::{ArrayStep, IssuedValueSpan, OriginalJsonArray, OriginalJsonString, StringValueStep};"
root = replace_once(root, export, export + "\npub use original_json_value::span_batch::{OriginalSpanBatch, SpanBatchAppend};")
staged_pack_manifest = (pd / pack_manifest).read_text()
entry = f'{name} = {{ path = "{relative(new_crate.parent, pack_manifest.parent)}" }}\n'
staged_pack_manifest = replace_once(staged_pack_manifest, "[dependencies]\n", "[dependencies]\n" + entry)
staged_pack_manifest, removed = re.subn(r'^\[\[test\]\]\nname = "original-json-owner"\npath = "[^"]+"\n(?:\n)?',
    "", staged_pack_manifest, flags=re.MULTILINE)
assert removed == 1
anchor = '    "🔨️modules/🎒️pack/🔤️json/📥️decode/🧳️receiving/🫴️unique/📦️packages/🦀️rust",'
new_line = '    "' + new_crate.parent.relative_to(workspace.parent).as_posix() + '",'
workspace_candidate = replace_once(workspace.read_text(), anchor, new_line + "\n" + anchor)
span_batch = generated / "compact-spans" / "original-span-batch.rs"
value = (pd / span_file).read_text() + '\n#[path = "original-span-batch.rs"]\npub mod span_batch;\n'
after = {
    new_crate: manifest,
    body: replace_once(body.read_text(), "use crate::{ArtifactCanonicalJsonTree,", "use semio_framework_pack_json_core::{ArtifactCanonicalJsonTree,"),
    tests: tests.read_text().replace("crate::retained_alias", "semio_framework_pack_json_core::retained_alias"),
    owner_test: replace_once(owner_test.read_text(), "use semio_framework_pack_json::{", "use semio_framework_pack_json_core::{"),
    pack_root: root,
    pack_manifest: staged_pack_manifest,
    workspace: workspace_candidate,
    span_file: value,
    span_file.with_name(span_batch.name): span_batch.read_text(),
}
stage = generated / "pack-receiving"
stage.mkdir(exist_ok=True)
paths = {}
for path, candidate in after.items():
    expected = pd / path if (pd / path).exists() else path
    old = expected.read_bytes() if expected.exists() else None
    data = candidate.encode()
    digest = sha256(data).hexdigest()
    assert data != old
    (stage / digest).write_bytes(data)
    paths[path.as_posix()] = {"base": sha256(old).hexdigest() if old is not None else None, "candidate": digest}
(stage / "paths.json").write_text(json.dumps(paths, ensure_ascii=False, indent=2) + "\n")
print(f"{len(paths)} exact Pack boundary files staged")
