"""🌡️ Recompute committed BESTEST aggregates from the independent hourly traces."""

import csv
import hashlib
import json
import math
import re
import statistics
from pathlib import Path

root = next(parent for parent in Path(__file__).resolve().parents if (parent / "🧰️framework").is_dir())
tests = root / "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests"
fixtures = tests / "🧫️fixtures"
adapter = (tests / "🏛️simulate-bestest-energyplus/🦀️.rs").read_text(encoding="utf-8")
weather = fixtures / "🌦️denver-tmy/🌦️.epw"
digest = hashlib.sha256(weather.read_bytes()).hexdigest()


def cases(group):
    """📚 Read the cases that the native adapter actually registers."""
    line = re.search(rf"^const {group}: &\[&str\] = &(\[[^\n]*\]);$", adapter, re.M)
    return tuple(json.loads(line[1]))


def compare(actual, expected, label, tolerance=0.0001):
    """📏 Compare the recomputed values within the fixture's published precision."""
    assert math.isclose(actual, expected, rel_tol=0, abs_tol=tolerance), (label, actual, expected)


with weather.open(encoding="utf-8", newline="") as stream:
    rows = list(csv.reader(stream))
assert rows[0][0] == "LOCATION"
assert len(rows[8:]) == 8760
assert len({tuple(row[1:4]) for row in rows[8:]}) == 8760

conditioned, free_float = cases("CONDITIONED"), cases("FREE_FLOAT")
for case in (*conditioned, *free_float):
    identity = f"🏛️bestest-{case}"
    reference = json.loads((fixtures / identity / "🔮️energyplus.json").read_text(encoding="utf-8"))
    assert reference["case"] == case and reference["schema"] == "semio.energy.bestest-results/1"
    assert reference["producer"]["name"] == "energyplus" and reference["producer"]["version"] == "25.2.0"
    assert reference["weather"]["sha256"] == digest
    assert reference["timestepMinutes"] == 60
    hourly = reference["hourly"]
    for metric, series in hourly.items():
        assert len(series) == 8760 and all(math.isfinite(value) for value in series), (case, metric)
    if case in conditioned:
        for mode in ("heating", "cooling"):
            values = hourly[mode + "W"]
            maximum = max(values)
            to_kwh = reference["timestepMinutes"] / 60_000
            rounding_bound = 0.00005 + len(values) * 0.0005 * to_kwh
            compare(math.fsum(values) * to_kwh, reference["annual"][mode + "Kwh"], (case, mode), rounding_bound)
            compare(maximum / 1000, reference["peak"][mode + "Kw"], (case, mode + " peak"))
            assert values[reference["peak"][mode + "Hour"]] == maximum
    else:
        values = hourly["zoneAirTemperatureC"]
        metrics = reference["freeFloat"]
        for label, fn in (("min", min), ("max", max)):
            extreme = fn(values)
            compare(extreme, metrics[label + "C"], (case, label))
            assert values[metrics[label + "Hour"]] == extreme
        compare(statistics.mean(values), metrics["meanC"], (case, "mean"))

print(f"Verified the weather digest, 8,760 hourly records and aggregates for {len(conditioned)} conditioned and {len(free_float)} free-float references")
