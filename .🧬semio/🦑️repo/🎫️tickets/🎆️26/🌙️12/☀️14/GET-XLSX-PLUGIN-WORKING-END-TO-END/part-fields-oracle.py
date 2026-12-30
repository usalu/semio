"""Check paid worksheet relationships and paths against independent package readers."""
from io import BytesIO
from json import loads
from os import environ
from pathlib import Path,PurePosixPath
from subprocess import check_output
from zipfile import ZipFile
from xml.etree import ElementTree as ET
from openpyxl import Workbook
here=Path(__file__).resolve().parent
fixture=here.parents[6]/'✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/📚️worksheet-name/🧪️tests/part-fields.json'
spec=loads(fixture.read_text());lines=check_output([here/'🗑️generated/blank-document-probe'],text=True,env={**environ,'PART_FIELDS':'1'}).splitlines();assert len(lines)==len(spec['cases'])
for case,line in zip(spec['cases'],lines):
 actual=line.split('|');assert actual==[spec['relationshipId'],case['relationshipType'],case['target'],case['part'],case['override']]
 assert str(PurePosixPath(case['parent'])/case['target'])==case['part'];assert case['override']=='/'+case['part']
w=Workbook();buff=BytesIO();w.save(buff)
with ZipFile(buff) as package:
 root=ET.fromstring(package.read('xl/_rels/workbook.xml.rels'));worksheet=next(x for x in root if x.attrib['Type'].endswith('/worksheet'))
 assert worksheet.attrib['Type']==spec['cases'][0]['relationshipType'];assert worksheet.attrib['Target'].lstrip('/')=='xl/worksheets/sheet1.xml'
print('paid relationship and paths agree with independent path joins and openpyxl relationship metadata')
