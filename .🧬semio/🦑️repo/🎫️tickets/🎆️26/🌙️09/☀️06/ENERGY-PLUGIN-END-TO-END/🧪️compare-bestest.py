"""📊 Second implementation of the BESTEST acceptance: read native result documents and the committed EnergyPlus runs, print the table."""
from pathlib import Path
import argparse
import json
import math

TICKET = Path(__file__).resolve().parent
ROOT = next(path for path in TICKET.parents if (path / "AGENTS.md").exists())
ENERGY = ROOT / "✏️s/🔌️plugins/🔋️energy"
FIXTURES = ENERGY / "🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures"
ACCEPTANCE = ENERGY / "🔨️modules/⚡️simulation/⚙️engine/🏛️bestest/🧪️tests/🧫️fixtures/acceptance.json"
CASES = ["600", "600FF", "610", "620", "630", "640", "650", "900", "900FF", "910", "920", "930", "940", "950"]


def rows(case, native, reference, limits):
    ours, theirs = native["hourly"]["zoneAirTemperatureC"], reference["hourly"]["zoneAirTemperatureC"]
    assert len(ours) == len(theirs) == 8760, case
    rmse = math.sqrt(math.fsum((a - b) ** 2 for a, b in zip(ours, theirs)) / 8760)
    yield case, "hourly temperature RMSE K", rmse, 0.0, rmse, limits["zoneTemperatureRmseK"], False
    if case.endswith("FF"):
        for label, key in [("minimum temperature C", "minC"), ("maximum temperature C", "maxC"), ("mean temperature C", "meanC")]:
            value, expected = native["freeFloat"][key], reference["freeFloat"][key]
            yield case, label, value, expected, value - expected, None if key == "meanC" else limits["freeFloatK"], False
        return
    for label, group, key, limit in [("annual heating kWh", "annual", "heatingKwh", "annualHeatingRelative"), ("annual cooling kWh", "annual", "coolingKwh", "annualCoolingRelative"), ("peak heating kW", "peak", "heatingKw", "peakRelative"), ("peak cooling kW", "peak", "coolingKw", "peakRelative")]:
        value, expected = native[group][key], reference[group][key]
        yield case, label, value, expected, (value - expected) / expected, limits[limit], True


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("results", type=Path)
    arguments = parser.parse_args()
    limits = json.loads(ACCEPTANCE.read_text())
    print("| Case | Metric | Native | EnergyPlus | Difference | Tolerance | Result |")
    print("| --- | --- | ---: | ---: | ---: | ---: | --- |")
    failures = 0
    for case in CASES:
        native = json.loads((arguments.results / f"{case}.json").read_text())
        source = FIXTURES / f"🏛️bestest-{case}/🔮️energyplus.json"
        if not source.exists():
            values = native["freeFloat"] if case.endswith("FF") else {**native["annual"], **native["peak"]}
            for key, value in values.items():
                if not key.endswith("Hour"):
                    print(f"| {case} | {key} | {value:.3f} | none | | | NOT VERIFIED |")
            continue
        for _, label, value, expected, difference, limit, relative in rows(case, native, json.loads(source.read_text()), limits):
            passed = limit is None or abs(difference) <= limit
            failures += not passed
            shown = f"{difference * 100:+.2f}%" if relative else f"{difference:+.3f}"
            bound = "" if limit is None else f"{limit * 100:.0f}%" if relative else f"{limit} K"
            print(f"| {case} | {label} | {value:.3f} | {expected:.3f} | {shown} | {bound} | {'descriptive' if limit is None else 'pass' if passed else 'FAIL'} |")
    raise SystemExit(1 if failures else 0)


if __name__ == "__main__":
    main()
