"""🕸️ Compile the live snapshot bridge against the pinned native schema and kernel."""
import json
import os
from pathlib import Path
import subprocess
import tempfile

ticket = Path(__file__).parent
body = next(Path("✏️s").glob("**/📸️snapshot/🔁️body/🦀️.rs")).resolve()
tests = body.parent.parent / "🧪️tests"
unit = tests / "🔬️unit/🦀️.rs"
fixture = tests / "🧫️fixtures/🕸️topology-references.json"
build = Path(os.environ.get("SEMIO_PORTABLE_RUST_BUILD",
    "/private/tmp/claude-501/s/068211072079/scratchpad/block-build-lane/b/debug/build"))
snapshot = build / "semio-s-artifact-stdio-semio-brep-snapshot/7acc4655eefb1c58"
snapshot_crate = "semio_s_artifact_stdio_semio_brep_snapshot"
fingerprint = snapshot / f"fingerprint/lib-{snapshot_crate}.json"
identities = {row[1]: row[3] for row in json.loads(fingerprint.read_text())["deps"]}
crates = {
    "semio_s_artifact_stdio_semio_base": "semio-s-artifact-stdio-semio-base",
    "semio_framework_3d_brep_representation": "semio-framework-3d-brep-representation",
    "semio_framework_3d_brep_curve": "semio-framework-3d-brep-curve",
    "semio_framework_3d_brep_surface": "semio-framework-3d-brep-surface",
    "semio_framework_3d_brep_tolerance": "semio-framework-3d-brep-tolerance",
    "semio_framework_3d_brep_vector": "semio-framework-3d-brep-vector",
    "serde_json": "serde_json",
}

def matches(library, identity):
    for stamp in (library.parent.parent / "fingerprint").glob("lib-*"):
        if not stamp.suffix and len(stamp.read_bytes()) == 16:
            if int.from_bytes(bytes.fromhex(stamp.read_text()), "little") == identity:
                return True
    return False

native_test = unit.read_text()
constructor = native_test[native_test.index("fn populated_snapshot"):native_test.index("#[test]")]
law = native_test[native_test.index("#[test]\nfn body_conversion_rejects_dangling_topology_references"):]
program = (
    "#![allow(dead_code, unused_imports)]\n"
    "mod schema { pub mod snapshot {\n"
    "    pub use semio_s_artifact_stdio_semio_brep_snapshot::schema::snapshot::*;\n"
    f"    #[path = {json.dumps(str(body), ensure_ascii=False)}] pub mod body;\n"
    "} }\n"
    "use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint3;\n"
    "use crate::schema::snapshot::*;\n"
    + constructor + law.replace("../🧫️fixtures/🕸️topology-references.json", str(fixture))
)
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as temporary:
    directory = Path(temporary)
    deps = directory / "deps"
    deps.mkdir()
    for artifact in build.glob("*/*/out/*"):
        if artifact.suffix in {".rlib", ".rmeta", ".dylib", ".so", ".dll", ".a"}:
            link = deps / artifact.name
            if not link.exists():
                link.symlink_to(artifact)
    libraries = {snapshot_crate: next((snapshot / "out").glob("*.rlib"))}
    for alias, name in crates.items():
        choices = (build / name).glob(f"*/out/lib{alias}-*.rlib")
        libraries[alias] = next(library for library in choices if matches(library, identities[alias]))
    flags = []
    for alias, library in libraries.items():
        for path in (library, library.with_suffix(".rmeta")):
            flags.extend(("--extern", f"{alias}={path}"))
    binary = directory / "verify-topology"
    subprocess.run(["repo", "tools", "exec", "--light", "rustc", "--", "--edition=2021", "--test",
        "-L", f"dependency={deps}", *flags, "-o", str(binary), "-"], input=program, text=True, check=True)
    subprocess.run(["repo", "tools", "exec", "--light", "python", "--", "-B", "-c",
        "import subprocess, sys; subprocess.run(sys.argv[1:], check=True)", str(binary)], check=True)
