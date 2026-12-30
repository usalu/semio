from pathlib import Path
import tomllib
root = Path(__file__).resolve().parents[7]
io = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🚪️io"
manifest = tomllib.loads((io / "📦️packages/🦀️rust/Cargo.toml").read_text())
spr = root / "🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🦀️.rs"
replication = root / "🧰️framework/🔨️modules/📡️replication/📦️packages/🦀️rust/🦀️.rs"
mutation = root / "🧰️framework/🔨️modules/📡️replication/🎮️mutation/🦀️.rs"
source = (io / "🦀️.rs").read_text()
assert "semio-os-spr" in manifest["dependencies"]
assert manifest["dependencies"]["semio-framework-replication"]["workspace"]
protocol_manifest = root / "🧰️framework/🔨️modules/📡️replication/📦️packages/🦀️rust/Cargo.toml"
assert tomllib.loads(protocol_manifest.read_text())["lib"]["name"] == "protocol"
assert "fn archive_byte_references(&self, _output: &mut [protocol::ByteReference]" in source
assert any("pub use protocol::{" in line and "ByteReference" in line for line in spr.read_text().splitlines())
assert any("pub use semio_framework_replication_mutation::{" in line and "ByteReference" in line for line in replication.read_text().splitlines())
assert any("pub use byte_reference::{" in line and "ByteReference" in line for line in mutation.read_text().splitlines())
assert "pub struct ByteReference" in (mutation.parent / "🧱️byte-reference/🦀️.rs").read_text()
print("Store text-io uses the canonical mutation byte reference shared by SPR")
