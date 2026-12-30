"""🧾 Check Forms archive uses the canonical XLSX codec owner."""
from pathlib import Path
import tomllib

forms = Path("✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any")
xlsx = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base")
manifest = forms / "🚪️io/🗜️archive-codecs/📦️packages/🦀️rust/Cargo.toml"
deps = tomllib.loads(manifest.read_text())["dependencies"]
assert "semio-s-artifact-stdio-xlsx-base" not in deps
assert (manifest.parent / deps["semio-s-artifact-stdio-xlsx-base-io"]["path"]).resolve() == (xlsx / "🚪️io/📦️packages/🦀️rust").resolve()
composer = (xlsx / "📦️packages/🦀️rust/🦀️.rs").read_text()
io = (xlsx / "🚪️io/📦️packages/🦀️rust/🦀️.rs").read_text()
assert "pub use semio_s_artifact_stdio_xlsx_base_io::standards::v_ecma_376::subsets::base::io;" in composer
assert 'pub mod deserializers' in io and 'pub mod serializers' in io
for source, count in [(forms / "🚪️io/📊️tables/🦀️.rs", 2), (forms / "🚪️io/📤️export/🧵️serializers/🗿️artifacts/📕️xlsx/🔖️ecma-376/✳️any/🧪️tests/🔬️unit/🦀️.rs", 1)]:
    text = source.read_text()
    assert text.count("semio_s_artifact_stdio_xlsx_base_io::standards::v_ecma_376::subsets::base::io::") == count
    assert "semio_s_artifact_stdio_xlsx_base::" not in text
print("archive points to the exact re-exported XLSX IO owner")
