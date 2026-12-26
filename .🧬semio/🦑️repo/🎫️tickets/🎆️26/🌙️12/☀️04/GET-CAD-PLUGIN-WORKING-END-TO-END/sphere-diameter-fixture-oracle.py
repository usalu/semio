import json
from pathlib import Path

root = Path(__file__).resolve().parents[7]
fixture_path = root / "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🕹️interaction/🧪️tests/🧫️fixtures/🔢️typed-values/🔣️.json"
sphere_path = root / "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/🏗️modelDefinitions/📐️spatial.shape/🕹️interactions/🌐️sphere.json"
fixture = json.loads(fixture_path.read_text())
sphere = json.loads(sphere_path.read_text())
state = next(row for row in fixture["states"] if row["interaction"] == "solid.sphere" and row["state"] == "radius")
diameter = next(row for row in state["values"] if row["event"] == "set.diameter")
handler = next(row for row in sphere["machine"]["states"] if row["name"] == "radius")["on"]
transition = next(transition for event in handler if event["event"] == "set.diameter" for transition in event["transitions"] if transition.get("key") == diameter["key"])
guard = next(guard for guard in sphere["guards"] if guard["name"] == transition["guard"])
minimum = guard["expr"]["right"]["value"]
assert diameter["key"] == "d"
assert transition["guard"] == "typedDiameterValid"
assert minimum == 0.04
assert 0.02 < minimum <= 2.75
submit = fixture["submitCases"][0]
assert submit["interaction"] == "solid.sphere"
assert submit["staleDraft"] == "n"
assert submit["submitted"] == "d 2.75"
diameter_value = float(submit["submitted"].split()[1])
radius = diameter_value / 2
extent = [2 * radius] * 3
assert submit["geometry"]["radius"] == radius
assert submit["geometry"]["extent"] == extent
assert submit["geometry"]["typology"] == "spatial.shape.solid.sphere"
print("Sphere fixture oracle: authored d stays guarded at 0.04; exact submit overrides stale n; diameter 2.75 yields radius 1.375 and a 2.75 × 2.75 × 2.75 sphere extent.")
