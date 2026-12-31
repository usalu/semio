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
inline = (root / "✏️s/🔌️plugins/🧱️block/🌉️hubs/🧊️brep/📥️inline-carrier/🦀️.rs").resolve()
source = f'#[path = "{carrier}"] mod schema_carrier; mod carrier {{ pub use crate::schema_carrier::*; pub use crate::schema_carrier::Refusal as SourceCarrierRefusal; }} use carrier::{{Frame, Unit}}; const INLINE_SOURCE_MAX_DECODED_BYTES:usize=4096; #[path = "{inline}"] mod inline_carrier;'
binary = out / "inline-claim-wallet"
print(f"Pinned value crate: {value}", flush=True)
command = ["repo", "tools", "exec", "--light", "rustc", "--", "--edition=2021", "--test", "-L", f"dependency={deps}", "--extern", f"semio_framework_value={value}", "--extern", f"semio_framework_value={value.with_suffix('.rmeta')}", "--extern", f"serde_json={serde}", "-o", str(binary), "-"]
result = subprocess.run(command, input=source, text=True, timeout=120)
if result.returncode:
    sys.exit(result.returncode)
subprocess.run([str(binary)], check=True)
