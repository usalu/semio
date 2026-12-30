import os
from pathlib import Path
from decimal import Decimal as D, ROUND_HALF_UP
import openpyxl
for lang in ["en","de"]:
    book=openpyxl.load_workbook(Path(os.environ["T"])/"🗑️generated"/(lang+".xlsx"))
    summary,positions,vat=book.worksheets
    assert ("Earlier revision #12" if lang=="en" else "Früherer Stand #12") in summary["A1"].value
    assert "Wallis" in summary["B2"].value
    net=tax=D(0)
    for row,name,price,rate in [(6,"vat-8.10.crbx",10,"0.081"),(7,"vat-2.60.crbx",20,"0.026")]:
        assert name in positions[f"A{row}"].value
        assert positions[f"H{row}"].value==price
        assert D(str(positions[f"J{row}"].value))==D(rate)
        line=price*D(str(positions[f"C{row}"].value))
        assert D(str(positions[f"I{row}"].value))==line
        net+=line
        tax+=(line*D(rate)).quantize(D("0.01"),rounding=ROUND_HALF_UP)
    assert [D(str(summary[cell].value)) for cell in ["E7","G7","H7"]]==[net,tax,net+tax]
    print(lang,book.sheetnames,net,tax,net+tax)
