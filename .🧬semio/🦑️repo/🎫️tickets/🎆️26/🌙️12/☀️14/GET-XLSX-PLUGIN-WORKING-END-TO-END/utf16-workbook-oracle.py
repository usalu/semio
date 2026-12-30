import io, zipfile
from openpyxl import Workbook, load_workbook

book=Workbook(); sheet=book.active; sheet.title='Résumé'; sheet['A1']='雪'; raw=io.BytesIO(); book.save(raw)
out=io.BytesIO()
with zipfile.ZipFile(raw) as before, zipfile.ZipFile(out,'w') as after:
    for item in before.infolist():
        data=before.read(item.filename)
        if item.filename=='xl/workbook.xml' or item.filename=='[Content_Types].xml' or item.filename.endswith('.rels'):
            text=data.decode('utf-8'); text=text.split('?>', 1)[1] if text.startswith('<?xml') else text; text='<?xml version="1.0" encoding="UTF-16"?>'+text
            data=text.encode('utf-16')
        after.writestr(item,data)
out.seek(0); reopened=load_workbook(out)
assert reopened.sheetnames==['Résumé'] and reopened.active['A1'].value=='雪'
with zipfile.ZipFile(io.BytesIO(out.getvalue())) as archive:
    assert archive.read('xl/workbook.xml').startswith(b'\xff\xfe')
print('openpyxl reads BOM-marked UTF-16 workbook and OPC metadata: pass')
