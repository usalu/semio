"""🧪 Check the XLSX profile bindings to the shared operation-progress control."""
from pathlib import Path
import json

root = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets")
cases = {
    "🧱️base": "*",
    "🔒️strict": "strict",
    "🌉️transitional": "transitional",
}
fixture = root / "🧱️base/✏️editor/🧪️tests/🧫️fixtures/📊️sheet-grid/🔣️.json"
main = root / "🧱️base/✏️editor/🎭️modes/✏️edit/🪟️windows/🪟️main/🦀️.rs"
owner = main.read_text()
assert "pub fn with_operation_progress(" in owner, "XLSX window has no shared operation progress control"
assert "operation_progress_controls(operations, controller, locale)" in owner
row = json.loads(fixture.read_text())["operationProgress"]
assert format(row["operationId"], "016x") == row["arguments"]["operationId"]
assert format(row["generation"], "016x") == row["arguments"]["generation"]
for subset, profile in cases.items():
    source = (root / subset / "✏️editor/🦀️.rs").read_text()
    assert "fn operation_progress_scope()" in source, profile
    assert "with_operation_progress(node, doc.operations()," in source, profile
    assert f"s.stdio.xlsx@ecma-376/{profile}#editor" in source, profile
print("Three editor routes and the independent cancellation wire values matched.")
