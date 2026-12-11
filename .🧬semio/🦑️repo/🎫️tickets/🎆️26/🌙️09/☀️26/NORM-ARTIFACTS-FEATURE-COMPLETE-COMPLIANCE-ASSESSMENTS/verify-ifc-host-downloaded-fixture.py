"""📤 Independently validate bytes drained by the real IFC original-output fixture."""
import json
from pathlib import Path
import ifcopenshell
import ifcopenshell.validate

ticket = Path(__file__).resolve().parent
root = ticket.parents[6]
fixture_path = next((root / "✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757").glob("🏅*/🔖*/🪆*/✳*/✏️editor/📤️ifc-output/🧪️tests/🔣fixture.json"))
fixture = json.loads(fixture_path.read_text())
assert fixture["license"] == "CC0-1.0"
step = ticket / "🗑️generated/ifc-host-output/host-download.ifc"
if not step.is_file():
    raise SystemExit("The real IFC host-output test has not written its fixture; set SEMIO_IFC_HOST_FIXTURE_OUTPUT to the generated host-download.ifc path when running it.")
model = ifcopenshell.open(str(step))
errors = ifcopenshell.validate.json_logger()
ifcopenshell.validate.validate(model, errors, express_rules=True)
assert not errors.statements, errors.statements
project, = model.by_type("IfcProject")
assert project.Name == fixture["catalogueName"]
assert any(product.Name == fixture["productName"] for product in model.by_type("IfcBuildingElementProxyType"))
print(f"IfcOpenShell {ifcopenshell.__version__} validated the CC0 host-drained IFC bytes.")
