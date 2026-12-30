import json
from pathlib import Path
import subprocess
import sys
import xml.etree.ElementTree as ET
from zipfile import ZipFile

generated = Path(__file__).parent / "🗑️generated"
output = generated / "structured-text"
fixture_path = Path("✏️s/🔌️plugins/📑️tender/formats/tests/structured-text.json")
fixtures = json.loads(fixture_path.read_text(encoding="utf-8"))
schema = "GAEB_DA_XML_83_3.4_2026-09.xsd"
gaeb = {"g": "http://www.gaeb.de/GAEB_DA_XML/DA83/3.4"}
onlv = {"o": "http://www.oenorm.at/schema/A2063/2021-03-01"}

with ZipFile(generated / "lv.zip") as archive:
    for member in (schema, "GAEB_DA_XML_Lib_3.4_2026-09.xsd"):
        (output / member).write_bytes(archive.read(member))

for index, case in enumerate(fixtures, 1):
    source = output / f"{index}.x83"
    subprocess.run(["xmllint", "--nonet", "--noout", "--schema", schema, source.name], cwd=output, check=True)
    document = ET.parse(source)
    item = document.find(".//g:Item[@ID='b']", gaeb)
    wire = item.find("g:Description/g:CompleteText/g:DetailTxt/g:Text", gaeb)
    for element in wire.iter():
        element.tag = element.tag.rsplit("}", 1)[-1]
    assert ET.canonicalize(ET.tostring(wire)) == ET.canonicalize(case["xml"]), source
    assert document.findtext(".//g:DP", namespaces=gaeb) == "83", source
    assert not document.findall(".//g:UP", gaeb), source

    if "published" in sys.argv[1:]:
        with ZipFile(output / f"{index}.crbx") as package:
            member, = [name for name in package.namelist() if name.lower().endswith(".e1s")]
            streams = [(output / f"{index}.e1s").read_bytes(), package.read(member)]
        for stream in streams:
            records = stream.decode("utf-8-sig").splitlines()
            descriptions = [record[92:].rstrip() for record in records if record.startswith("G") and record[41:42] == "3"]
            assert descriptions == case["text"].split("\n"), (source, descriptions)
            assert int(records[-1][45:58]) == len(records)
        export = output / f"{index}.onlv"
        request = ET.parse(export).find("o:ausschreibungs-lv", onlv)
        details = request.find(".//o:pos-eigenschaften/o:langtext", onlv)
        assert details is not None, export
        lines = ["".join(paragraph.itertext()) for paragraph in details.iterfind(".//o:p", onlv)]
        assert lines == case["text"].split("\n"), (export, lines)
        assert not request.findall(".//o:preis", onlv), export

print(f"Verified the GAEB DA XML 3.4 X83 schema and native XML fields for {len(fixtures)} documents.")
