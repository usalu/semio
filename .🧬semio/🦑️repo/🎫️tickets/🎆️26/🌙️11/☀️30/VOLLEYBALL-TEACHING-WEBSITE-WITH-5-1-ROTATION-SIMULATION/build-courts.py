"""Writes 🗂️catalog/🏟️courts/🔣️.json (handcrafted data kept as a script input of the ticket)."""
import json, glob, os
base = glob.glob("/Users/ueli/Documents/semio/🎓️teaching/*volleyball")[0]
def T(en, de): return {"en": en, "de": de}
def rect(x0, x1, z0, z1): return [{"x": x0, "z": z0}, {"x": x0, "z": z1}, {"x": x1, "z": z1}, {"x": x1, "z": z0}]
src = [
    {"id": "fivb-rules-2025", "title": T("FIVB Official Volleyball Rules 2025-2028", "FIVB Offizielle Volleyball-Spielregeln 2025-2028"), "publisher": "Fédération Internationale de Volleyball", "year": 2025, "edition": "2025-2028: Rule 1 playing area (1.1 dimensions, 1.3 lines, 1.4.2 service zone), Rule 2 net and posts, Rule 7.4 positions", "url": "https://www.fivb.com/wp-content/uploads/2025/01/FIVB-Volleyball_Rules2025_2028-EN-v05.pdf"},
    {"id": "fivb-beach-2025", "title": T("FIVB Official Beach Volleyball Rules 2025-2028", "FIVB Offizielle Beachvolleyball-Regeln 2025-2028"), "publisher": "Fédération Internationale de Volleyball", "year": 2025, "edition": "2025-2028: Rule 1 playing area (1.1.1 dimensions, 1.4.1 service zone), Rule 2 net and posts, Rule 18.2 court switches", "url": "https://www.fivb.com/wp-content/uploads/2025/02/FIVB-BeachVolleyball_Rules2025_2028-EN-v01.pdf"},
]
names = {1: T("Zone 1 (back right)", "Zone 1 (hinten rechts)"), 2: T("Zone 2 (front right)", "Zone 2 (vorne rechts)"), 3: T("Zone 3 (front centre)", "Zone 3 (vorne Mitte)"), 4: T("Zone 4 (front left)", "Zone 4 (vorne links)"), 5: T("Zone 5 (back left)", "Zone 5 (hinten links)"), 6: T("Zone 6 (back centre)", "Zone 6 (hinten Mitte)")}
lanes = {4: ("front", "left", -4.5, -1.5), 3: ("front", "centre", -1.5, 1.5), 2: ("front", "right", 1.5, 4.5), 5: ("back", "left", -4.5, -1.5), 6: ("back", "centre", -1.5, 1.5), 1: ("back", "right", 1.5, 4.5)}
zones = []
for i in (1, 2, 3, 4, 5, 6):
    row, lane, z0, z1 = lanes[i]
    zones.append({"id": str(i), "row": row, "lane": lane, "name": names[i], "polygon": rect(*((-3, 0) if row == "front" else (-9, -3)), z0, z1)})
indoor = {
    "id": "indoor", "discipline": "indoor", "title": T("Indoor court 18 x 9 m", "Hallenfeld 18 x 9 m"),
    "lengthM": 18, "widthM": 9, "lineWidthM": 0.05, "surface": T("Wood or synthetic floor, light colour", "Holz- oder Kunststoffboden, hell"),
    "half": rect(-9, 0, -4.5, 4.5), "zones": zones,
    "attackLine": {"distanceFromNetM": 3.0, "extension": {"segmentM": 0.15, "gapM": 0.2, "totalM": 1.75}},
    "net": {"axisX": 0, "lengthM": {"min": 9.5, "max": 10.0}, "depthM": 1.0, "heightMenM": 2.43, "heightWomenM": 2.24, "postHeightM": 2.55, "postOffsetM": {"min": 0.5, "max": 1.0}},
    "antenna": {"lengthM": 1.8, "diameterM": 0.01, "heightAboveNetM": 0.8, "z": 4.5},
    "freeZone": {"minSideM": 3.0, "minEndM": 3.0, "worldSideM": 5.0, "worldEndM": 6.5, "minHeightM": 7.0},
    "serviceZone": rect(-12, -9, -4.5, 4.5),
    "substitutionZone": rect(-3, 0, 4.5, 6.5),
    "liberoReplacementZone": rect(-9, -3, 4.5, 5.5),
    "notes": [
        T("Line widths of 5 cm lie inside the court dimensions; the attack line is 3 m from the axis of the centre line; the service zone is as wide as the court behind the end line.", "Die 5 cm breiten Linien liegen innerhalb der Spielfeldmaße; die Angriffslinie liegt 3 m von der Mittellinienachse; die Aufschlagzone ist hinter der Grundlinie so breit wie das Feld."),
        T("The depth of the substitution and libero replacement zones outside the sideline is indicative: the rules bound them by the extension of the attack line, the end line and the team bench or scorer's table. They are drawn on the +z side.", "Die Tiefe der Wechsel- und der Liberoeinwechselzone außerhalb der Seitenlinie ist ein Richtwert: Die Regeln begrenzen sie durch die Verlängerung der Angriffslinie, die Grundlinie und die Bank bzw. den Schreibertisch. Sie liegen auf der +z-Seite."),
    ],
    "sources": ["fivb-rules-2025"],
}
beach = {
    "id": "beach", "discipline": "beach", "title": T("Beach court 16 x 8 m", "Beachfeld 16 x 8 m"),
    "lengthM": 16, "widthM": 8, "lineWidthM": 0.05, "surface": T("Levelled sand, at least 40 cm deep", "Eingeebneter Sand, mindestens 40 cm tief"),
    "half": rect(-8, 0, -4, 4),
    "zones": [
        {"id": "left", "row": "any", "lane": "left", "name": T("Left half", "Linke Hälfte"), "polygon": rect(-8, 0, -4, 0)},
        {"id": "right", "row": "any", "lane": "right", "name": T("Right half", "Rechte Hälfte"), "polygon": rect(-8, 0, 0, 4)},
    ],
    "attackLine": None,
    "net": {"axisX": 0, "lengthM": {"min": 8.5, "max": 8.5}, "depthM": 1.0, "heightMenM": 2.43, "heightWomenM": 2.24, "postHeightM": 2.55, "postOffsetM": {"min": 0.7, "max": 1.0}},
    "antenna": None,
    "freeZone": {"minSideM": 3.0, "minEndM": 3.0, "worldSideM": 5.0, "worldEndM": 5.0, "minHeightM": 7.0},
    "serviceZone": rect(-11, -8, -4, 4),
    "substitutionZone": None, "liberoReplacementZone": None,
    "sideSwitch": {"everyPointsSets1And2": 7, "everyPointsDecidingSet": 5},
    "notes": [
        T("No attack line, no zones, no substitutions: every player may attack anywhere. The two halves only name the split of the receiving court.", "Keine Angriffslinie, keine Zonen, keine Wechsel: Jeder darf überall angreifen. Die zwei Hälften benennen nur die Aufteilung des Annahmefeldes."),
        T("The teams switch sides after every 7 points played in total in sets 1 and 2 and after every 5 points in the deciding set.", "Die Teams wechseln die Seiten nach jeweils 7 gespielten Punkten insgesamt in Satz 1 und 2 und nach jeweils 5 Punkten im Entscheidungssatz."),
    ],
    "sources": ["fivb-beach-2025"],
}
doc = {"schema": "semio.volleyball.court/v1", "frame": {"unit": "m", "origin": "court-centre-on-floor", "x": "toward-opponent", "y": "up", "z": "right-of-player-facing-net"}, "sources": src, "courts": [indoor, beach]}
out = os.path.join(base, "🗂️catalog", "🏟️courts", "🔣️.json")
open(out, "w", encoding="utf8").write(json.dumps(doc, ensure_ascii=False, indent=2) + "\n")
print(out)
