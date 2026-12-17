"""🧪 Independently encode a non-authoritative Land digest with SQLite and Python."""
from pathlib import Path
from hashlib import sha256
import json, os, sqlite3, sys

ticket=Path(__file__).parent
if sys.argv[1:]==['--scene-pan-admission']:
    label='ldp6'; count=205; changed=190
elif sys.argv[1:]==['--read-only-router-dock']:
    label='ldp5'; count=197; changed=182
elif sys.argv[1:]==['--effective-frame']:
    label='ldp4'; count=187; changed=172
elif sys.argv[1:]==['--native-dock']:
    label='ldp3'; count=186; changed=171
elif sys.argv[1:]==['--projection']:
    label='ldp2'; count=184; changed=169
elif not sys.argv[1:]:
    label='ldp'; count=183; changed=168
else:raise SystemExit('usage: check-land-packed-encoding-dec13.py [--projection]')
folder=ticket/'🗑️generated'/label
stage=json.loads((folder/'stage.json').read_text())
mapping=json.loads((folder/'mapping.json').read_text())
root=os.path.realpath(os.getcwd());info=os.stat(root)
encode=lambda value:json.dumps(value,ensure_ascii=False,separators=(',',':')).encode()
workspace=sha256(encode([root,str(info.st_dev),str(info.st_ino)])).hexdigest()
rows=sorted(mapping['rows'],key=lambda row:row['path'].encode('utf-16-be'))
with sqlite3.connect(':memory:') as db:
    db.execute('create table entries (ordinal integer, path text, base text, after text, executable integer, bytes integer, changed integer)')
    db.executemany('insert into entries values(?,?,?,?,?,?,?)',((i,row['path'],row['base'],row['after'],int(row['executable']),row['bytes'],int(row['changed'])) for i,row in enumerate(rows)))
    paths=[[path,base] for path,base in db.execute('select path,base from entries order by ordinal')]
    payload=[[path,base,after,bool(executable),size] for path,base,after,executable,size in db.execute('select path,base,after,executable,bytes from entries where changed order by ordinal')]
    assert len(paths)==count and len(payload)==changed
    result=sha256(encode([1,workspace,stage['id'],stage['lane'],stage['title'],paths,payload])).hexdigest()
    output={'fixture_only':True,'workspace':workspace,'digest':result,'sqlite':sqlite3.sqlite_version}
    (ticket/'🗑️generated'/('land-packed-encoding-oracle-'+label+'-dec13.json')).write_text(json.dumps(output,indent=2)+'\n')
    print('SQLite',sqlite3.sqlite_version,'encoded',len(paths),'paths and',len(payload),'payloads; fixture-only digest',result)
