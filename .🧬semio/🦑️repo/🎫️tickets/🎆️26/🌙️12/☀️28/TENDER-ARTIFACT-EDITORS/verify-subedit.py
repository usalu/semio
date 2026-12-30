from copy import deepcopy
import json
from pathlib import Path
import subprocess
import xml.etree.ElementTree as ET
from zipfile import ZipFile

root = Path(__file__).parent
output = root / "🗑️generated" / "subedit"
fixture = json.loads(Path("✏️s/🔌️plugins/📑️tender/formats/tests/gaeb-subedit.json").read_text(encoding="utf-8"))
paths = {
    "title": "Description/CompleteText/OutlineText/OutlTxt/TextOutlTxt",
    "detail": "Description/CompleteText/DetailTxt/Text",
    "quantity": "Qty",
    "unit": "QU",
    "price": "UP",
}


def canonical(node):
    return ET.canonicalize(ET.tostring(node, encoding="unicode"))


def validate(name, phase):
    schema = f"GAEB_DA_XML_{phase}_3.4_2026-09.xsd"
    subprocess.run(["xmllint", "--nonet", "--noout", "--schema", schema, name], cwd=output, check=True)
    document = ET.parse(output / name).getroot()
    assert document.findtext(".//{*}DP") == phase, name
    return document


def target(document, edit):
    parent = document.find(".//{*}BoQCtgy[@RNoPart='01']/{*}BoQBody/{*}Itemlist/{*}Item[@RNoPart='01']")
    assert parent is not None
    matches = [node for node in parent.findall("{*}SubDescr") if int(node.findtext("{*}SubDNo")) == edit["number"]]
    assert len(matches) == 1
    path = "/".join("{*}" + part for part in paths[edit["field"]].split("/"))
    node = matches[0].find(path)
    assert node is not None, edit
    return matches[0], node


def value(node, field):
    if field in ("title", "detail"):
        return "\n".join("".join(p.itertext()) for p in node.findall("{*}p"))
    return node.text


def compare(source, revised, edits):
    for edit in edits:
        source_parent, before = target(source, edit)
        revised_parent, after = target(revised, edit)
        assert value(before, edit["field"]) == edit["before"], edit
        assert value(after, edit["field"]) == edit["after"], edit
        source_ancestor = next(node for node in source_parent.iter() if before in list(node))
        revised_ancestor = next(node for node in revised_parent.iter() if after in list(node))
        source_index = list(source_ancestor).index(before)
        revised_index = list(revised_ancestor).index(after)
        assert source_index == revised_index, edit
        revised_ancestor.remove(after)
        revised_ancestor.insert(revised_index, deepcopy(before))
    assert canonical(source) == canonical(revised), "Unrelated XML changed"


with ZipFile(root / "🗑️generated" / "lv.zip") as archive:
    for member in [f"GAEB_DA_XML_{phase}_3.4_2026-09.xsd" for phase in ("80", "81", "82", "83")] + ["GAEB_DA_XML_Lib_3.4_2026-09.xsd"]:
        (output / member).write_bytes(archive.read(member))

for phase in ("80", "81", "82", "83"):
    source = validate(f"source.x{phase}", phase)
    for index, edit in enumerate(fixture["edits"]):
        compare(source, validate(f"edit-{index}.x{phase}", phase), [edit])
    compare(source, validate(f"combined.x{phase}", phase), fixture["edits"])

priced = validate("priced.x82", "82")
sub, price = target(priced, fixture["price"])
assert not any(sub.find("{*}" + tag) is not None for tag in ("UPComp", "UPSpec", "UPBkdn"))
compare(priced, validate("price-edited.x82", "82"), [fixture["price"]])
print("Publisher schemas and independent complete-tree comparisons passed for X80–X83 edits and the X82 existing price.")
