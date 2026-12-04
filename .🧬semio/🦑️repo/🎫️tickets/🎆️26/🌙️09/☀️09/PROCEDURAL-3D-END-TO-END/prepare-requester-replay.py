"""📦️ Materialize the pinned requester evidence in its normal Node import layout."""
from errno import EXDEV
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

sys.dont_write_bytecode = True
from diagnostic_providers import sha256, stage_providers


def link_or_copy(source, destination):
    try:
        os.link(source, destination)
    except OSError as error:
        if error.errno != EXDEV:
            raise
        shutil.copyfile(source, destination)


ticket = Path(__file__).resolve().parent
workspace = Path.cwd()
generated = ticket / "🗑️generated"
diagnostic = generated / "dec03-wire"
destination = generated / "requester-replay"
requester = diagnostic / "runtime" / "components" / "🌀️procedural"
core = "semio_hub_procedural_component.core.wasm"
expected = "b90b3bcd5215216a185b154d4ac2fd905a8d1bee3d1fbf98cde161c7b7c9bd3f"
if destination.exists() or sha256(requester / core) != expected:
    raise ValueError("A fresh replay root and the exact historical requester are required")
providers = stage_providers(workspace, ticket, diagnostic / "providers-tick-capture-pinned")
registry = workspace / ".cache/b/p/m/browser/prototype/sessions/generation3d/🔌️plugins.json"
pins = json.loads((ticket / "🧫️diagnostic-provider-pins.json").read_text())
rows = {row["pluginId"]: row for row in json.loads(registry.read_text())}
for slug, pin in pins.items():
    if rows[f"flow-extension-{slug}"]["directoryName"] != pin["directory"]:
        raise ValueError(f"Unexpected installed provider identity for {slug}")

with tempfile.TemporaryDirectory(prefix="requester-replay-", dir=generated) as scratch:
    root = Path(scratch) / "runtime"
    modules = root / "🔌️plugin-modules"
    extensions = root / "🧩️extension-modules"
    shutil.copytree(requester, modules / requester.name, copy_function=link_or_copy)
    for slug, directory in providers.items():
        shutil.copytree(directory, extensions / pins[slug]["directory"], copy_function=link_or_copy)
    vendor = modules / "🪞️vendor/🤝️bytecode-alliance/🪟️preview2-shim"
    mount = """
import { ensurePreview2ShimVendorAt } from "./🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🩹️preview2-shim-patches/🟦️.ts";
ensurePreview2ShimVendorAt(process.argv[1], process.cwd());
"""
    subprocess.run(["repo", "tools", "exec", "--light", "bun", "--", "-e", mount, "--", str(vendor)], cwd=workspace, check=True)
    (root / "package.json").write_text('{"type":"module"}\n')
    root.rename(destination)
print(destination)
