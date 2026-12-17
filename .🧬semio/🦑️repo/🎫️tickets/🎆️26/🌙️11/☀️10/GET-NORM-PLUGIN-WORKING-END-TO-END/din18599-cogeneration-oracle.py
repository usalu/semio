import csv
import json
import math
from pathlib import Path
import sqlite3

from jsonschema import Draft7Validator

root = Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599")
schema = next(root.glob("**/⚡️cogeneration/annual-evidence.schema.json"))
validator = Draft7Validator(json.loads(schema.read_text()))
Draft7Validator.check_schema(validator.schema)
fixture = schema.with_name("annual.cases.tsv")
columns = ("delivered", "network", "share", "ratio", "chp_eff", "peak_eff")
keys = ("annualDeliveredHeatKwh", "networkEfficiency", "cogenerationHeatShare",
        "electricityToHeatRatio", "cogenerationTotalEfficiency", "peakHeatEfficiency")
outputs = ("chp_heat", "peak_heat", "electricity", "chp_fuel", "peak_fuel")
query = '''
WITH heat AS (
    SELECT :delivered / :network AS plant,
           :delivered * (1 - :share) / :network AS peak
), generation AS (
    SELECT plant - peak AS chp, peak FROM heat
)
SELECT chp, peak, chp * :ratio,
       chp / :chp_eff + chp * :ratio / :chp_eff,
       peak / :peak_eff
FROM generation
'''
database = sqlite3.connect(":memory:")
with fixture.open() as stream:
    cases = list(csv.DictReader(stream, delimiter="|"))
for case in cases:
    values = {name: float(case[name]) for name in columns}
    payload = dict(zip(keys, values.values()))
    payload.update(heatLed=case["heat_led"] == "1", reference=case["reference"])
    valid = validator.is_valid(payload)
    actual = database.execute(query, values).fetchone() if valid else ()
    accepted = bool(actual) and all(value is not None and math.isfinite(value * 3_600_000.0) for value in actual)
    assert accepted == bool(case["chp_heat"]), case["case"]
    if accepted:
        for value, name in zip(actual, outputs):
            assert math.isclose(value, float(case[name]), rel_tol=1e-12, abs_tol=1e-12), (case["case"], name, value)
print(f"Draft 7 input screening and independent SQLite balance passed {len(cases)} cases.")
