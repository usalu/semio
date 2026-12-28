from pathlib import Path
import json, struct, subprocess
root = Path.cwd()
ticket = Path(__file__).parent
out = ticket / "🗑️generated"
out.mkdir(exist_ok=True)
carrier = root / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧊️brep/🧬️schema/📦️carrier"
fixture = json.loads((carrier / "🧪️wire.json").read_text())
expected = bytes(fixture["carrier"])
claim = fixture["sourceId"].encode()
pack = bytes(fixture["pack"])
assert expected == struct.pack("<5sBBHI", bytes([83, 66, 82, 80, 1]), 1, 2, len(claim), len(pack)) + claim + pack
(out / "fixture.bin").write_bytes(expected)
(out / "value.rs").write_text("#[macro_export] macro_rules! artifact_retire_leaf { ($t:ty) => {} }")
(out / "probe.rs").write_text("""#[path = r\"%s\"] mod carrier;
use carrier::*;
fn main() {
 let expected = std::fs::read(std::env::args().nth(1).unwrap()).unwrap();
 let bytes = encode_source_carrier(\"板\", Unit::Metre, Frame::ZUp, &[1,2,3]).unwrap();
 assert_eq!(bytes, expected);
 let prefix = encode_source_prefix(\"板\", Unit::Metre, Frame::ZUp, 3).unwrap();
 assert_eq!(prefix, expected[..expected.len()-3]);
 let parsed = parse_source_carrier(&expected).unwrap();
 assert_eq!(parsed.claimed_source_id, \"板\"); assert_eq!(parsed.pack, &[1,2,3]);
 assert_eq!(parsed.unit, Unit::Metre); assert_eq!(parsed.frame, Frame::ZUp);
 assert!(parse_source_carrier(&expected[..expected.len()-1]).is_err());
 assert!(encode_source_carrier(\" \", Unit::Metre, Frame::ZUp, &[1]).is_err());
 assert!(encode_source_carrier(\"id\", Unit::Metre, Frame::ZUp, &[]).is_err());
 println!(\"actual codec fixture and refusals passed\");
}
""" % (carrier / "🦀️.rs"))
rustc = next(Path.home().glob(".rustup/toolchains/*/bin/rustc"))
subprocess.run([rustc, "--edition=2021", "--crate-name", "semio_framework_value", "--crate-type=rlib", out / "value.rs", "-o", out / "libsemio_framework_value.rlib"], check=True)
subprocess.run([rustc, "--edition=2021", "-A", "dead_code", out / "probe.rs", "--extern", "semio_framework_value=" + str(out / "libsemio_framework_value.rlib"), "-o", out / "probe"], check=True)
subprocess.run([out / "probe", out / "fixture.bin"], check=True)
