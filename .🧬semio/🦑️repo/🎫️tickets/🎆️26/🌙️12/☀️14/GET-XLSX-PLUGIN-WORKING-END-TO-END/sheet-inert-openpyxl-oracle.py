import io,zipfile
from xml.dom import minidom
from openpyxl import Workbook,load_workbook
from openpyxl.worksheet.table import Table
book=Workbook();empty=book.active;empty.title='Values';empty['A1']=7
formula=book.create_sheet('Formula');formula['A1']='=1+1'
table=book.create_sheet('Table');table['A1']='Label';table['A2']='item';table.add_table(Table(displayName='Items',ref='A1:A2'))
data=io.BytesIO();book.save(data);raw=data.getvalue();opened=load_workbook(io.BytesIO(raw))
expected=[not any(c.data_type=='f' for row in ws for c in row) and len(ws.tables)==0 for ws in opened.worksheets]
actual=[]
with zipfile.ZipFile(io.BytesIO(raw)) as archive:
    for i in range(1,4):
        root=minidom.parseString(archive.read(f'xl/worksheets/sheet{i}.xml')).documentElement;ns=root.namespaceURI
        direct=lambda n,name:[c for c in n.childNodes if c.nodeType==c.ELEMENT_NODE and c.namespaceURI==ns and c.localName==name]
        ok=not direct(root,'tableParts')
        for data in direct(root,'sheetData'):
            for row in direct(data,'row'):
                for cell in direct(row,'c'):
                    if direct(cell,'f'):ok=False
        actual.append(ok)
assert expected==actual==[True,False,False],(expected,actual)
print('openpyxl and XML agree on value, formula and table sheets')
