"""🔖️ Edits the EN 1997 rows of the shared registry `🔣️.json`: adds the three EQU soil-strength rows `ndp.en1997.upl.<p|t|a>.equphi` and records four values no standard gives as own assumptions, with N_kt = 20 at the cautious end: `python3 -I en1997-registry-rows.py <norm plugin folder> [--apply]`; without `--apply` it only reports. The generator `🔖️ndp/🏭️codegen/🐍️.py` writes the Rust table afterwards."""

import json
import pathlib
import sys

REGISTRY = pathlib.Path(sys.argv[1]) / "⚖️compliance" / "📜️annex-and-tables" / "🔖️ndp" / "🔣️.json"
PART_1 = "https://www.ngm2016.com/uploads/2/1/7/9/21790806/eurocode_7_-_geotechnical_designen.1997.1.2004.pdf"
PART_2 = "https://www.phd.eng.br/wp-content/uploads/2015/02/en.1997.2.2007-1.pdf"
READ = "read on 2026-12-22"
OPEN_DE = "The German annex and DIN 1054 were not read."
EQU_CLAUSE = "Table A.2 / A 2.2"
EQU = {"p": ("persistent", 1.25, 1.0), "t": ("transient", 1.25, 1.0), "a": ("accidental", 1.0, 1.0)}
NKT_CLAUSE = "EN 1997-2 4.3.4.1(3)"
NKT_READ = f"EN 1997-2:2007 4.3.4.1(3) states no number and has N_kt estimated from local experience or reliable correlations (page 43, {READ}, {PART_2}#page=45). {OPEN_DE}"
VALUES = {"ndp.en1997.2.cpt-nkt": 20.0}
ASSUMED = {
    "ndp.en1997.7.7.lateral-deflection-limit": (
        "EN 1997-1 7.7.4 and 2.4.9",
        "EN 1997-1 7.7.4 names no limit for the transverse displacement of a pile and 2.4.9 has the limits set for each design; this repository assumes 10 mm at the pile head.",
        "EN 1997-1 7.7.4 nennt keine Grenze für die Querverschiebung eines Pfahls, und nach 2.4.9 sind die Grenzwerte je Entwurf festzulegen; dieses Repository nimmt 10 mm am Pfahlkopf an.",
        "Assumed head deflection limit of a transversely loaded pile, 10 mm",
        f"EN 1997-1:2004 7.7.4 lists only what the assessment takes into account (pages 87 and 88), 2.4.9(1)P requires limiting values and lets the national annex set them (page 35), {READ}, {PART_1}#page=89. {OPEN_DE}",
    ),
    "ndp.en1997.2.cpt-nkt": (
        NKT_CLAUSE,
        "EN 1997-2 4.3.4.1(3) leaves N_kt to local experience or reliable correlations; without a value on the layer this repository assumes 20, the cautious end of its range 15 to 20 that gives the lower c_u.",
        "EN 1997-2 4.3.4.1(3) überlässt N_kt der örtlichen Erfahrung oder belastbaren Korrelationen; ohne Wert an der Schicht nimmt dieses Repository 20 an, das vorsichtige Ende seines Bereichs 15 bis 20 mit dem niedrigeren c_u.",
        "Assumed N_kt = 20 for a layer without its own value; a calibrated project value is entered per soil layer (cptNkt)",
        NKT_READ,
    ),
    "ndp.en1997.2.cpt-nkt-range.min": (
        NKT_CLAUSE,
        "EN 1997-2 4.3.4.1(3) gives no range for N_kt; this repository takes 15 as the lower end of its plausibility range and warns below it.",
        "EN 1997-2 4.3.4.1(3) nennt keinen Bereich für N_kt; dieses Repository nimmt 15 als unteres Ende seines Plausibilitätsbereichs an und warnt darunter.",
        "Assumed lower end of the plausible range of N_kt; a layer value outside the range is reported as a warning, never changed",
        NKT_READ,
    ),
    "ndp.en1997.2.cpt-nkt-range.max": (
        NKT_CLAUSE,
        "EN 1997-2 4.3.4.1(3) gives no range for N_kt; this repository takes 20 as the upper end of its plausibility range and warns above it.",
        "EN 1997-2 4.3.4.1(3) nennt keinen Bereich für N_kt; dieses Repository nimmt 20 als oberes Ende seines Plausibilitätsbereichs an und warnt darüber.",
        "Assumed upper end of the plausible range of N_kt; a layer value outside the range is reported as a warning, never changed",
        NKT_READ,
    ),
}


def equ_row(key):
    """⚖️ The EQU soil-strength row of one design situation; only the EN values of Table A.2 were read in print."""
    situation, en, de = EQU[key]
    row = {
        "id": f"ndp.en1997.upl.{key}.equphi", "code": "EN 1997", "part": "1", "clause": EQU_CLAUSE, "symbol": f"equphi {situation}", "recommended": en, "naDe": de, "unit": "",
        "source": {"document": "DIN 1054:2021-04", "edition": "to be recorded at verification", "locator": EQU_CLAUSE},
        "status": "unverified", "specRef": "source not yet found", "asWritten": f"equphi {situation}: EN {en} / DE {de}", "evidence": "",
    }
    if key != "a":
        read = f"EN 1997-1:2004 Table A.2 gives 1.25 for the angle of shearing resistance (on tan φ') and for effective cohesion (page 129, {READ}, {PART_1}#page=131)."
        row |= {"specRef": "EN 1997-1:2004 Table A.2; German value: source not yet found", "evidence": f"{read} {OPEN_DE} The registry law accepts `verified` only with a named library as evidence, so the row stays unverified."}
    return row


text = REGISTRY.read_text(encoding="utf8")
registry = json.loads(text)
entries = registry["entries"]
assert json.dumps(registry, ensure_ascii=False, indent=1) == text.rstrip("\n"), "the registry has another layout"
known = {entry["id"]: entry for entry in entries}
for key in EQU:
    row = equ_row(key)
    if row["id"] not in known:
        entries.insert(next(i for i, entry in enumerate(entries) if entry["id"] == f"ndp.en1997.upl.{key}.equq"), row)
        print("adds", row["id"], "EN", row["recommended"], "DE", row["naDe"])
for name, (clause, en, de, written, evidence) in ASSUMED.items():
    entry = known[name]
    value = VALUES.get(name)
    wanted = {"clause": clause, "source": {"basis": "ownAssumption", "reason": {"en": en, "de": de}}, "status": "unverified", "specRef": "assumption used by the artifact", "asWritten": written, "evidence": f"Assumption of this repository, not a norm value. {evidence} It can never be verified against a print."}
    wanted |= {} if value is None else {"recommended": value, "naDe": value}
    if any(entry[key] != held for key, held in wanted.items()):
        entry |= wanted
        print("records as own assumption", name, entry["recommended"], entry["naDe"])
if "--apply" in sys.argv:
    REGISTRY.write_text(json.dumps(registry, ensure_ascii=False, indent=1) + text[len(text.rstrip("\n")):], encoding="utf8")
