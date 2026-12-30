from io import BytesIO
from zipfile import ZipFile, ZIP_DEFLATED
from lxml import etree
from openpyxl import Workbook, load_workbook
from openpyxl.styles import Protection

book=Workbook(); sheet=book.active; sheet.protection.sheet=True
sheet["A1"]="locked";sheet["B1"]="unlocked";sheet["B1"].protection=Protection(locked=False)
buf=BytesIO();book.save(buf);raw=buf.getvalue()
ns={"s":"http://schemas.openxmlformats.org/spreadsheetml/2006/main"}
with ZipFile(BytesIO(raw)) as z:
 worksheet=etree.fromstring(z.read("xl/worksheets/sheet1.xml"));styles=etree.fromstring(z.read("xl/styles.xml"))
 cells={c.get("r"):c for c in worksheet.xpath("s:sheetData/s:row/s:c",namespaces=ns)}
 idx=int(cells["B1"].get("s"));xf=styles.xpath("s:cellXfs/s:xf",namespaces=ns)[idx]
 assert xf.get("applyProtection")=="1" and xf.find("s:protection",ns).get("locked")=="0"
 assert cells["A1"].get("s") is None
 print("A1 default locked; B1 style",idx,"explicit protection unlocked and applyProtection=1")
for apply in (None,"0","1"):
 source=BytesIO(raw);dest=BytesIO()
 with ZipFile(source) as zin, ZipFile(dest,"w",ZIP_DEFLATED) as zout:
  for info in zin.infolist():
   data=zin.read(info.filename)
   if info.filename=="xl/styles.xml":
    root=etree.fromstring(data);xf=root.xpath("s:cellXfs/s:xf",namespaces=ns)[idx]
    if apply is None:xf.attrib.pop("applyProtection",None)
    else:xf.set("applyProtection",apply)
    data=etree.tostring(root)
   zout.writestr(info,data)
 dest.seek(0);read=load_workbook(dest)
 print("applyProtection",apply,"openpyxl cell locked",read.active["B1"].protection.locked)
 assert read.active["B1"].protection.locked is False
