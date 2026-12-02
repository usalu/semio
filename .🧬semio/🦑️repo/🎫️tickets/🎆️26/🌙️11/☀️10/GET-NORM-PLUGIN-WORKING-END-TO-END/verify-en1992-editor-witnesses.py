"""🔎 Verify the exposure translations and both loaded punching axes."""

import importlib.util
import json
import re
import sqlite3
import sys
from copy import deepcopy
from pathlib import Path


family = Path(sys.argv[1])
schema = family / "🧬️schema"
db = sqlite3.connect(":memory:")
snapshot = (schema / "📸️snapshot/🔣️.json").read_text()
exposure_path = '$."$defs".ExposureClass'
choices = db.execute(
    """SELECT key, json_extract(value, '$.en'), json_extract(value, '$.de')
       FROM json_each(?, ?)""",
    (snapshot, exposure_path + '."x-semio-ui".options'),
).fetchall()
enum = db.execute(
    "SELECT value FROM json_each(?, ?)", (snapshot, exposure_path + ".enum")
).fetchall()
assert [key for key, _, _ in choices] == [value for (value,) in enum]
assert len(choices) == 18
for key, english, german in choices:
    prefix = key.upper() + " · "
    assert english.startswith(prefix) and german.startswith(prefix), key
    assert len(english) > len(prefix) and len(german) > len(prefix), key
    assert english != german, key
assert json.loads(snapshot)["$defs"]["ExposureClass"] == json.loads(
    (schema / "🔣️.json").read_text()
)["$defs"]["ExposureClass"]
editor = (family / "✏️editor/🏷️field-meta/🦀️.rs").read_text()
editor_exposure = editor.split("const EXPOSURE:", 1)[1].split("];", 1)[0]
assert re.findall(r'choice\("([^"]+)", "([^"]+)", "([^"]+)"\)', editor_exposure) == choices
registry = schema / "💡️inferences/⚖️checks/🗄️registry/📚️inputs"
registry_json = json.loads((registry / "🔣️.json").read_text())
registry_choices = next(row["choices"] for row in registry_json["inputs"] if row["key"] == "exposure")
registry_rs = (registry / "🦀️.rs").read_text().split('InputSpec::choice("exposure"', 1)[1].split("]).example_text", 1)[0]
registered = [(row["value"], row["en"], row["de"]) for row in registry_choices]
assert re.findall(r'InputChoice::new\("([^"]+)", "([^"]+)", "([^"]+)"\)', registry_rs) == registered
assert all((key.upper(), english, german) in registered or key[1] in "fa" for key, english, german in choices)
print(f"{len(choices)} schema and editor translations, {len(registered)} registry choices")

oracle_spec = importlib.util.spec_from_file_location("punching_oracle", family / "🔮️oracles/🚦️check-outcome/🐍️.py")
oracle = importlib.util.module_from_spec(oracle_spec)
oracle_spec.loader.exec_module(oracle)
document = json.loads((family / "🧪️tests/🧫️fixtures/🚦️check-outcome/flat-slab-punching-moments/🔣️.json").read_text())
member_id = "slab-FS-interior-both"
row_id = "en1992.6.4.punching." + member_id


def utilization(snapshot):
    """🧮 Read the Shapely catalogue witness for the interior column."""
    return next(row["utilization"] for row in oracle.evaluate(snapshot)["checks"] if row["id"] == row_id)


baseline = utilization(document)
for axis in ("momentC1", "momentC2"):
    candidate = deepcopy(document)
    punching = next(member["punching"] for member in candidate["members"] if member["id"] == member_id)
    assert punching["betaMethod"] == "UnbalancedMoments" and punching[axis] > 0
    punching[axis] *= 1.35
    perturbed = utilization(candidate)
    assert perturbed > baseline, axis
    print(f"{axis}: {baseline:.9f} -> {perturbed:.9f}")
