"""Type-check one exact worksheet XML candidate with resident dependency metadata."""
from hashlib import sha256
from pathlib import Path
import json
import re
import subprocess
import sys

ticket = Path(sys.argv[1])
variant = sys.argv[2] if len(sys.argv) > 2 else "local"
assert variant in ("local", "peer")
generated = ticket / "🗑️generated"
source = generated / "worksheet-xml"
source = source / variant if variant == "peer" else source
output = generated / "worksheet-xml-check" / variant
output.mkdir(parents=True, exist_ok=True)
paths = json.loads((source / "paths.json").read_text())
for path, hashes in paths.items():
    if "/🌿️worksheet-xml/" not in path:
        continue
    candidate = hashes["candidate"]
    data = (source / "blobs" / candidate).read_bytes()
    assert sha256(data).hexdigest() == candidate
    out = output / path.split("/🌿️worksheet-xml/", 1)[1]
    assert len(str(out.resolve()).encode("utf-16-le")) // 2 <= 256
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_bytes(data)

cache = Path(".cache/b/r/m/u/l/d/b/debug/build").resolve()
libraries = output / "deps"
libraries.mkdir(exist_ok=True)
resident = sorted(cache.glob("*/*/out/lib*.rmeta"))
resident += sorted(cache.glob("*/*/out/lib*.rlib"))
resident += sorted(cache.glob("*/*/out/lib*.dylib"))
by_name = {}
for artifact in resident:
    link = libraries / artifact.name
    if not link.exists():
        link.symlink_to(artifact)
    else:
        assert link.resolve() == artifact.resolve()
    match = re.fullmatch(r"lib(.+)-[0-9a-f]+\.rmeta", link.name)
    if match is not None:
        by_name.setdefault(match.group(1), []).append(link.resolve())

names = ("semio_framework_mutation_diff", "semio_s_artifact_stdio_xlsx_base_model",
    "semio_s_artifact_stdio_xml", "semio_s_artifact_stdio_zip")
toolchain = next((Path.home() / ".rustup/toolchains").glob("nightly-2026-07-20-*/bin/rustc"))
args = [str(toolchain), "--edition=2021", "--crate-name", "semio_s_artifact_stdio_xlsx_base_worksheet_xml",
    "--crate-type", "lib", "--emit=metadata", "-L", f"dependency={libraries}",
    "-o", str(output / "libsemio_s_artifact_stdio_xlsx_base_worksheet_xml.rmeta")]
for name in names:
    artifact, = by_name[name]
    args.extend(("--extern", f"{name}={artifact}"))
args.append(str(output / "🦀️.rs"))
subprocess.run(args, check=True)
print(f"{variant} worksheet XML type-check passed against resident dependency metadata")
