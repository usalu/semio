import json,re,sqlite3
from pathlib import Path
rows=[('AppDocumentIdentity',{'rename_all':'camelCase','deny_unknown_fields':True},'descriptor-parity-staged.patch'),('Paint2dSelectionCancellation',{'rename_all':'camelCase','deny_unknown_fields':True},'descriptor-parity-staged.patch'),('StagedFormCensus',{'rename_all':'camelCase'},'descriptor-parity-staged.patch'),('ToolRunPayloadUpdate',{'tag':'kind','rename_all':'camelCase','rename_all_fields':'camelCase','deny_unknown_fields':True},'tool-run-parity-staged.patch')]
db=sqlite3.connect(':memory:')
for name,expected,path in rows:
 text=Path(__file__).with_name(path).read_text()
 match=re.search(r'^\+#\[value\((.*?)\)\]\n\s*pub (?:struct|enum) '+name,text,re.M)
 assert match,name
 attrs=match.group(1)
 actual={key:(value or True) for key,value in re.findall(r'(\w+)(?:\s*=\s*"([^"]*)")?',attrs) if key in expected}
 assert db.execute('select json(?)=json(?)',(json.dumps(actual,sort_keys=True),json.dumps(expected,sort_keys=True))).fetchone()[0],name
print('4 staged policy vectors match SQLite JSON oracle')
