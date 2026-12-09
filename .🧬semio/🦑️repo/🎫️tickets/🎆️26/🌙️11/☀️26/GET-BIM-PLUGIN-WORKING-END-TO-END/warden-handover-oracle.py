import json,sqlite3,sys
from pathlib import Path
f=json.loads(Path(__file__).with_name("warden-handover-fixture.json").read_text()); got=json.loads(Path(sys.argv[1]).read_text()); db=sqlite3.connect(":memory:")
db.execute("create table state(owner text,candidate text,valid integer)")
for case,result in zip(f["cases"],got,strict=True):
 db.execute("delete from state");db.execute("insert into state values('old','none',1)")
 for e in case["events"]:
  if e=='spawn':db.execute("update state set candidate='booting' where owner='old'")
  elif e=='drift':db.execute("update state set valid=0")
  elif e=='ready':db.execute("update state set candidate='ready' where candidate='booting' and valid=1")
  elif e=='release':db.execute("update state set owner='none' where owner='old' and candidate='ready'")
  elif e=='take':db.execute("update state set owner='new' where owner='none' and candidate='ready'")
  elif e=='tick':db.execute("update state set candidate='active' where owner='new'")
  elif e in ('fail','timeout'):db.execute("update state set candidate='none'")
  elif e=='reacquire':db.execute("update state set owner='old' where owner='none' and candidate='none'")
 owner=db.execute("select owner from state").fetchone()[0];assert owner==result['owner']==case['expect'],case['name']
print("SQLite handover model parity:",len(got),"cases")
