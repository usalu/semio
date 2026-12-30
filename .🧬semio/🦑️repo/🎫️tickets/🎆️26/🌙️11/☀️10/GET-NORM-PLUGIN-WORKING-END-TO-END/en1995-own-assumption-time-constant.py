"""✋️ Turns `ndp.en1995.creep.time-constant-years` into an own assumption: EN 1995-1-1 gives the end value of the creep deflection only, no curve over time.

`python3 -I en1995-own-assumption-time-constant.py <registry.json>`; run the codegen next to the registry afterwards, `--check` first. Refuses to write when any other row would change.
"""

import json, pathlib, sys

ID = "ndp.en1995.creep.time-constant-years"
SOURCE = {
    "basis": "ownAssumption",
    "reason": {
        "en": "EN 1995-1-1 fixes only the end value of the creep deflection, not its course over time; this repository draws the course as 1 - exp(-t/tau) with tau = 5 years.",
        "de": "EN 1995-1-1 legt nur den Endwert der Kriechverformung fest, nicht ihren zeitlichen Verlauf; dieses Repository zeichnet den Verlauf als 1 - exp(-t/tau) mit tau = 5 Jahren.",
    },
}
path = pathlib.Path(sys.argv[1])
text = path.read_text(encoding="utf-8")
document = json.loads(text)
rows = document if isinstance(document, list) else next(v for v in document.values() if isinstance(v, list))
row = next(r for r in rows if r["id"] == ID)
render = lambda value: json.dumps(value, ensure_ascii=False, indent=1).replace("\n", "\n  ")
old = render(row)
assert text.count(old) == 1, "the row is not written as expected"
row.update(clause="course of creep over time, no clause", source=SOURCE, specRef="assumption used by the artifact", evidence="Assumption of this repository, not a norm value. It can never be verified against a print.")
path.write_text(text.replace(old, render(row)), encoding="utf-8")
