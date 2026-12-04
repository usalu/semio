"""🧪 Independent persisted workbook membership cases."""
from pathlib import Path
import sys,tempfile
cache=Path.home()/".cache/uv/archive-v0"
sys.path[:0]=[str(p) for p in cache.glob("*") if any((p/n/"__init__.py").is_file() for n in ("openpyxl","et_xmlfile"))]
from openpyxl import Workbook,load_workbook
from openpyxl.worksheet.formula import ArrayFormula
from openpyxl.worksheet.cell_range import CellRange
book=Workbook();sheet=book.active
sheet["A1"]=ArrayFormula(ref="A1:B2",text="=1+2")
sheet["D4"]=9
with tempfile.TemporaryDirectory(prefix="membership-oracle-",dir=Path(__file__).parent/"🗑️generated") as d:
 path=Path(d)/"oracle.xlsx";book.save(path);sheet=load_workbook(path,data_only=False).active
 arrays=[CellRange(ref) for ref in sheet.array_formulae.values()]
 assert CellRange("A1").size == {"columns":1,"rows":1}
 assert CellRange("A1:B2").size == {"columns":2,"rows":2}
 cases={"A1":True,"B2":True,"B3":False,"D4":False}
 for cell,expected in cases.items():assert any(cell in area for area in arrays)==expected
print("OpenPyXL persisted A1:B2 array membership: anchor, member, absent and occupied cases passed")
