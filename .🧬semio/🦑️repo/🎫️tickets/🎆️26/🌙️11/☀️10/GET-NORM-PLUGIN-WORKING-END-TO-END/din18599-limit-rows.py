"""🏛️ Adds the 22 registry rows of the DIN V 18599 limits (19 of the GModG, 3 temperature factors) to the registry. `python3 -I -B din18599-limit-rows.py <root> [--write]`; run the registry generator afterwards."""

import json
import pathlib
import sys

ROOT = pathlib.Path(sys.argv[1])
NDP = ROOT / "✏️s/🔌️plugins/📕️norm/⚖️compliance/📜️annex-and-tables/🔖️ndp"
READ = "UNVERIFIED in the registry: the value equals the official text at https://www.gesetze-im-internet.de/geg/{page}, read on 2026-12-23. The registry law accepts only library evidence for a verified row."
OPEN = "UNVERIFIED: used by the artifact, not compared with the printed standard."


def row(name, code, clause, symbol, value, unit, document, edition, written, evidence):
    source = {"document": document, "edition": edition, "locator": clause}
    return {"id": name, "code": code, "part": "", "clause": clause, "symbol": symbol, "recommended": value, "naDe": value, "unit": unit, "source": source, "status": "unverified", "specRef": f"{document} {clause}", "asWritten": written, "evidence": evidence}


def act(name, clause, page, symbol, value, unit, written):
    return row(f"ndp.din18599.gmodg.{name}", "DIN V 18599", clause, symbol, value, unit, "GModG", "consolidated text read on 2026-12-23", written, READ.format(page=page))


def rows():
    found = [
        act("section15.primary-energy-factor", "§15 (1), §18 (1)", "__15.html", "Q_P / Q_P,Ref", 0.55, "", "Annual primary energy at most 0.55 times that of the reference building"),
        act("section16.ratio", "§16", "__16.html", "H'_T / H'_T,Ref", 1.0, "", "Specific transmission heat loss at most 1.0 times that of the reference building"),
        act("annex1.delta-u-wb", "Annex 1 item 2", "anlage_1.html", "dU_WB,Ref", 0.05, "W/m2K", "Thermal-bridge surcharge 0.05"),
    ]
    for name, item, symbol, value in (("wall-outdoor", "1.1", "exterior wall, ceiling to outdoor air", 0.28), ("ground-unheated", "1.2", "component to ground or unheated rooms", 0.35), ("roof", "1.3", "roof, top ceiling, wall to attic", 0.2), ("window", "1.4", "window, glazed door", 1.3), ("roof-glazing", "1.5", "roof window, glass roof, rooflight strip", 1.4), ("roof-dome", "1.6", "rooflight dome", 2.7), ("door", "1.7", "exterior door", 1.8)):
        found.append(act(f"annex1.u.{name}", f"Annex 1 item {item}", "anlage_1.html", f"U_Ref {symbol}", value, "W/m2K", f"U = {value}"))
    for name, number, normal, reduced in (("opaque", 1, 0.28, 0.5), ("transparent", 2, 1.5, 2.8), ("curtain-wall", 3, 1.5, 3.0), ("roof-glazing", 4, 2.5, 3.1)):
        for level, setpoint, value in (("normal", "at least 19 degC", normal), ("reduced", "12 to below 19 degC", reduced)):
            found.append(act(f"annex3.{name}.{level}", f"Annex 3 no. {number}", "anlage_3.html", f"mean U {name}, {setpoint}", value, "W/m2K", f"U = {value}"))
    found.append(act("annex3.weight", "Annex 3", "anlage_3.html", "weight to unheated rooms (attics excepted) or ground", 0.5, "", "Weight 0.5"))
    for name, symbol, value in (("ground", "F_x ground", 0.6), ("unheated", "F_x unheated room", 0.5), ("attic", "F_x unheated attic", 0.5)):
        found.append(row(f"ndp.din18599.f-x.{name}", "DIN V 18599", "temperature correction factors", symbol, value, "", "DIN V 18599-2:2018-09", "to be recorded at verification", f"{symbol} = {value}", OPEN))
    return found


def main():
    registry = NDP / "🔣️.json"
    text = registry.read_text(encoding="utf-8")
    entries = json.loads(text)["entries"]
    known = {entry["id"] for entry in entries}
    added = [entry for entry in rows() if entry["id"] not in known]
    dump = lambda items: json.dumps({"entries": items}, ensure_ascii=False, indent=1) + "\n"
    if dump(entries) != text:
        sys.exit("the registry is not in its canonical form")
    if "--write" in sys.argv:
        registry.write_text(dump(sorted(entries + added, key=lambda entry: entry["id"])), encoding="utf-8")
    print(f"{len(added)} rows {'added' if '--write' in sys.argv else 'to add'}")


main()
