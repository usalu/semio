# 🛰️ Independent reading of the notice rule: only an ended run speaks, and it names the counts when photos are missing.
import json, pathlib

fixture = json.loads((pathlib.Path(__file__).parent.parent / "🧫️fixtures" / "🔣️.json").read_text())
for case in fixture["cases"]:
    failed = case["state"] == "faulted"
    ended = failed or case["state"] == "complete"
    speaks = ended and (failed or case["ending"] is not None)
    assert (case["en"] is not None) == speaks == (case["de"] is not None), case["id"]
    if speaks:
        partly = case["ending"] is not None and case["ending"][0] < case["ending"][1]
        for language, between in (("en", " of "), ("de", " von ")):
            assert (between.join(map(str, case["ending"] or [])) in case[language]) == partly if case["ending"] else not any(c.isdigit() for c in case[language]), case["id"]
print("ok")
