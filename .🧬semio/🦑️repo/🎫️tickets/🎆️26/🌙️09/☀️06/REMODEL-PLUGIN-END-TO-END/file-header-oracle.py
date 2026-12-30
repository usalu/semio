import json,sqlite3
from pathlib import Path
p=Path("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🧪️tests/file-header-cases.json")
x=json.loads(p.read_text());db=sqlite3.connect(":memory:")
def canonical(v):
 return db.execute("select length(?)>0 and ? not glob '*[^0-9]*' and (?='0' or substr(?,1,1)<>'0') and length(?)<=16 and (length(?)<16 or ?<='9007199254740991')",(v,v,v,v,v,v,v)).fetchone()[0]==1
for v in x['decimal']:assert not canonical(v),v
for v in ['0','1','23','9007199254740991']:assert canonical(v),v
try:bytes(x['badUtf8']).decode('utf-8','strict');raise AssertionError('invalid utf8 accepted')
except UnicodeDecodeError:pass
header={'format':1,'schema':'s.draw','name':'Plan','archive':3,'blobs':[]}
b=json.dumps(header,separators=(',',':'),ensure_ascii=False).encode('utf-8');frame=b'semio-document\n'+str(len(b)).encode()+b'\n'+b+b'abc';prefix=b'semio-document\n';line,tail=frame[len(prefix):].split(b'\n',1);assert canonical(line.decode()) and json.loads(tail[:int(line)])==header and len(tail[int(line):])==header['archive']
print('SQLite decimal grammar and Python UTF-8/JSON confirm malformed and canonical header cases')
