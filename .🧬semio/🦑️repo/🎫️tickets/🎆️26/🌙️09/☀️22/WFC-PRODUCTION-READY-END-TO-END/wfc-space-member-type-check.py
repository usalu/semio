import json, tomllib
from pathlib import Path
root=Path.cwd();fixture=json.loads((Path(__file__).parent/"wfc-space-member-type-cases.json").read_text());base=root/"🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/👥️space-member";manifest=tomllib.loads((base/"📦️packages/🦀️rust/Cargo.toml").read_text());rep=tomllib.loads((root/"🧰️framework/🔨️modules/📡️replication/📦️packages/🦀️rust/Cargo.toml").read_text());assert manifest["dependencies"][fixture["package"]]=={"workspace":True};assert rep["package"]["name"]==fixture["package"] and rep["lib"]["name"]==fixture["library"]
facade=(root/"🧰️framework/🔨️modules/📡️replication/📦️packages/🦀️rust/🦀️.rs").read_text();assert "pub use semio_framework_replication_mutation::{" in facade and "ByteReference" in facade.split("pub use semio_framework_replication_mutation::{",1)[1].split("};",1)[0]
for leaf in fixture["leaves"]:
 source=(base/"📥️lifted/🏪️store"/leaf/"🦀️.rs").read_text();assert f"{fixture['library']}::{fixture['type']}" in source;assert f"semio_framework_replication::{fixture['type']}" not in source
print("PASS: declared dependency library and both ByteReference paths agree")
