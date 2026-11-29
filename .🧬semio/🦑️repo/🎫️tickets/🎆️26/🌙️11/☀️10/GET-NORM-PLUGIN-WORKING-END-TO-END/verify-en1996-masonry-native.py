#!/usr/bin/env python3
"""Run current EN 1996 masonry or compliance tests against a retained Cargo cohort."""

import json
import os
from pathlib import Path
import subprocess
import sys


build = Path(sys.argv[1]).resolve()
reference = Path(sys.argv[2]).resolve()
crate = "semio_s_artifact_norm_en1996_masonry_catalogue"
family = Path.cwd() / "✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪨️en1996"
schema = family / "🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema"
catalogue = schema / "📇️masonry-catalogue"
output = Path(__file__).parent / "🗑️generated/nested/masonry-native" / os.environ.get("EN1996_NATIVE_LANE", "")
output.mkdir(parents=True, exist_ok=True)
if any(mode in sys.argv for mode in ("--compliance", "--case-edit", "--scene", "--inferences", "--mutations", "--masonry")):
    source = schema / "🧪️tests/⚖️compliance/🦀️.rs"
    manifest = schema / "💡️inferences/⚖️checks/📦️packages/🦀️rust"
    crate = "en1996_compliance_native"
    packages = ["semio-framework-test-fixtures", "semio-framework-value", "semio-s-artifact-norm-en1996-editor", "semio-s-artifact-norm-en1996-inferences", "semio-s-artifact-norm-en1996-io", "semio-s-artifact-norm-en1996-model", "semio-s-artifact-norm-en1996-schema", "semio-s-plugin-norm-app-surface", "semio-s-plugin-norm-compliance", "serde_json"]
    externs = {package.replace("-", "_"): package for package in packages}
    externs["pack"] = "semio-framework-pack"
    artifacts = {}
    if "--case-edit" in sys.argv:
        source = Path(__file__).with_name("en1996-case-edit-native.rs")
        manifest = schema.parent / "✏️editor/📦️packages/🦀️rust"
        crate = "en1996_case_edit_native"
        editor = "semio-s-artifact-norm-en1996-editor"
        artifacts[editor.replace("-", "_")] = next((build / editor).glob("*/out/libsemio_s_artifact_norm_en1996_editor-*.rlib"))
        externs["semio_os_kernel"] = "semio-os-kernel"
        externs["semio_s_artifact_norm_en1996_mutations_edit_rules"] = "semio-s-artifact-norm-en1996-mutations-edit-rules"
        externs["semio_s_plugin_norm_structural_scene"] = "semio-s-plugin-norm-structural-scene"
    if "--scene" in sys.argv:
        source = schema.parent / "🎬️scene/🦀️.rs"
        manifest = source.parent / "📦️packages/🦀️rust"
        crate = "semio_s_artifact_norm_en1996_scene"
        externs = {name: name.replace("_", "-") for _, name, _, _ in json.loads(reference.read_text())["deps"]}
        externs["serde_json"] = "serde_json"
    owner_paths = {"--inferences": "💡️inferences", "--mutations": "🧬️mutations", "--masonry": "⚖️masonry"}
    for mode, owner in owner_paths.items():
        if mode in sys.argv:
            source = schema / owner / "🦀️.rs"
            manifest = source.parent / "📦️packages/🦀️rust"
            crate = f"semio_s_artifact_norm_en1996_{mode.removeprefix('--')}"
            externs = {name: name.replace("_", "-") for _, name, _, _ in json.loads(reference.read_text())["deps"]}
            externs["serde_json"] = "serde_json"
            break
    for _, name, _, fingerprint in json.loads(reference.read_text())["deps"]:
        if name not in externs:
            continue
        key = fingerprint.to_bytes(8, "little").hex()
        identity = next(path for path in (build / externs[name]).glob(f"*/fingerprint/lib-{name}") if path.read_text().strip() == key)
        artifacts[name] = next(file for file in (identity.parent.parent / "out").glob(f"lib{name}-*") if file.suffix in (".rlib", ".dylib", ".dll", ".so"))
else:
    source = catalogue / "🦀️.rs"
    manifest = catalogue / "📦️packages/🦀️rust"
    receipt = next((reference.parent.parent / "out").glob(f"lib{crate}-*.rmeta.semio-deps"))
    stems = dict(tuple(stem.rsplit("-", 1)) for stem, _ in json.loads(receipt.read_text())["dependencies"])
    artifacts = {}
    for _, name, _, _ in json.loads(reference.read_text())["deps"]:
        digest = stems[name]
        artifacts[name] = build / name.replace("_", "-") / digest / "out" / f"lib{name}-{digest}.rlib"

binary = output / (crate + (".exe" if os.name == "nt" else ""))
command = ["rustc", "--edition=2021", "--crate-name", crate, "-C", "metadata=semio_focused_en1996", "--test", str(source), "-o", str(binary)]
for directory in build.glob("*/*/out"):
    command.extend(("-L", f"dependency={directory}"))
    if next(directory.glob("*.a"), None):
        command.extend(("-L", f"native={directory}"))
for name, artifact in artifacts.items():
    command.extend(("--extern", f"{name}={artifact}"))
    metadata = artifact.with_suffix(".rmeta")
    if metadata.exists():
        command.extend(("--extern", f"{name}={metadata}"))

env = os.environ | {"CARGO_MANIFEST_DIR": str(manifest)}
status = subprocess.run(command, env=env).returncode
filters = ["--ignored", "--nocapture"] if "--scene-report" in sys.argv else []
if "--" in sys.argv:
    filters.extend(sys.argv[sys.argv.index("--") + 1:])
sys.exit(status or subprocess.run([binary, "--test-threads=1", *filters], env=env).returncode)
