"""🛠 One-shot: pin the 2025-2028 FIVB editions in courts, systems and balls (sources dropped for 2021-2024)."""
import json, re
from pathlib import Path

V = Path("/Users/ueli/Documents/semio/🎓️teaching/🏐️volleyball")
T = Path(__file__).resolve().parent.parent
IURL = "https://www.fivb.com/wp-content/uploads/2025/01/FIVB-Volleyball_Rules2025_2028-EN-v05.pdf"
BURL = "https://www.fivb.com/wp-content/uploads/2025/02/FIVB-BeachVolleyball_Rules2025_2028-EN-v01.pdf"
ED = {
    "courts": ("2025-2028: Rule 1 playing area (1.1 dimensions, 1.3 lines, 1.4.2 service zone), Rule 2 net and posts, Rule 7.4 positions", "2025-2028: Rule 1 playing area (1.1.1 dimensions, 1.4.1 service zone), Rule 2 net and posts, Rule 18.2 court switches"),
    "5-1": ("2025-2028: Rule 7.4 positions (7.4.1 numbering, 7.4.2 relative positions, 7.4.3 feet decide; since 2025 only the receiving team must stand in rotational order), Rule 7.6 rotation, Rule 19 libero", "2025-2028: Rule 18.2.1 court switches every 7 points (sets 1-2) and 5 points (set 3)"),
    "beach-2": (None, "2025-2028: Rule 18.2.1 court switches every 7 points (sets 1-2) and 5 points (set 3)"),
}
BT = ("FIVB Official Beach Volleyball Rules 2025-2028", "FIVB Offizielle Beachvolleyball-Regeln 2025-2028")


def fix(doc, key):
    out = []
    for s in doc["sources"]:
        if s["id"].endswith("2021"):
            continue
        if s["id"] == "fivb-rules-2025":
            s["edition"], s["url"] = ED[key][0], IURL
        if s["id"] == "fivb-beach-2025":
            s["edition"], s["url"] = ED[key][1], BURL
            s["title"] = {"en": BT[0], "de": BT[1]}
        out.append(s)
    doc["sources"] = out
    def walk(o):
        if isinstance(o, dict):
            for v in o.values(): walk(v)
            if isinstance(o.get("sources"), list) and o["sources"] and isinstance(o["sources"][0], str):
                o["sources"] = [x for x in o["sources"] if not x.endswith("2021")]
        elif isinstance(o, list):
            for v in o: walk(v)
    walk(doc)


for key, rel in (("courts", "🗂️catalog/🏟️courts/🔣️.json"), ("5-1", "🗂️catalog/🔄️systems/5-1/🔣️.json"), ("beach-2", "🗂️catalog/🔄️systems/beach-2/🔣️.json")):
    p = V / rel
    d = json.loads(p.read_text())
    fix(d, key)
    p.write_text(json.dumps(d, ensure_ascii=False, indent=2) + "\n")

b = V / "🗂️catalog/🏐️balls/🔣️.json"
s = b.read_text()
s = s.replace("FIVB Official Volleyball Rules (current edition), Rule 3.1 Ball", "FIVB Official Volleyball Rules 2025-2028, Rule 3.1 Standards")
s = s.replace("FIVB Beach Volleyball Rules (current edition), Rule 3 Ball", "FIVB Official Beach Volleyball Rules 2025-2028, Rule 3.1 Standards")
b.write_text(s)

for name, keys in (("build-courts.py", None), ("build-systems.py", None)):
    p = T / name
    t = p.read_text()
    t = "\n".join(l for l in t.split("\n") if not re.match(r'\s+\{"id": "fivb-(rules|beach)-2021"', l))
    t = t.replace('"fivb-rules-2021", ', "").replace('"fivb-beach-2021", ', "")
    p.write_text(t)
