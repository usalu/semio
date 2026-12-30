"""Compose the shared GAEB 90 / GAEB 2000 fixture from the column table in gaeb90.md, without the TypeScript writers."""
import json, pathlib, sys

def item(code, title, quantity, unit, description="", price=0, **flags):
    return {"id": code, "kind": "item", "code": code, "title": title, "description": description, "quantity": quantity, "price": price, "unit": unit, **flags}

def section(code, title, description=""):
    return {"id": code, "kind": "section", "code": code, "title": title, "description": description, "quantity": 0, "price": 0, "unit": ""}

def note(index, title, description=""):
    return {**section("", title, description), "id": "note-%d" % index, "kind": "note"}

items = [
    note(0, "Vorbemerkung", "Alle Maße vor Ort prüfen.\nLärmschutz beachten."),
    section("01", "Gartenmauer", "Arbeiten an der Südseite."),
    section("01.01", "Gründung"),
    item("01.01.0010", "Graben für Streifenfundament ausheben", 12.5, "m³", "Boden seitlich lagern.\n\nTiefe bis 0,80 m."),
    item("01.01.0020", "Wasserhaltung", 1, "psch", provisional="excluded"),
    item("01.01.0030", "Sauberkeitsschicht", 18.25, "m²", provisional="included"),
    section("01.02", "Mauerwerk"),
    item("01.02.0010", "Mauer aus Klinker", 9.6, "m²", group="1", variant=0),
    item("01.02.0020", "Mauer aus Kalksandstein", 9.6, "m²", group="1", variant=1),
    item("01.02.0030", "Abdeckplatte liefern und setzen", 8, "St"),
]
document = {"title": "Gartenmauer Lindenweg", "number": "GM-7", "client": "Stadt Beispiel", "currency": "EUR", "date": "2026-03-09", "tax": 0, "items": items}

def record(parts):
    line = ""
    for column, text in parts:
        assert len(line) <= column - 1, (line, column, text)
        line = line.ljust(column - 1) + text
    return line

def d90(phase, bid=None):
    rows = []
    def add(kind, *parts):
        rows.append(record([(1, kind), *parts]))
    add("00", (11, phase), (13, " " if bid else "L"), (14, document["number"]), (63, "1122PPPP0"), (72, "90"))
    add("01", (3, document["title"]), (43, "09.03.26"))
    add("02", (3, document["title"]))
    add("03", (3, document["client"]))
    if bid:
        for line in bid:
            add("04", (3, line))
    add("08", (3, "EUR"), (9, "Euro"))
    return rows, add

def finish(rows):
    return [row.ljust(74) + "%06d" % (index + 1) for index, row in enumerate(rows)]

def oz(code):
    return code.replace(".", "")

rows, add = d90("83")
add("20"); add("25", (3, "Vorbemerkung")); add("26", (6, "Alle Maße vor Ort prüfen.")); add("26", (6, "Lärmschutz beachten."))
add("11", (3, "01"), (12, "N")); add("12", (3, "Gartenmauer")); add("26", (6, "Arbeiten an der Südseite."))
add("11", (3, "0101"), (12, "N")); add("12", (3, "Gründung"))
def position(row, demand="N", kind="N", zz=""):
    add("21", (3, oz(row["code"])), (12, kind + demand + "N"), (15, zz), (24, "%011d" % round(row["quantity"] * 1000)), (35, row["unit"]))
    add("25", (3, row["title"]))
    for line in row["description"].split("\n") if row["description"] else []:
        add("26", (6, line)) if line else add("26")
position(items[3]); position(items[4], "E"); position(items[5], "M")
add("31", (3, "0101"))
add("11", (3, "0102"), (12, "N")); add("12", (3, "Mauerwerk"))
position(items[7], kind="G", zz="  1"); position(items[8], kind="A", zz="  11"); position(items[9])
add("31", (3, "0102")); add("31", (3, "01"))
add("99", (70, "00006"))
d83 = finish(rows)

prices = {"01.01.0010": 48.5, "01.01.0020": 250, "01.01.0030": 7.125, "01.02.0010": 92, "01.02.0020": 71.4, "01.02.0030": 36}
rows, add = d90("84", ["Mauerbau Muster GmbH", "Weg 1", "12345 Ort"])
def cents(value):
    return int(value * 100 + 0.5 + 1e-7)
totals = {"01.01.0010": 606.25, "01.01.0030": 130.03, "01.02.0010": 883.2, "01.02.0030": 288}
def priced(code):
    parts = [(3, oz(code)), (13, "%011d" % round(prices[code] * 1000))]
    if code in totals:
        parts.append((25, "%012d" % cents(totals[code])))
    add("23", *parts)
for code in ["01.01.0010", "01.01.0020", "01.01.0030"]:
    priced(code)
add("32", (3, "0101"), (13, "%012d" % cents(736.28)))
for code in ["01.02.0010", "01.02.0020", "01.02.0030"]:
    priced(code)
add("32", (3, "0102"), (13, "%012d" % cents(1171.2)))
add("32", (3, "01"), (13, "%012d" % cents(1907.48)))
add("99", (3, "%012d" % cents(1907.48)), (26, "%012d" % cents(1907.48)), (70, "00006"))
d84 = finish(rows)

p83 = """#begin[GAEB]
 #begin[GAEBInfo]
  [Version]1.2[end]
  [VersMon]3[end]
  [VersJahr]2002[end]
  [Datum]09.03.2026[end]
  [ProgSystem]semio Tender[end]
  [Zeichensatz]ANSI[end]
 #end[GAEBInfo]
 #begin[PrjInfo]
  [Bez]Gartenmauer Lindenweg[end]
  [Wae]EUR[end]
  [WaeBez]Euro[end]
 #end[PrjInfo]
 #begin[Vergabe]
  [DP]83[end]
  #begin[VergabeInfo]
   [Wae]EUR[end]
   [WaeBez]Euro[end]
  #end[VergabeInfo]
  #begin[AG]
   #begin[Adresse]
    [Name1]Stadt Beispiel[end]
   #end[Adresse]
  #end[AG]
  #begin[AN]
  #end[AN]
  #begin[LV]
   #begin[LVInfo]
    [Name]GM-7[end]
    [Bez]Gartenmauer Lindenweg[end]
    [Datum]09.03.2026[end]
    [KurzLang]1[end]""".split("\n")
for kind, length in [("LVStufe", 2), ("LVStufe", 2), ("Position", 4)]:
    p83 += ["    #begin[LVGlied]", "     [Typ]%s[end]" % kind, "     [Laenge]%d[end]" % length, "    #end[LVGlied]"]
p83 += ["   #end[LVInfo]"]

def describe(depth, title, description):
    pad = " " * depth
    out = [pad + "#begin[Beschreibung]"]
    if title is not None:
        out.append(pad + " [Kurztext]%s[end]" % title)
    if description:
        out += (pad + " [Langtext]" + description.replace("\n", "\n" + pad + " ") + "[end]").split("\n")
    return out + [pad + "#end[Beschreibung]"]

def p_position(depth, row):
    pad = " " * depth
    out = [pad + "#begin[Position]", pad + " [OZ]%s[end]" % oz(row["code"])]
    if "group" in row:
        out += [pad + " [ZZGruppeNr]%s[end]" % row["group"], pad + " [ZZLfdNr]%d[end]" % row["variant"]]
    if "provisional" in row:
        out.append(pad + " [Bedarf]%s[end]" % ("E" if row["provisional"] == "excluded" else "M"))
    quantity = ("%.3f" % row["quantity"]).replace(".", ",")
    out += [pad + " [Menge]%s[end]" % quantity, pad + " [ME]%s[end]" % row["unit"]]
    return out + describe(depth + 1, row["title"], row["description"]) + [pad + "#end[Position]"]

p83 += ["   #begin[Hinweis]"] + describe(4, "Vorbemerkung", items[0]["description"]) + ["   #end[Hinweis]"]
p83 += ["   #begin[LVBereich]", "    [OZ]01[end]", "    [Bez]Gartenmauer[end]", "    #begin[Hinweis]"] + describe(5, None, items[1]["description"]) + ["    #end[Hinweis]"]
p83 += ["    #begin[LVBereich]", "     [OZ]0101[end]", "     [Bez]Gründung[end]"]
for row in items[3:6]:
    p83 += p_position(5, row)
p83 += ["    #end[LVBereich]", "    #begin[LVBereich]", "     [OZ]0102[end]", "     [Bez]Mauerwerk[end]"]
for row in items[7:]:
    p83 += p_position(5, row)
p83 += ["    #end[LVBereich]", "   #end[LVBereich]", "  #end[LV]", " #end[Vergabe]", "#end[GAEB]"]

fixture = {"document": document, "d83": d83, "p83": p83, "bid": {"bidder": {"name": "Mauerbau Muster GmbH", "street": "Weg 1", "postalCode": "12345", "city": "Ort"}, "date": "2026-03-09", "prices": prices, "net": 1907.48, "d84": d84}}
pathlib.Path(sys.argv[1]).write_text(json.dumps(fixture, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
