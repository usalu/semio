"""🧪 Run the real inline carrier tests with the pinned value and JSON crates."""
import json
import os
from pathlib import Path
import subprocess
import sys

root = Path.cwd()
ticket = Path(__file__).parent
out = ticket / "🗑️generated"
out.mkdir(exist_ok=True)
build = Path(os.environ.get("SEMIO_PORTABLE_RUST_BUILD", "/private/tmp/claude-501/s/068211072079/scratchpad/block-build-lane/b/debug/build"))
fingerprint = build / "semio-s-artifact-block-3d-editor/02a8f9b84b76be8b/fingerprint/test-lib-semio_s_artifact_block_3d_editor.json"
deps = out / "value-deps"
deps.mkdir(exist_ok=True)
for artifact in build.glob("*/*/out/*"):
    if artifact.suffix in {".rlib", ".rmeta", ".dylib", ".so", ".dll", ".a"}:
        target = deps / artifact.name
        if not target.exists():
            target.symlink_to(artifact)
identities = {row[1]: row[3] for row in json.loads(fingerprint.read_text())["deps"]}
def library(package, crate):
    for path in (build / package).glob(f"*/*/lib{crate}-*.rlib"):
        if path.with_suffix(".rmeta").exists() and any(stamp.suffix == "" and len(stamp.read_text()) == 16 and int.from_bytes(bytes.fromhex(stamp.read_text()), "little") == identities[crate] for stamp in (path.parent.parent / "fingerprint").glob("lib-*")):
            return path
    raise FileNotFoundError(crate)

value = library("semio-framework-value", "semio_framework_value")
serde = library("serde_json", "serde_json")
carrier = (root / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧊️brep/🧬️schema/📦️carrier/🦀️.rs").resolve()
header = (root / "✏️s/🔌️plugins/🧱️block/🌉️hubs/🧊️brep/📥️natural-header/🦀️.rs").resolve()
job = library("semio-framework-job", "semio_framework_job")
plugin = library("semio-plugin", "semio_plugin")
archive = (root / "✏️s/🔌️plugins/🧱️block/🌉️hubs/🧊️brep/📦️natural-archive/🦀️.rs").resolve()
source = f'mod brep {{ #[path = "{carrier}"] pub mod carrier; pub use carrier::{{Frame, Unit, SourceCarrierHeader, SOURCE_CARRIER_HEADER_BYTES, parse_source_header, encode_source_carrier}}; #[path = "{header}"] mod natural_header; pub use natural_header::NaturalBrepHeader; #[path = "{archive}"] mod natural_archive; }}'
binary = out / "natural-brep-archive-wallet"
print(f"Pinned value crate: {value}", flush=True)
command = ["repo", "tools", "exec", "--light", "rustc", "--", "--edition=2021", "--test", "-L", f"dependency={deps}", "--extern", f"semio_framework_value={value}", "--extern", f"semio_framework_value={value.with_suffix('.rmeta')}", "--extern", f"serde_json={serde}", "--extern", f"semio_framework_job={job}", "--extern", f"semio_plugin={plugin}", "-o", str(binary), "-"]
result = subprocess.run(command, input=source, text=True, timeout=120)
if result.returncode:
    sys.exit(result.returncode)
subprocess.run([str(binary)], check=True)
