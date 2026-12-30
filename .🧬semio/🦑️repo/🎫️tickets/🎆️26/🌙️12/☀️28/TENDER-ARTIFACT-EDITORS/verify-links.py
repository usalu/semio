from decimal import Decimal
import json
from pathlib import Path
import subprocess
import sys
import xml.etree.ElementTree as ET
from zipfile import ZipFile

generated = Path(__file__).parent / "🗑️generated"
output = generated / "links"
fixture_path = Path("✏️s/🔌️plugins/📑️tender/formats/tests/gaeb-description-links.json")
fixtures = json.loads(fixture_path.read_text(encoding="utf-8"))
repeat, performance = fixtures[:2]
schema = "GAEB_DA_XML_83_3.4_2026-09.xsd"
gaeb = {"g": "http://www.gaeb.de/GAEB_DA_XML/DA83/3.4"}
onlv = {"o": "http://www.oenorm.at/schema/A2063/2021-03-01"}


def validated_x83(name):
    subprocess.run(["xmllint", "--nonet", "--noout", "--schema", schema, name], cwd=output, check=True)
    root = ET.parse(output / name)
    assert root.findtext(".//g:DP", namespaces=gaeb) == "83", name
    for field in ("UP", "IT", "VAT", "Totals"):
        assert not root.findall(f".//g:{field}", gaeb), (name, field)
    itemlist = root.find(".//g:BoQCtgy[@RNoPart='01']/g:BoQBody/g:Itemlist", gaeb)
    assert itemlist is not None, name
    return root, itemlist


with ZipFile(generated / "lv.zip") as archive:
    for member in (schema, "GAEB_DA_XML_Lib_3.4_2026-09.xsd"):
        (output / member).write_bytes(archive.read(member))

for index, case in enumerate((repeat, performance), 1):
    name = case["name"]
    root, source = validated_x83(f"{index}.x83")
    expected_source = ET.fromstring(f'<Itemlist xmlns="{gaeb["g"]}">{case["body"]}</Itemlist>')
    assert ET.canonicalize(ET.tostring(source)) == ET.canonicalize(ET.tostring(expected_source)), name
    assert case["expected"], name
    ids = {node.attrib["ID"]: node for node in source if "ID" in node.attrib}
    reference, = [node for item in source.findall("g:Item", gaeb) for node in item
                  if node.tag in {f'{{{gaeb["g"]}}}RefRNo', f'{{{gaeb["g"]}}}RefPerfNo'}]
    target_name = "Item" if index == 1 else "PerfDescr"
    reference_name = "RefRNo" if index == 1 else "RefPerfNo"
    assert reference.tag == f'{{{gaeb["g"]}}}{reference_name}', name
    assert ids[reference.attrib["IDRef"]].tag == f'{{{gaeb["g"]}}}{target_name}', name

    if "published" in sys.argv[1:]:
        edited_root, preserved = validated_x83(f"{index}-preserved.x83")
        before, after = [itemlist.find("g:Item[@RNoPart='02']/g:Qty", gaeb) for itemlist in (source, preserved)]
        assert before is not None and after is not None, name
        assert Decimal(after.text) == Decimal(before.text) + 1, name
        after.text = before.text
        assert ET.canonicalize(ET.tostring(root.getroot())) == ET.canonicalize(ET.tostring(edited_root.getroot())), name

        edited_root, preserved = validated_x83(f"{index}-text.x83")
        detail = "g:Item[@RNoPart='02']/g:Description/g:CompleteText/g:DetailTxt/g:Text/g:p/g:span"
        before, after = [itemlist.find(detail, gaeb) for itemlist in (source, preserved)]
        assert before is not None and after is not None, name
        assert before.text == "Use brass" and after.text == "Use bronze & brass", name
        after.text = before.text
        assert ET.canonicalize(ET.tostring(root.getroot())) == ET.canonicalize(ET.tostring(edited_root.getroot())), name

        request = ET.parse(output / f"{index}.onlv").find("o:ausschreibungs-lv", onlv)
        assert request is not None, name
        assert not request.findall(".//o:preis", onlv), name
        assert not request.findall(".//o:pospreis", onlv), name
        descriptions = {}
        for position in request.findall(".//o:position", onlv):
            properties = position.find("o:pos-eigenschaften", onlv)
            if properties.find("o:einheit", onlv) is not None:
                lines = ["".join(paragraph.itertext()) for paragraph in properties.findall("o:langtext//o:p", onlv)]
                descriptions[position.attrib["nr"]] = "\n".join(lines)
        assert descriptions == case["expected"], (name, descriptions)

print("Verified publisher X83 schema, IDREF targets and native XML fields for two reference fixtures.")
