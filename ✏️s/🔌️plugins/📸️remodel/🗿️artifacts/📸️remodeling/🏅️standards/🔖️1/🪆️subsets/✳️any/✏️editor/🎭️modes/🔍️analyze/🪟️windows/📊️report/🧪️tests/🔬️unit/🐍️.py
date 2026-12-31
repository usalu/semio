# 🛰️ Independent rounding and unit oracle of the quality table vector.
import json, math, pathlib

fixture = json.loads((pathlib.Path(__file__).parent.parent / "🧫️fixtures" / "🔣️.json").read_text())
report = fixture["report"]
for language in fixture["languages"]:
    mark = "," if language["locale"] == "de" else "."
    number = lambda value, digits: f"{value:.{digits}f}".replace(".", mark)
    expected = [
        number(report["reprojectionRmsPx"], 2) + " px",
        number(report["registeredFrameRatio"] * 100, 0) + " %",
        number(report["meanTrackLength"], 1),
        number(report["gcpCheckpointRmse"], 3) + " m",
    ]
    assert [value for _, value in language["rows"][:4]] == expected, (language["locale"], expected)
    assert language["rows"][5][1] == f"{math.floor(report['watertight']['filledAreaShare'] * 100)} %"
    assert not any(name in str(language["rows"]) for name in report if name != name.lower()), "a raw key reached the table"
print("ok")
