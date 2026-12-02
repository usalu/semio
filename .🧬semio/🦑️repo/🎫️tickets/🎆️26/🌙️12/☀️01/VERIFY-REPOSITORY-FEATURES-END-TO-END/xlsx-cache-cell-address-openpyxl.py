"""📍 Validate independent workbook coordinate and cached value."""
from io import BytesIO
from pathlib import Path
from zipfile import ZipFile
import json
import sys
import xml.etree.ElementTree as ET
cache=Path.home()/".cache/uv/archive-v0"
sys.path[:0]=[str(p) for p in cache.glob("*") if any((p/m/"__init__.py").is_file() for m in ("openpyxl","et_xmlfile"))]
from openpyxl import Workbook,load_workbook
case=json.loads(Path(__file__).with_name("xlsx-cache-cell-address-cases.json").read_text())
book=Workbook(); sheet=book.active; sheet["B2"]=13; sheet[case["cell"]]="=1+1"; raw=BytesIO(); book.save(raw)
patched=BytesIO()
with ZipFile(BytesIO(raw.getvalue())) as src, ZipFile(patched,"w") as dst:
    for item in src.infolist():
        data=src.read(item.filename)
        if item.filename==case["part_path"]:
            data=data.replace(b"<f>1+1</f><v />",b"<f>1+1</f><v>-999</v>")
            assert data.decode()==case["xml"]
        dst.writestr(item,data)
assert load_workbook(BytesIO(patched.getvalue()),data_only=True).active[case["cell"]].value==-999
assert load_workbook(BytesIO(patched.getvalue()),data_only=False).active[case["cell"]].value=="=1+1"
root=ET.fromstring(case["xml"]); node=root
for index in case["path"]: node=list(node)[index]
assert node.attrib["r"]==case["cell"] and node.tag=="{"+case["namespace"]+"}c"
for coordinate in case["coordinates"]:
    node=root
    for index in coordinate["path"]: node=list(node)[index]
    assert node.attrib["r"]==coordinate["cell"]
    cell=load_workbook(BytesIO(patched.getvalue())).active[coordinate["cell"]]
    assert (cell.row,cell.column-1)==(coordinate["row"],coordinate["column"])
print("OpenPyXL cell, cached value and physical XML path matched")
