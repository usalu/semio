from decimal import Decimal
import json
from pathlib import Path
import subprocess
import sys
import xml.etree.ElementTree as ET
from zipfile import ZipFile

generated = Path(__file__).parent / "🗑️generated"
output = generated / "sub"
fixture_path = Path("✏️s/🔌️plugins/📑️tender/formats/tests/gaeb-subdescriptions.json")
fixtures = json.loads(fixture_path.read_text(encoding="utf-8"))[:2]
schema = "GAEB_DA_XML_83_3.4_2026-09.xsd"
gaeb = {"g": "http://www.gaeb.de/GAEB_DA_XML/DA83/3.4"}
onlv = {"o": "http://www.oenorm.at/schema/A2063/2021-03-01"}
detail = "g:Description/g:CompleteText/g:DetailTxt/g:Text/g:p/g:span"


def canonical(element):
    return ET.canonicalize(ET.tostring(element))


def validated_x83(name):
    subprocess.run(["xmllint", "--nonet", "--noout", "--schema", schema, name], cwd=output, check=True)
    root = ET.parse(output / name).getroot()
    assert root.findtext(".//g:DP", namespaces=gaeb) == "83", name
    for field in ("UP", "IT", "VAT", "Totals"):
        assert not root.findall(f".//g:{field}", gaeb), (name, field)
    parent = root.find(".//g:BoQCtgy[@RNoPart='01']/g:BoQBody/g:Itemlist/g:Item[@RNoPart='01']", gaeb)
    assert parent is not None, name
    return root, parent


with ZipFile(generated / "lv.zip") as archive:
    for member in (schema, "GAEB_DA_XML_Lib_3.4_2026-09.xsd"):
        (output / member).write_bytes(archive.read(member))

for index, case in enumerate(fixtures, 1):
    name = case["name"]
    root, source = validated_x83(f"{index}.x83")
    expected = ET.fromstring(f'<Item xmlns="{gaeb["g"]}">{case["parts"]}</Item>')
    parts = source.findall("g:SubDescr", gaeb)
    assert [canonical(part) for part in parts] == [canonical(part) for part in expected], name
    assert source.findtext("g:SumDescr", namespaces=gaeb) == "Yes", name
    assert Decimal(source.findtext("g:Qty", namespaces=gaeb)) == Decimal("1.5"), name
    assert source.findtext(detail, namespaces=gaeb) == "Parent work", name

    if "published" in sys.argv[1:]:
        for suffix, path, edited_text in (
            ("quantity", "g:Qty", Decimal("2.75")),
            ("text", detail, "Updated & inspected"),
        ):
            edited_root, edited_parent = validated_x83(f"{index}-{suffix}.x83")
            original_node = source.find(path, gaeb)
            edited_node = edited_parent.find(path, gaeb)
            assert original_node is not None and edited_node is not None, (name, suffix)
            actual = Decimal(edited_node.text) if suffix == "quantity" else edited_node.text
            assert actual == edited_text, (name, suffix, actual)
            edited_node.text = original_node.text
            assert canonical(root) == canonical(edited_root), (name, suffix)

        request = ET.parse(output / f"{index}.onlv").find("o:ausschreibungs-lv", onlv)
        assert request is not None, name
        assert not request.findall(".//o:preis", onlv), name
        assert not request.findall(".//o:pospreis", onlv), name
        position = request.find(".//o:position[@nr='01.01']/o:pos-eigenschaften", onlv)
        assert position is not None, name
        lines = ["".join(paragraph.itertext()) for paragraph in position.findall("o:langtext//o:p", onlv)]
        assert "\n".join(lines) == case["expected"], (name, lines)

print("Verified publisher X83 schema and native XML fields for two subdescription fixtures.")

if "published" in sys.argv[1:]:
    estimate_schema = schema.replace("_83_", "_82_")
    with ZipFile(generated / "lv.zip") as archive:
        (output / estimate_schema).write_bytes(archive.read(estimate_schema))
    parts = []
    for name in ("estimate.x82", "revised.x82"):
        subprocess.run(["xmllint", "--nonet", "--noout", "--schema", estimate_schema, name], cwd=output, check=True)
        doc = ET.parse(output / name)
        row = doc.find(".//{*}Item[@ID='b']")
        parts.append([ET.canonicalize(ET.tostring(child)) for child in row.findall("{*}SubDescr")])
        if name == "revised.x82":
            assert Decimal(row.findtext("{*}UP")) == Decimal("8.52")
            assert Decimal(row.findtext("{*}IT")) == Decimal("12.78")
            assert Decimal(doc.findtext(".//{*}BoQInfo/{*}Totals/{*}Total")) == Decimal("32.78")
    assert len(parts[0]) == 2 and parts[0] == parts[1]
