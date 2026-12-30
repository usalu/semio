from hashlib import sha256
from pathlib import Path

base = Path("✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any")
editor = (base / "✏️editor/📥️natural-file/🦀️.rs").read_text()
retained = (base / "🧬️schema/✅️validation/🧳️retained/🦀️.rs").read_text()
adapter = (base / "🧬️schema/✅️validation/🧳️retained/natural-json.rs").read_text()
body = adapter[adapter.index("impl Default for LayoutGraphValidation"):].rstrip()
assert sha256(body.encode()).hexdigest() == "e0355888e9b96b6429fa8c4613e2cfe00f8c9a8d2e506659a79a30056968c8ea"
assert 'pub mod natural_json;' in retained
assert 'validation::retained::natural_json::LayoutGraphValidation' in editor
assert 'impl NaturalJsonValidation<LayoutSnapshot> for LayoutGraphValidation' not in editor
assert 'semio_plugin::__job::' in adapter
print("Layout validation move preserves the original implementation and single editor authority")
