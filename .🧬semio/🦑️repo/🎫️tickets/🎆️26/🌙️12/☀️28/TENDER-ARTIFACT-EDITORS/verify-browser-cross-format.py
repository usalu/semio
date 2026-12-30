from decimal import Decimal
import json
from pathlib import Path
import subprocess
from xml.etree import ElementTree
from zipfile import ZipFile

ticket = Path(__file__).parent
files = ticket / "🗑️generated" / "portable-wire"
document = json.loads((ticket / "browser-cross-format.json").read_text(encoding="utf-8"), parse_float=Decimal)
priced = {row["code"]: (Decimal(row["quantity"]), Decimal(row["price"]), row["unit"])
          for row in document["items"] if row["kind"] == "item"}

def text(node, tag):
    value = node.findtext(".//{*}" + tag)
    assert value is not None, tag
    return value

def gaeb_positions(node, prefix=""):
    for child in node:
        kind = child.tag.rsplit("}", 1)[-1]
        if kind == "BoQCtgy":
            yield from gaeb_positions(child, prefix + child.attrib["RNoPart"] + ".")
        elif kind == "Item":
            yield prefix + child.attrib["RNoPart"], (Decimal(text(child, "Qty")), Decimal(text(child, "UP")), text(child, "QU"))
        else:
            yield from gaeb_positions(child, prefix)

gaeb = ElementTree.parse(files / "portable.x82").getroot()
assert text(gaeb, "DP") == "82"
assert text(gaeb, "Cur") == document["currency"]
assert dict(gaeb_positions(gaeb)) == priced

onlv_path = files / "portable.onlv"
onlv = ElementTree.parse(onlv_path).getroot()
assert text(onlv, "wkz") == document["currency"]
assert {node.attrib["nr"]: (Decimal(text(node, "lvmenge")), Decimal(text(node, "preis/{*}gesamt")), text(node, "einheit"))
        for node in onlv.iterfind(".//{*}position") if node.find(".//{*}lvmenge") is not None} == priced
schema, = files.glob("schema_a2063_2021-03-15/**/onlv.xsd")
validator = ["xmllint", "--nonet", "--noout", "--schema", str(schema)]
subprocess.run([*validator, str(onlv_path)], check=True)
original = onlv_path.read_bytes()
precise = original.replace(b">12.34</lvmenge>", b">12.345</lvmenge>")
assert precise != original
refused = subprocess.run([*validator, "-"], input=precise, capture_output=True)
assert refused.returncode != 0 and b"fractionDigits" in refused.stderr, refused.stderr

with ZipFile(files / "portable.crbx") as archive:
    assert archive.testzip() is None
    wire = archive.read("SIAFILE.e1s").decode("utf-8").splitlines()
rows = [line for line in wire if line.startswith("G") and line[41:42] == "6"]
units = {line[:13]: line[58:].strip() for line in wire if line.startswith("G") and line[41:42] == "5"}
assert {f"{line[1:4]}.{line[7:10]}.{line[10:13]}":
        (Decimal(line[44:58]) / 1000, Decimal(line[61:74]) / 100, units[line[:13]]) for line in rows} == priced
assert json.loads((files / "portable.tendering").read_text(encoding="utf-8"), parse_float=Decimal) == document
print("Four portable files verified independently; Austrian Standards ONLV schema rejects a third quantity decimal.")
