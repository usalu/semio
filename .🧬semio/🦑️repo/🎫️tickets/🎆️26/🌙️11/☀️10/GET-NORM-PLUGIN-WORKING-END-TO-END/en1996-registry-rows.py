"""📇️ Writes the EN 1996 rows of the NDP registry: numbers the masonry checks used without any registry row that names them. Every row is unverified. Without `--write` a dry run; an optional path names another repository root."""

import json
import pathlib
import sys

ROWS = [
    ("durability.mortar.mx1", "1-1", "EN 1996-1-1 section 4 / EN 1996-2", "least f_m in exposure class MX1", 1.0, "N/mm²", ""),
    ("durability.mortar.mx2", "1-1", "EN 1996-1-1 section 4 / EN 1996-2", "least f_m in exposure class MX2", 2.5, "N/mm²", ""),
    ("durability.mortar.mx3", "1-1", "EN 1996-1-1 section 4 / EN 1996-2", "least f_m in exposure class MX3", 5.0, "N/mm²", ""),
    ("durability.mortar.mx4", "1-1", "EN 1996-1-1 section 4 / EN 1996-2", "least f_m in exposure class MX4", 10.0, "N/mm²", ""),
    ("m01.holes.g1-max", "1-1", "EN 1996-1-1 3.1.1 Table 3.1", "largest hole share of a group 1 unit", 0.25, "", ""),
    ("m01.holes.g2-max", "1-1", "EN 1996-1-1 3.1.1 Table 3.1", "largest hole share of a group 2 unit", 0.55, "", ""),
    ("m03.friction", "1-1", "EN 1996-1-1 3.6.2", "factor of sigma_d in f_vk", 0.4, "", ""),
    ("m14.spread-ratio", "1-1", "EN 1996-1-1 6.1.3", "spread of a concentrated load over the wall height, both sides, per height", 0.5773502691896258, "", "60 degrees to the horizontal down to half the height: 2 * (h/2) * tan 30 degrees"),
    ("m30.sigma-d-ratio", "1-1", "EN 1996-1-1 6.3.1", "largest sigma_d / f_d counted in lateral bending", 0.2, "", ""),
    ("m61.steel-stress", "1-1", "EN 1996-1-1 5.5.2.5", "steel stress behind the span to depth ratios", 310.0, "N/mm²", ""),
    ("m70.bar-joint-margin", "1-1", "EN 1996-1-1 8.2", "bed joint thickness beyond the bar diameter", 0.005, "m", ""),
]


def assumption():
    """🧲️ The own assumption about the position of the vertical steel: no norm value, unverified for good, so no row that cites it can pass."""
    return {
        "id": "ndp.en1996.m40.tension-side",
        "code": "EN 1996",
        "part": "1-1",
        "clause": "own assumption, no clause",
        "symbol": "position of the vertical steel",
        "recommended": None,
        "naDe": None,
        "unit": "",
        "source": {
            "basis": "ownAssumption",
            "reason": {
                "en": "the document does not state the position of the vertical bars; the effective depth assumes that all vertical steel lies on the tension side at the entered cover, so this row is no proof.",
                "de": "das Dokument gibt die Lage der vertikalen Stäbe nicht an; die statische Nutzhöhe setzt voraus, dass alle Vertikalbewehrung auf der Zugseite liegt, mit der eingegebenen Überdeckung; die Zeile ist daher kein Nachweis.",
            },
        },
        "status": "unverified",
        "specRef": "assumption used by the artifact",
        "asWritten": "All vertical steel on the tension side at the entered cover",
        "evidence": "Assumption of this repository, not a norm value. It can never be verified against a print; a field for the bar position would replace it.",
    }


def entry(row):
    """🆕️ A row that awaits its reading of the print."""
    key, part, clause, symbol, value, unit, note = row
    evidence = "source not yet found" + (f"; {note}" if note else "") + "; UNVERIFIED: not read from the printed standard, check it against the clause before release"
    return {"id": f"ndp.en1996.{key}", "code": "EN 1996", "part": part, "clause": clause, "symbol": symbol, "recommended": value, "naDe": value, "unit": unit, "source": {"document": f"DIN EN 1996-{part}/NA", "edition": "to be recorded at verification", "locator": clause}, "status": "unverified", "specRef": "check limits 2026-12-23: number written in the program before the registry row", "asWritten": f"{symbol} = {value} as used by the artifact", "evidence": evidence}


def main():
    named = [a for a in sys.argv[1:] if not a.startswith("--")]
    root = pathlib.Path(named[0]) if named else next(p for p in pathlib.Path(__file__).resolve().parents if (p / "🧰️framework").is_dir())
    path = root / "✏️s/🔌️plugins/📕️norm/⚖️compliance/📜️annex-and-tables/🔖️ndp/🔣️.json"
    text = path.read_text(encoding="utf-8")
    known = {e["id"] for e in json.loads(text)["entries"]}
    new = [e for e in [*map(entry, ROWS), assumption()] if e["id"] not in known]
    for e in new:
        after = min(i for i in known if i > e["id"])
        anchor = f'  {{\n   "id": "{after}",\n'
        assert text.count(anchor) == 1, after
        block = "\n".join("  " + line for line in json.dumps(e, ensure_ascii=False, indent=1).split("\n"))
        text = text.replace(anchor, f"{block},\n{anchor}")
        known.add(e["id"])
    assert [e["id"] for e in json.loads(text)["entries"]] == sorted(known)
    if "--write" in sys.argv:
        path.write_text(text, encoding="utf-8")
    print("written" if "--write" in sys.argv else "dry run:", f"{len(new)} rows added, {len(known)} entries")


if __name__ == "__main__":
    main()
