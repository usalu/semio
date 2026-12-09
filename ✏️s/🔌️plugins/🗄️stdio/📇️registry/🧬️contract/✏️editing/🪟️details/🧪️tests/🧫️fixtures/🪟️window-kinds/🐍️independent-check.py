"""🐍️ Independent check of the details and source window fixture: rebuilds every part's canonical XML from the snapshot tree the Source window shows, using only the standard library (xml.dom.minidom), and compares it with the fixture's canonical XML. Run: python3 -I 🐍️independent-check.py"""
import json
import pathlib
import sys
from xml.dom import minidom

fixture = json.loads((pathlib.Path(__file__).parent / "🔣️.json").read_text(encoding="utf-8"))


def build(document: minidom.Document, node: dict):
    if node["kind"] == "text":
        return document.createTextNode(node["text"])
    element = document.createElement(node["name"])
    for attribute in node["attrs"]:
        element.setAttribute(attribute["name"], attribute["value"])
    for child in node["children"]:
        element.appendChild(build(document, child))
    return element


def canonical(root: dict) -> str:
    document = minidom.Document()
    document.appendChild(build(document, root))
    return document.documentElement.toxml()


failures = []
parts = fixture["snapshot"]["xmlParts"]
expected = fixture["canonicalPartXml"]
if sorted(part["path"] for part in parts) != sorted(expected):
    failures.append("part paths differ from the canonical XML table")
for part in parts:
    shown = canonical(part["document"]["root"])
    if shown != expected.get(part["path"]):
        failures.append(f"{part['path']}: {shown!r} != {expected.get(part['path'])!r}")
    reparsed = minidom.parseString(expected[part["path"]]).documentElement.toxml()
    if reparsed != shown:
        failures.append(f"{part['path']}: canonical XML does not round-trip through minidom")

details, source = fixture["kinds"]["details"], fixture["kinds"]["source"]
if details["id"] == source["id"] or details["bodyKey"] == source["bodyKey"]:
    failures.append("details and source must be two window kinds")
if details["controls"] != {"en": [], "de": []}:
    failures.append("details window must have no source controls")
if source["controls"] != {"en": ["Apply", "Discard"], "de": ["Anwenden", "Verwerfen"]}:
    failures.append("source window must carry Apply and Discard in both languages")
if fixture["defaultStack"] != [details["id"], source["id"]]:
    failures.append("default layouts stack details and source as tabs")

if failures:
    print("\n".join(failures))
    sys.exit(1)
print(f"ok: {len(parts)} parts reproduce their canonical XML; 2 window kinds")
