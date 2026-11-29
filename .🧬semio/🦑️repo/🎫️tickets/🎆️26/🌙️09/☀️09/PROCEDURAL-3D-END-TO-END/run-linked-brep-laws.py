"""🧪 Relink the BRep unit laws using the exact extern artifacts in Cargo's test fingerprint."""
import json
import os
import re
from pathlib import Path
import subprocess
import sys

generated = Path(__file__).resolve().parent / "🗑️generated"
build = generated / "native-session/build/prototype/build"
crate = "semio_s_plugin_flow_brep_tessellation"
source = Path("✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/📐️tessellate/🦀️.rs")
fingerprint, = build.glob(f"semio-s-plugin-flow-brep-tessellation/*/fingerprint/test-lib-{crate}.json")
needed = {number.to_bytes(8, "little").hex(): name for _, name, _, number in json.loads(fingerprint.read_text())["deps"]}
binary = generated / ("brep-lifecycle-laws.exe" if os.name == "nt" else "brep-lifecycle-laws")
args = ["rustc", "--test", "--edition=2021", "--crate-name", crate, source, "-C", "debuginfo=0", "-Z", "embed-metadata=no", "-o", binary]
for directory in build.glob("*/*/out"):
    args.extend(["-L", "dependency=" + str(directory)])
mesh_metadata = None
for entry in build.glob("*/*/fingerprint/lib-*"):
    if entry.suffix:
        continue
    digest = entry.read_text().strip()
    if digest not in needed:
        continue
    name = needed.pop(digest)
    unit = entry.parent.parent
    stem = entry.name.removeprefix("lib-")
    library = unit / "out" / f"lib{stem}-{unit.name}.rlib"
    assert library.is_file(), library
    args.extend(["--extern", f"{name}={library.with_suffix('.rmeta')}", "--extern", f"{name}={library}"])
    if name == "semio_s_plugin_flow_brep_mesh":
        mesh_metadata = library.with_suffix(".rmeta")
if not mesh_metadata:
    name = "semio_s_plugin_flow_brep_mesh"
    digest = next((digest for digest, crate in needed.items() if crate == name), None)
    if digest:
        candidates = sorted(build.glob("*/*/out/lib" + name + "-*.rlib"), key=lambda p:p.stat().st_mtime)
        if candidates:
            library = candidates[-1]
            mesh_metadata = library.with_suffix(".rmeta")
            args.extend(["--extern", f"{name}={mesh_metadata}", "--extern", f"{name}={library}"])
            del needed[digest]
if needed and mesh_metadata:
    linked = subprocess.check_output(["rustc", "-Zls=root", mesh_metadata], text=True)
    for digest, name in list(needed.items()):
        stem = {"flow_extension_sdk": "semio_os_flow_extensions"}.get(name, name)
        match = re.search(rf"^\d+ ({stem}-[a-f0-9]+) hash ([a-f0-9]+) ", linked, re.M)
        if not match:
            continue
        library, = build.glob(f"*/*/out/lib{match[1]}.rlib")
        metadata = library.with_suffix(".rmeta")
        own = subprocess.check_output(["rustc", "-Zls=root", metadata], text=True)
        if not re.search(rf"^hash {match[2]} ", own, re.M):
            continue
        args.extend(["--extern", f"{name}={metadata}", "--extern", f"{name}={library}"])
        del needed[digest]
if needed:
    raise RuntimeError(f"Cargo must rebuild missing dependencies {list(needed.values())}")
subprocess.run(args, check=True)
sys.exit(subprocess.call([binary, *sys.argv[1:], "--test-threads=1"], env=dict(os.environ, RUST_MIN_STACK="67108864")))
