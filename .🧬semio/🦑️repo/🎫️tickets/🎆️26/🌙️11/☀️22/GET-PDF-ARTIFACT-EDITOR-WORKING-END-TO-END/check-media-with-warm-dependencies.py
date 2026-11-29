"""🎞️ Rebuild the media companion fixture against its last compiled dependency set."""

import json
import os
from pathlib import Path
import subprocess
import sys

ticket = Path(__file__).resolve().parent
root = ticket.parents[6]
generated = ticket / "🗑️generated"
cache = generated / "native-target/lane-0/b/debug/build"
output = generated / "media-fixture-warm"
deps_dir = output / "deps"
deps_dir.mkdir(parents=True, exist_ok=True)

target = Path(sys.argv[1])
records = {}
for receipt in cache.glob("*/*/fingerprint/lib-*"):
    if receipt.suffix in {".json", ".bin"}:
        continue
    try:
        digest = int.from_bytes(bytes.fromhex(receipt.read_text().strip()), "little")
    except (ValueError, UnicodeDecodeError):
        continue
    if digest:
        records.setdefault(digest, []).append(receipt)

linked = {}

def dependency(digest):
    matching = records.get(digest, [])
    if not matching:
        return None
    if digest in linked:
        return linked[digest]
    if len(matching) != 1:
        raise RuntimeError(f"Nonunique compiled dependency {digest}")
    receipt = matching[0]
    unit = receipt.parent.parent
    name = receipt.name.removeprefix("lib-")
    artifacts = [file for file in (unit / "out").glob(f"*{name}-{unit.name}.*") if file.suffix in {".rlib", ".so", ".dylib", ".dll"}]
    if len(artifacts) != 1:
        raise RuntimeError(f"Missing unique compiled Rust artifact for {name}")
    artifact = deps_dir / artifacts[0].name
    if not artifact.exists():
        os.link(artifacts[0], artifact)
    compiled_metadata = artifacts[0].with_suffix(".rmeta")
    if compiled_metadata.is_file() and not artifact.with_suffix(".rmeta").exists():
        os.link(compiled_metadata, artifact.with_suffix(".rmeta"))
    linked[digest] = artifact
    metadata = json.loads(receipt.with_name(receipt.name + ".json").read_text())
    for _, _, _, child in metadata["deps"]:
        dependency(child)
    return artifact

external = []
for _, name, _, digest in json.loads(target.read_text())["deps"]:
    artifact = dependency(digest)
    if artifact is None:
        raise RuntimeError(f"Missing compiled dependency {name}")
    rmeta = artifact.with_suffix(".rmeta")
    if rmeta.is_file():
        external.extend(["--extern", f"{name}={rmeta}"])
    external.extend(["--extern", f"{name}={artifact}"])

plugin = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin"
host = plugin / "🪝️mounts/📜️wp2-declaration/🧪️hosts/🎞️owned-media-error/🦀️.rs"
source = output / "owned-media.rs"
source.write_text(f"extern crate semio_os_kernel as pack;\n#[path = {json.dumps(str(host), ensure_ascii=False)}]\nmod owned_media;\n", encoding="utf-8")
suffix = ".exe" if os.name == "nt" else ""
executables = sorted((root / ".cache/b/t/m/r").glob(f"*/toolchains/nightly-*/bin/rustc{suffix}"), reverse=True)
binary = output / ("owned-media" + suffix)
manifest = plugin / "🧷️companions/🍋️tests-04/📦️packages/🦀️rust"
environment = dict(os.environ, CARGO_MANIFEST_DIR=str(manifest), RUST_MIN_STACK="67108864")
print(f"Using {len(linked)} dependency fingerprints from {target.parent.parent.name}", flush=True)
compiled = subprocess.run([executables[0], "--edition=2024", "--test", "-Z", "threads=1", "-L", f"dependency={deps_dir}", *external, "-o", binary, source], cwd=root, env=environment)
if compiled.returncode:
    sys.exit(compiled.returncode)
sys.exit(subprocess.run([binary, "--nocapture", "--test-threads=1"], cwd=root, env=environment).returncode)
