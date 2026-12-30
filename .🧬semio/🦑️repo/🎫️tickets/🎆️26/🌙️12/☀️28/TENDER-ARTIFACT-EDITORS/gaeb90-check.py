"""Independent minimal GAEB 90 and GAEB 2000 reader, checking the shared fixture without the TypeScript readers."""
import json, pathlib, re, sys

fixture = json.loads(pathlib.Path(sys.argv[1]).read_text(encoding="utf-8"))
expected = [row for row in fixture["document"]["items"] if row["kind"] == "item"]

def dotted(oz):
    return ".".join(part for part in (oz[0:2], oz[2:4], oz[4:8]) if part.strip())

def read90(lines):
    rows, current = [], None
    for number, line in enumerate(lines, 1):
        assert len(line) == 80 and line[74:] == "%06d" % number, line
        kind = line[:2]
        if kind == "21":
            current = {"code": dotted(line[2:11]), "title": "", "quantity": int(line[23:34]) / 1000, "unit": line[34:38].strip(), "price": 0}
            flag, demand, zz = line[11], line[12], line[14:18]
            if demand in "EM":
                current["provisional"] = "excluded" if demand == "E" else "included"
            if flag in "GA":
                current.update(group=str(int(zz[:3])), variant=int(zz[3].strip() or 0))
            rows.append(current)
        elif kind == "23":
            rows.append({"code": dotted(line[2:11]), "price": int(line[12:23]) / 1000, "total": int(line[24:36]) / 100 if line[24:36].strip() else None})
        elif kind == "25" and current:
            current["title"] = (current["title"] + " " + line[2:72].strip()).strip()
    return rows

def read2000(lines):
    text = "\n".join(lines)
    rows = []
    for body in re.findall(r"#begin\[Position\](.*?)#end\[Position\]", text, re.S):
        value = dict(re.findall(r"\[(\w+)\]([^\[]*)\[end\]", body))
        oz = value["OZ"]
        row = {"code": dotted(oz), "title": value["Kurztext"], "quantity": float(value["Menge"].replace(",", ".")), "unit": value["ME"], "price": 0}
        if "Bedarf" in value:
            row["provisional"] = "excluded" if value["Bedarf"] == "E" else "included"
        if "ZZGruppeNr" in value:
            row.update(group=value["ZZGruppeNr"], variant=int(value["ZZLfdNr"]))
        rows.append(row)
    return rows

keys = ("code", "title", "quantity", "unit", "price", "provisional", "group", "variant")
for name, rows in (("d83", read90(fixture["d83"])), ("p83", read2000(fixture["p83"]))):
    assert [{k: r[k] for k in keys if k in r} for r in rows] == [{k: r[k] for k in keys if k in r} for r in expected], name
bids = read90(fixture["bid"]["d84"])
assert {r["code"]: r["price"] for r in bids} == fixture["bid"]["prices"]
assert round(sum(r["total"] or 0 for r in bids), 2) == fixture["bid"]["net"]
assert int(fixture["bid"]["d84"][-1][2:14]) / 100 == fixture["bid"]["net"]
print("fixture confirmed:", len(expected), "positions, D83, P83 and D84")
