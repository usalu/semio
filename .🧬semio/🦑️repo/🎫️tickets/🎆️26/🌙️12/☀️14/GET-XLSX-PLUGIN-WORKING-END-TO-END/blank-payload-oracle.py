"""Check composed sheet payload against independent XML and workbook readers."""
from io import BytesIO
from json import loads
from os import environ
from pathlib import Path
from subprocess import check_output
from zipfile import ZipFile
from xml.etree import ElementTree as ET
from openpyxl import Workbook,load_workbook
here=Path(__file__).resolve().parent
fixture=here.parents[6]/'✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/📚️worksheet-name/🧪️tests/blank-payload.json'
spec=loads(fixture.read_text());lines=check_output([here/'🗑️generated/blank-document-probe'],text=True,env={**environ,'BLANK_PAYLOAD':'1'}).splitlines();assert len(lines)==3*len(spec['cases'])
for i,c in enumerate(spec['cases']):
 header,entry,document=lines[i*3:i*3+3];assert header.split('|')==[spec['sheet'],spec['part'],spec['relationshipId'],spec['target'],c['relationshipNamespace']+'/worksheet',spec['override']]
 sheet=ET.fromstring(f'<sheets xmlns="{c["sheetNamespace"]}" xmlns:r="{c["sheetNamespace"]}">{entry}</sheets>')[0]
 assert sheet.tag=='{'+c['sheetNamespace']+'}sheet';assert sheet.attrib=={'name':spec['sheet'],'sheetId':str(spec['sheetId']),'{'+c['relationshipNamespace']+'}id':spec['relationshipId']}
 root=ET.fromstring(document);assert root.tag=='{'+c['sheetNamespace']+'}worksheet' and len(root)==1 and root[0].tag=='{'+c['sheetNamespace']+'}sheetData' and not len(root[0])
w=Workbook();w.active.title=spec['sheet'];buf=BytesIO();w.save(buf);assert load_workbook(BytesIO(buf.getvalue())).sheetnames==[spec['sheet']]
with ZipFile(buf) as package:
 root=ET.fromstring(package.read('xl/worksheets/sheet1.xml'));ns=spec['cases'][0]['sheetNamespace'];assert len(root.find('{'+ns+'}sheetData'))==0
print('composed paid payload agrees with independent XML and openpyxl for both dialects')
