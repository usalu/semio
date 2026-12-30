import json
from pathlib import Path
from lxml import etree
p=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/📘️workbook-selection/🧪️tests/sheet-inert-gate.json')
for case in json.loads(p.read_text())['cases']:
 root=etree.fromstring(case['xml'].encode()); ns=etree.QName(root).namespace
 tables=root.xpath('./s:tableParts',namespaces={'s':ns})
 formulas=root.xpath('./s:sheetData/s:row/s:c/s:f',namespaces={'s':ns})
 assert (not tables and not formulas)==case['eligible'],case['name']
print('lxml XPath matched 16 worksheet formula/table eligibility cases')
