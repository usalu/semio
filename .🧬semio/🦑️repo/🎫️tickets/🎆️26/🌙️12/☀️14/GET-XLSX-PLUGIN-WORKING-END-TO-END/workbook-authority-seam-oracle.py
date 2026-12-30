import json,sqlite3
from pathlib import Path
from xml.dom import minidom
p=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🧮️workbook-formulas/🧪️tests/workbook-authority-seam.json')
doc=minidom.parseString('<workbook xmlns:r="urn:r"><sheets><sheet name="Sheet" r:id="rId1"/></sheets></workbook>')
entry=doc.getElementsByTagName('sheet')[0];assert (entry.getAttribute('name'),entry.getAttribute('r:id'))==('Sheet','rId1')
db=sqlite3.connect(':memory:');db.execute('create table authority(proof, owner, revision, sheet, name_identity, relationship_identity, path_identity)');db.execute('insert into authority values(1,1,\'r1\',0,1,1,1)')
for case in json.loads(p.read_text())['cases']:
    matched=case['live'] and bool(db.execute('select 1 from authority where proof=? and owner=? and revision=? and sheet=? and name_identity=? and relationship_identity=? and path_identity=?',tuple(case[k] for k in ('proof','owner','revision','sheet','nameIdentity','relationshipIdentity','pathIdentity'))).fetchone())
    assert matched==case['expected'],case['name']
print('minidom and SQLite validate six detached entry identity cases')
