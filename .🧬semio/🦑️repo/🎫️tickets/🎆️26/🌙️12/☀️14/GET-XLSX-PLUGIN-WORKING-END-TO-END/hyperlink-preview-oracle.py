from io import BytesIO
from zipfile import ZipFile
from lxml import etree
from openpyxl import Workbook,load_workbook
from openpyxl.comments import Comment
from openpyxl.worksheet.hyperlink import Hyperlink
b=Workbook();s=b.active;s['A1']='website';s['A1'].hyperlink='https://example.com/a?x=1';s['B1']='inside';s['B1'].hyperlink=Hyperlink(ref='B1',location="'Sheet1'!A1",tooltip='Go');s['C1']='noted';s['C1'].comment=Comment('remember','Author')
out=BytesIO();b.save(out);out.seek(0)
with ZipFile(out) as z:
 ns={'s':'http://schemas.openxmlformats.org/spreadsheetml/2006/main','r':'http://schemas.openxmlformats.org/officeDocument/2006/relationships','p':'http://schemas.openxmlformats.org/package/2006/relationships'}
 root=etree.fromstring(z.read('xl/worksheets/sheet1.xml'));links=root.xpath('s:hyperlinks/s:hyperlink',namespaces=ns)
 assert [(x.get('ref'),x.get('location')) for x in links]==[('A1',None),('B1',"'Sheet1'!A1")]
 rid=links[0].get('{'+ns['r']+'}id');rels=etree.fromstring(z.read('xl/worksheets/_rels/sheet1.xml.rels'))
 rel=rels.xpath('p:Relationship[@Id=$id]',namespaces=ns,id=rid)[0];assert rel.get('TargetMode')=='External' and rel.get('Target')=='https://example.com/a?x=1'
 assert any('comments/comment' in name and name.endswith('.xml') for name in z.namelist())
out.seek(0);read=load_workbook(out).active
assert read['A1'].hyperlink.target=='https://example.com/a?x=1' and read['B1'].hyperlink.location=="'Sheet1'!A1" and read['C1'].comment.text=='remember'
print('external and internal hyperlink metadata plus legacy comment survive independent workbook round-trip')
