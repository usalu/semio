"""🧪 Independently read a singleton array formula and its numeric cached result."""
from pathlib import Path
import sys,tempfile,zipfile,xml.etree.ElementTree as ET
cache=Path.home()/".cache/uv/archive-v0"
sys.path[:0]=[str(p) for p in cache.glob("*") if any((p/n/"__init__.py").is_file() for n in ("openpyxl","et_xmlfile"))]
from openpyxl import Workbook,load_workbook
from openpyxl.worksheet.formula import ArrayFormula
from openpyxl.worksheet.cell_range import CellRange
ns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"
book=Workbook();sheet=book.active;sheet["A1"]=7;sheet["B2"]=ArrayFormula(ref="B2:B2",text="=A1")
with tempfile.TemporaryDirectory(prefix="reference-cache-oracle-",dir=Path(__file__).parent/"🗑️generated") as d:
 d=Path(d);original=d/"original.xlsx";updated=d/"updated.xlsx";book.save(original)
 with zipfile.ZipFile(original) as src,zipfile.ZipFile(updated,"w") as dst:
  for item in src.infolist():
   data=src.read(item.filename)
   if item.filename=="xl/worksheets/sheet1.xml":
    root=ET.fromstring(data);cell=root.find(f".//{{{ns}}}c[@r='B2']");value=cell.find(f"{{{ns}}}v")
    assert value is not None;value.text="7";data=ET.tostring(root,encoding="utf-8",xml_declaration=True)
   dst.writestr(item,data)
 assert load_workbook(updated,data_only=True).active["B2"].value==7
 authored=load_workbook(updated,data_only=False).active
 assert authored.array_formulae["B2"]=="B2:B2"
 assert CellRange(authored.array_formulae["B2"]).size=={"rows":1,"columns":1}
print("OpenPyXL independently read singleton array formula and numeric cache 7")
