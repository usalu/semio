"""🔥️ Adds the heating of stainless steel in fire to the NDP registry as unverified rows: read in Gardner and Ng (2006), which names EN 1993-1-2 as its source, not in the standard itself. `python3 -B en1993-stainless-fire-rows.py <registry.json>`"""
import json, pathlib, sys

registry = pathlib.Path(sys.argv[1])
PAPER = "Read in L. Gardner and K. T. Ng, Temperature development in structural stainless steel sections exposed to fire, Fire Safety Journal 41 (2006) 185-203, author manuscript, {where}, which gives EN 1993-1-2 as the source. Not compared with the standard."
def row(key, symbol, value, unit, clause, where):
    return {"id": f"ndp.en1993.1-2.stainless-fire.{key}", "code": "EN 1993", "part": "1-2", "clause": clause, "symbol": symbol, "recommended": value, "naDe": value, "unit": unit, "source": {"document": "EN 1993-1-2", "edition": "to be recorded at verification", "locator": clause}, "status": "unverified", "specRef": "norm-en1993-2026-12-22.md", "asWritten": "Heating of a stainless member by 4.2.5", "evidence": PAPER.format(where=where)}

ROWS = [
    row("emissivity", "surface emissivity of stainless steel", 0.4, "", "2.2(2)", "page 8"),
    row("specific-heat.constant", "c_a of stainless steel, constant", 450.0, "J/(kg K)", "Annex C", "Eq. (1), page 7"),
    row("specific-heat.cubic", "c_a of stainless steel, cubic factor", 1.34e-07, "", "Annex C", "Eq. (1), page 7"),
    row("specific-heat.linear", "c_a of stainless steel, linear factor", 0.28, "", "Annex C", "Eq. (1), page 7"),
    row("specific-heat.quadratic", "c_a of stainless steel, quadratic factor, subtracted", 0.000291, "", "Annex C", "Eq. (1), page 7"),
]
document = json.loads(registry.read_text(encoding="utf-8"))
known = {entry["id"] for entry in document["entries"]}
if known & {added["id"] for added in ROWS}: sys.exit("already applied")
document["entries"] = sorted(document["entries"] + ROWS, key=lambda entry: entry["id"])
registry.write_text(json.dumps(document, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
print(len(ROWS), "rows added")
