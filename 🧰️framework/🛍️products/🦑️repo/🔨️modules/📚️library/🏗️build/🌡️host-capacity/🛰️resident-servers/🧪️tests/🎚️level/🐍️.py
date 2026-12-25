"""🎚️ Independent oracle of the levelled booking of a resident service: prints the booking of every case."""
import json
import math
import pathlib

fixture = json.loads((pathlib.Path(__file__).parent / "🔣️.json").read_text(encoding="utf-8"))


def level(case):
    """🧮️ The admitted booking until the measurement settles, then the held memory plus the margin, never over it."""
    settled = case["observedMegabytes"] > 0 and case["observations"] >= fixture["minimumObservations"] and case["ageMilliseconds"] >= fixture["warmupMilliseconds"]
    return min(case["bookedMegabytes"], math.ceil(case["observedMegabytes"]) + fixture["marginMegabytes"]) if settled else case["bookedMegabytes"]


print(json.dumps([level(case) for case in fixture["cases"]]))
