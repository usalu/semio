"""🔎 Verify the compiler repairs required before using a retained BIM source cut."""
import hashlib
import pathlib
import re
import sys
import tomllib

root = pathlib.Path(sys.argv[1]).resolve(strict=True)
framework = pathlib.Path("🧰️framework")
decode = framework / "🔨️modules/🌱️value/🛬️decode"
retirement = decode / "♻️retirement/📦️packages/🦀️rust"
decoder = decode / "📦️packages/🦀️rust"
replication = framework / "🔨️modules/📡️replication/📦️packages/🦀️rust/🦀️.rs"
declaration = framework / "🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration"
scopes = (pathlib.Path("."), framework, pathlib.Path("🌎️hub"))
package = "semio-framework-value-native-decoding-retirement"
decoder_package = "semio-framework-value-native-decoding"
error_owner = "semio-framework-value-control-physical"

def read(path):
    return (root / path).read_text(encoding="utf-8")

def require(condition, label):
    if not condition:
        raise SystemExit(label)

require((root / retirement / "Cargo.toml").is_file(), "The standalone retirement contract is missing")
retirement_manifest = tomllib.loads(read(retirement / "Cargo.toml"))
decoder_manifest = tomllib.loads(read(decoder / "Cargo.toml"))
retirement_entry = (root / retirement / retirement_manifest["lib"]["path"]).resolve()
require(retirement_entry.is_relative_to(root / retirement), "Retirement package uses the decoder’s private module as its crate root")
require("pub trait NativePreparedDecodeControl" in retirement_entry.read_text(encoding="utf-8"),
        "Retirement contract does not own the prepared-decode trait")
require(set(retirement_manifest["dependencies"]) == {error_owner}, "Retirement must depend only on the ValueError owner")
retirement_error_manifest = (root / retirement / retirement_manifest["dependencies"][error_owner]["path"] / "Cargo.toml").resolve()
require(tomllib.loads(read(retirement_error_manifest))["package"]["name"] == error_owner,
        "The retirement dependency path does not resolve to the ValueError owner")
require((root / decoder / decoder_manifest["dependencies"].get(package, {}).get("path", ".")).resolve() == root / retirement,
        "Decoder retirement dependency does not resolve to the standalone owner")
decoder_impl = read(decode / "♻️retirement/🦀️.rs")
require("pub trait NativePreparedDecodeControl" not in decoder_impl and
        re.search(r"impl\s+(?:[\w:]+::)?NativePreparedDecodeControl\s+for", decoder_impl),
        "Native decoder does not implement the single shared prepared-decode trait")
for scope in scopes:
    workspace = tomllib.loads(read(scope / "Cargo.toml"))["workspace"]
    count = sum(scope / member == retirement for member in workspace["members"])
    require(count == (1 if scope == framework else 0), f"Incorrect retirement workspace membership in {scope / 'Cargo.toml'}")
    lock = {row["name"]: row for row in tomllib.loads(read(scope / "Cargo.lock"))["package"]}
    if decoder_package in lock:
        require(package in lock and
                package in {edge.split()[0] for edge in lock[decoder_package].get("dependencies", ())} and
                {edge.split()[0] for edge in lock[package].get("dependencies", ())} == {error_owner},
                f"Invalid retirement dependency in {scope / 'Cargo.lock'}")
require(read(replication).count("original::ErrorCode as OriginalErrorCode") == 2, "Replication facade does not expose the original frame error")
require("use pack::snapshot::ArtifactPack;" in read(declaration / "🧩️app/🦀️.rs"), "App does not import the resolved Pack library")
require("pub use semio_plugin_decl_tool_records::completion_fault;" in read(declaration / "🧩️app/🦀️.rs"), "App does not reuse the owner completion fault")
xml = pathlib.Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml")
xml_base = xml / "🏅️standards/🔖️1.0/🪆️subsets/🧱️base"
xml_text = xml_base / "🚪️io/📝️text/📸️snapshot"
writer = xml_text / "🧵️writer/📦️packages/🦀️rust"
writer_package = "semio-s-artifact-stdio-xml-snapshot-writer"
xml_manifest = tomllib.loads(read(xml_base / "🧬️schema/📸️snapshot/📦️packages/🦀️rust/Cargo.toml"))
xml_workspace = tomllib.loads(read(xml / "Cargo.toml"))["workspace"]
writer_membership = writer.relative_to(xml).as_posix() in xml_workspace["members"]
writer_dependency = writer_package in xml_manifest["dependencies"]
writer_import = "semio_s_artifact_stdio_xml_snapshot_writer::" in read(xml_text / "🦀️.rs")
require(writer_membership == writer_dependency == writer_import, "XML snapshot writer source and Cargo declarations disagree")
if writer_dependency:
    writer_manifest = tomllib.loads(read(writer / "Cargo.toml"))
    require(writer_manifest["package"]["name"] == writer_package and
            (root / writer / writer_manifest["lib"]["path"]).is_file(), "The declared XML snapshot writer has no crate entry")
for pin in sys.argv[2:]:
    expected, relative = pin.split("=", 1)
    actual = hashlib.sha256((root / relative).read_bytes()).hexdigest()
    require(actual == expected, f"Exporter source changed: {relative}")
print(f"Verified compiler repairs and {len(sys.argv) - 2} exporter pins in {root}")
