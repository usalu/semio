"""Check localized glue output against independent workbook naming and package data."""
from io import BytesIO
from json import loads
from os import environ
from pathlib import Path
from subprocess import check_output
from zipfile import ZipFile
from xml.etree import ElementTree as ET
from openpyxl import Workbook,load_workbook
here=Path(__file__).resolve().parent
fixture=here.parents[6]/'✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/📚️worksheet-name/🧪️tests/blank-original.json'
spec=loads(fixture.read_text());lines=check_output([here/'🗑️generated/blank-document-probe'],text=True,env={**environ,'GLUE':'1'}).splitlines();assert len(lines)==len(spec['cases'])
for case,line in zip(spec['cases'],lines):
 assert line.split('|')==[case['name'],spec['part'],spec['relationshipId'],spec['override']]
 w=Workbook();w.active.title=spec['existing'][0];w.create_sheet(case['name']);buffer=BytesIO();w.save(buffer);loaded=load_workbook(BytesIO(buffer.getvalue()));assert loaded.sheetnames==spec['existing']+[case['name']]
 with ZipFile(buffer) as package:
  root=ET.fromstring(package.read('xl/workbook.xml'));ns='{http://schemas.openxmlformats.org/spreadsheetml/2006/main}';names=[e.attrib['name'] for e in root.find(ns+'sheets')];assert names[-1]==case['name']
print('modeled original-source glue emits independently verified EN/DE workbook names and paths')
