"""🧾 Check the mirrored Forms XLSX test uses its actual codec owner."""
from pathlib import Path
import tomllib

forms = Path("✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any")
xlsx = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base")
package = forms / "🧬️schema/📨️response/🧪️tests/🔬️events/📦️packages/🦀️rust"
manifest = tomllib.loads((package / "Cargo.toml").read_text())
dev = manifest["dev-dependencies"]
assert "semio-s-artifact-stdio-xlsx-base" not in dev
assert (package / dev["semio-s-artifact-stdio-xlsx-base-io"]["path"]).resolve() == (xlsx / "🚪️io/📦️packages/🦀️rust").resolve()
mirror = (package / "🪞️mirror/🦀️.rs").read_text()
test = (forms / "🚪️io/📤️export/🧵️serializers/🗿️artifacts/📕️xlsx/🔖️ecma-376/✳️any/🧪️tests/🔬️unit/🦀️.rs").read_text()
composer = (xlsx / "📦️packages/🦀️rust/🦀️.rs").read_text()
assert "🚪️io/📤️export/🧵️serializers/🗿️artifacts/📕️xlsx/🔖️ecma-376/✳️any/🧪️tests/🔬️unit/🦀️.rs" in mirror
assert "semio_s_artifact_stdio_xlsx_base_io::standards::v_ecma_376::subsets::base::io::export::serializers::encode_xlsx" in test
assert "pub use semio_s_artifact_stdio_xlsx_base_io::standards::v_ecma_376::subsets::base::io;" in composer
print("tests-2 resolves its mirrored XLSX test to the exact codec owner")
