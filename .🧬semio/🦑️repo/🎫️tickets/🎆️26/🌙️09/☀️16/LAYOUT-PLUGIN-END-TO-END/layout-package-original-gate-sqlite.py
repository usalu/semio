import json,sqlite3,struct
from pathlib import Path
rows=json.loads(Path(__file__).with_name('layout-package-original-gate-cases.json').read_text(encoding='utf-8'));db=sqlite3.connect(':memory:')
for row in rows:
 b=bytes.fromhex(row['wire']);tag=b[0];owner=struct.unpack_from('<Q',b,1)[0] if tag in (1,2,4) and len(b)>=9 else None;offset=struct.unpack_from('<Q',b,9)[0] if tag==2 and len(b)>=17 else None;length=struct.unpack_from('<H',b,17)[0] if tag==2 and len(b)>=19 else None;hash_ok=tag==1 and len(b)==49 and b[17:]==bytes([3])*32
 query="""SELECT CASE WHEN :tag=2 AND (:length IS NULL OR :length=0 OR :length>16384 OR :size!=19+:length) THEN 'malformed-page' WHEN :tag=2 AND (:step!='pull' OR :owner IS NOT :expectedOwner OR :offset!=:expectedOffset OR :length!=:expectedLength) THEN 'extent' WHEN :tag=2 THEN 'page' WHEN :tag=3 AND :step='open' THEN 'missing' WHEN :tag=5 THEN 'refused' WHEN :tag=1 AND :step='open' AND :owner!=0 AND (:expectedOwner IS NULL OR :owner=:expectedOwner) AND :hash_ok THEN 'opened' WHEN :tag=4 AND :step='close' AND :owner=:expectedOwner THEN 'closed' ELSE 'changed' END"""
 result=db.execute(query,{'tag':tag,'length':length,'size':len(b),'step':row['step'],'owner':owner,'expectedOwner':row['owner'],'offset':offset,'expectedOffset':row.get('offset'),'expectedLength':row.get('length'),'hash_ok':hash_ok}).fetchone()[0]
 assert result==row['expect'],(row['name'],result)
print('Python struct/SQLite original gate oracle:',len(rows),'cases passed')
