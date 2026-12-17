"""🧮 Cross-checks numeric cached formula projection and the native tolerance law."""
import io
import json
import math
import zipfile
from pathlib import Path
from openpyxl import Workbook, load_workbook
fixture=Path(__file__).parent / "🗑️generated" / "range-hit-candidate" / "cache-existing-law.json"
for case in json.loads(fixture.read_text())["cases"]:
    if case["cancelled"]:
        assert case["result"]=="pending";continue
    if case["kind"]!="numeric":
        assert case["result"]=="general";continue
    old=case["old"];new=float(case["computed"])
    if old is None:
        assert case["result"]=="set-cell";continue
    left=float(old);same=abs(left-new)<=1e-12*max(abs(left),abs(new),1.0)
    assert ("unchanged" if same else "set-cell")==case["result"],case["id"]
    book=Workbook();book.active["B1"]="=A1";source=io.BytesIO();book.save(source);source.seek(0);out=io.BytesIO()
    with zipfile.ZipFile(source) as zin, zipfile.ZipFile(out,"w") as zout:
        for item in zin.infolist():
            data=zin.read(item.filename)
            if item.filename=="xl/worksheets/sheet1.xml":
                data=data.replace(b"<v></v>",b"<v>"+old.encode("ascii")+b"</v>",1)
            zout.writestr(item,data)
    out.seek(0);numeric=load_workbook(out,data_only=True).active["B1"].value
    assert float(numeric)==left
    out.seek(0);assert load_workbook(out,data_only=False).active["B1"].value=="=A1"
print("cached numeric oracle cases: 9")
