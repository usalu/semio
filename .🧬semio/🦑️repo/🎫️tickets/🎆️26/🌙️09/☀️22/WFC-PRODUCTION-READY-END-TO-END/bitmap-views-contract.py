from pathlib import Path
import tomllib

root = Path(__file__).resolve().parents[7]
base = root / "✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any"
views = base / "✏️editor/🪟️views"
source = (views / "🦀️.rs").read_text()
inference = (base / "🧬️schema/💡️inferences/📦️packages/🦀️rust/🦀️.rs").read_text()
manifest = views / "📦️packages/🦀️rust/Cargo.toml"
deps = tomllib.loads(manifest.read_text())["dependencies"]
canonical = "semio_s_artifact_wfc_bitmap_inferences::standards::v1::subsets::any::schema::mutations::*"
assert source.count(canonical) == 2
assert "pub mod mutations {" in inference and "pub mod paint_input_stroke {" in inference
assert "pub mod restore_pins {" in inference and "pub mod restrict_pixels {" in inference
machine = deps["machine"]
assert machine["package"] == "semio-framework-machine"
assert tomllib.loads((manifest.parent / machine["path"] / "Cargo.toml").read_text())["package"]["name"] == machine["package"]
mutation = base / "🧬️schema/🧬️mutations"
aggregate = (mutation / "🦀️.rs").read_text()
assert "pub enum BitmapMutation" in aggregate and "PaintInputStroke(" in aggregate
for name in ("stroke_extent", "BitmapStrokePoint", "BITMAP_STROKE_MAXIMUM_POINTS"):
    assert name in aggregate
stroke = (mutation / "✍️paint-input-stroke/🦀️.rs").read_text()
for declaration in ("pub fn stroke_extent", "pub struct BitmapStrokePoint", "pub struct PaintInputStroke", "pub const BITMAP_STROKE_MAXIMUM_POINTS"):
    assert declaration in stroke
for folder, structure, builder in (("↩️restore-pins", "RestorePins", "restore_pins"), ("🚧️restrict-pixels", "RestrictPixels", "restrict_pixels")):
    text = (mutation / folder / "🦀️.rs").read_text()
    assert f"pub struct {structure}" in text and f"pub fn {builder}" in text
    assert f"pub fn {builder}" in aggregate
print("Bitmap views canonical symbols and machine dependency resolved")
