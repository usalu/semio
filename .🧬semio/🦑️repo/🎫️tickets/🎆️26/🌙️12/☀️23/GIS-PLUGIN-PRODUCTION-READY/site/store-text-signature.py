from pathlib import Path
import subprocess
import sys
import tomllib

root = Path.cwd()
io = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🚪️io"
replication = root / "🧰️framework/🔨️modules/📡️replication/📦️packages/🦀️rust"
ticket = Path(__file__).parent
generated = ticket.parent / "🗑️generated" / "store-text-signature"
generated.mkdir(parents=True, exist_ok=True)
manifest = tomllib.loads((io / "📦️packages/🦀️rust/Cargo.toml").read_text())
assert manifest["dependencies"]["semio-framework-replication"] == {"workspace": True}
assert tomllib.loads((replication / "Cargo.toml").read_text())["lib"]["name"] == "protocol"
assert "ByteReference" in (replication / "🦀️.rs").read_text().split("pub use semio_framework_replication_mutation::{", 1)[1].split("};", 1)[0]
lock = tomllib.loads((root / "Cargo.lock").read_text())
assert "semio-framework-replication" in next(p for p in lock["package"] if p["name"] == "semio-os-store-text-io")["dependencies"]
method = next(line.strip() for line in (io / "🦀️.rs").read_text().splitlines() if "fn archive_byte_references(" in line)
assert "_output: &mut [protocol::ByteReference]" in method
if "--inspect" in sys.argv:
    print("manifest, re-export, lock and signature verified")
    raise SystemExit(0)
source = generated / "fixture.rs"
source.write_text("mod protocol { pub struct ByteReference; }\ntrait ArtifactStoreSnapshot {\n" + method + "\n}\n")
result = subprocess.run(["repo", "tools", "exec", "--light", "rustup", "--", "run", "stable", "rustc", "--crate-type=lib", str(source), "-o", str(generated / "fixture.rlib")])
raise SystemExit(result.returncode)
