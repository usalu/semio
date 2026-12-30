"""🧪 Reproduce the large native BRep carrier and prove the current inline refusal."""
import hashlib
import json
from pathlib import Path
import runpy
import struct
import subprocess
import tempfile

root = Path.cwd()
ticket = Path(__file__).parent
manifest = json.loads((ticket / "🔣️large-brep-source.json").read_text())
base = root / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio"
brep = base / "🏅️standards/🔖️v1/🪆️subsets/🧊️brep"
samples = brep / "🧪️tests/🧫️fixtures/🧊️mutate-semio-brep"
pack = (samples / "🎒️.pack.semio").read_bytes()
assert len(pack) == manifest["packBytes"]
assert hashlib.sha256(pack).hexdigest() == manifest["packSha256"]
codec = runpy.run_path(str(base / "🚪️io/💾️binary/🎒️record-document/🐍️.py"))
spec = codec["load_record_spec"](str(brep / "🧬️schema/📸️snapshot/🗺️record-spec/🔣️.json"))
document = codec["decode_pack"](spec, pack)
dsl = runpy.run_path(str(brep / "🧪️tests/🧊️mutate-semio-brep/📝️text-carrier/🐍️.py"))
other = dsl["parse_dsl"]((samples / "🌲️hexagonal-cut-concrete-forest-left/🗣️.dsl.semio").read_text())
assert document == other
assert codec["encode_pack"](spec, document) == pack
for key, expected in manifest["counts"].items():
    assert len(document[key]) == expected, key
claim = manifest["sourceId"].encode()
carrier = b"SBRP\x01" + bytes([1, 2]) + struct.pack("<HI", len(claim), len(pack)) + claim + pack
assert len(carrier) == manifest["carrierBytes"]
assert hashlib.sha256(carrier).hexdigest() == manifest["carrierSha256"]
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
output = generated / "large-brep-forest.sbrep"
output.write_bytes(carrier)
projection = generated / "large-brep-forest.json"
projection.write_text(json.dumps(document, allow_nan=False))
subprocess.run(["repo", "tools", "exec", "--light", "node", "--", str(ticket / "🧪️large-brep-oracle.cjs"), str(projection), str(output)], check=True)
block = root / "✏️s/🔌️plugins/🧱️block/🌉️hubs/🧊️brep"
shared = brep / "🧬️schema/📦️carrier/🦀️.rs"
inline = (block / "📥️inline-carrier/🦀️.rs").read_text().split("/// 🪪️ A bounded producer claim", 1)[0]
limit = next(line for line in (block / "📏️inline-budget/🦀️.rs").read_text().splitlines() if line.startswith("pub const INLINE_SOURCE_MAX_DECODED_BYTES:"))
source = ('extern crate self as semio_framework_value;\n'
          '#[macro_export] macro_rules! artifact_retire_leaf { ($t:ty)=>{}; }\n'
          + '#[path = ' + json.dumps(str(shared.resolve()), ensure_ascii=False) + '] pub mod carrier;\n'
          + 'pub use carrier::{Unit,Frame};\n' + limit + '\n'
          + 'pub mod inline {\n' + inline + '\n}\n'
          + r"""
fn main() {
 let data=std::fs::read(std::env::args().nth(1).unwrap()).unwrap();
 let parsed=carrier::parse_source_carrier(&data).expect("large shared carrier");
 assert_eq!(parsed.claimed_source_id,"forest");
 assert_eq!(parsed.pack.len(),19150);
 assert_eq!(carrier::encode_source_carrier("forest",carrier::Unit::Metre,carrier::Frame::ZUp,parsed.pack).unwrap(),data);
 assert!(inline::parse_inline_carrier(&data).is_err(),"large source unexpectedly passed inline admission");
 println!("actual shared carrier accepts exact input; actual inline parser refuses its Pack");
}
""")
with tempfile.TemporaryDirectory(prefix="large-brep-", dir=generated) as folder:
    tmp = Path(folder)
    (tmp / "main.rs").write_text(source)
    subprocess.run(["rustc", "--edition=2021", "-Awarnings", str(tmp / "main.rs"), "-o", str(tmp / "test")], check=True)
    subprocess.run([str((tmp / "test").resolve()), str(output.resolve())], check=True)
print(f"Pack and DSL independently agree on {manifest['counts']}; carrier {len(carrier)} bytes; SHA-256 {manifest['carrierSha256']}")
