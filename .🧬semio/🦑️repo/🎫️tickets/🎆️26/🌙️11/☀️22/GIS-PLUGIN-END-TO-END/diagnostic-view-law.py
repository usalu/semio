from pathlib import Path
import tomllib
b=Path("🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/⚠️diagnostic")
m=b/"📦️packages/🦀️rust/Cargo.toml"
d=tomllib.loads(m.read_text())
owner=(m.parent/d["dependencies"]["semio-framework-value-paged-text"]["path"] / "Cargo.toml").resolve()
assert tomllib.loads(owner.read_text())["package"]["name"]=="semio-framework-value-paged-text"
s=(b/"🦀️.rs").read_text()
assert "pub use semio_framework_value_paged_text::paged_text::TextReadView;" in s
print("diagnostic source-view owner: ok")
