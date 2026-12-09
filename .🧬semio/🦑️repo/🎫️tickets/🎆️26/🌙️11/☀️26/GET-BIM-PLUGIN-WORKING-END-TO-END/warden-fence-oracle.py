import json,sqlite3
from pathlib import Path
f=json.loads(Path(__file__).with_name("warden-fence-fixture.json").read_text()); db=sqlite3.connect(":memory:")
for row in f["cases"]:
 r=row["record"];e=f["expected"];payload=json.dumps(r);expected=json.dumps(e)
 got=db.execute("select json_type(?1)='object' and (select count(*) from json_each(?1))=8 and json_extract(?1,'$.version')=1 and json_extract(?1,'$.parentPid')=json_extract(?2,'$.parentPid') and json_extract(?1,'$.parentStart')=json_extract(?2,'$.parentStart') and json_extract(?1,'$.childPid')=json_extract(?2,'$.childPid') and json_extract(?1,'$.childStart')=json_extract(?2,'$.childStart') and json_extract(?1,'$.nonce')=json_extract(?2,'$.nonce') and json_extract(?1,'$.digest')=json_extract(?2,'$.digest') and json_extract(?1,'$.expiresMs')=json_extract(?2,'$.expiresMs') and json_extract(?1,'$.expiresMs')>=?3",(payload,expected,f["now"])).fetchone()[0]
 assert bool(got)==row["accepted"],row['name']
print("SQLite handover fence:",len(f["cases"]),"cases passed")
