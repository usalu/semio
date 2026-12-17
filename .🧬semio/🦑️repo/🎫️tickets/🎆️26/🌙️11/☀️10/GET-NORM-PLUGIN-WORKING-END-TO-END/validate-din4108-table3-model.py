from pathlib import Path
import sqlite3
root=Path("✏️s/🔌️plugins/📕️norm")
fixture=next(root.rglob("model-two-wet-reports.tsv")).parents[1]/"🏠table3-roof/🔣️.tsv"
rows=[
("boundary-one","roof","roof","lining","air","ins","ins","board",0.10,10.0,0.10,0.20,"Pass"),
("boundary-two","roof","roof","lining","air","ins","ins","board",0.30,20.0,0.10,0.20,"Pass"),
("boundary-two-binary-roundoff","roof","roof","lining","air","ins","ins","board",0.30000000000000004,19.0,0.10,0.20,"Fail"),
("after-boundary-two","roof","roof","lining","air","ins","ins","board",0.301,18.0,0.10,0.20,"Fail"),
("boundary-three","roof","roof","lining","air","ins","ins","board",2.0,120.0,0.10,0.20,"Pass"),
("outside-table","roof","roof","lining","air","ins","ins","board",2.01,130.0,0.10,0.20,"Fail"),
("resistance-exceeds","roof","roof","lining","air","ins","ins","board",0.10,10.0,3.8,0.20,"Fail"),
("cap-sheet-included-in-sd","roof","roof","lining","air","ins","board","board",0.10,10.0,0.10,0.20,"Pass"),
("split-segment","segments","roof","lining","air","ins","ins","board",0.10,10.0,0.10,0.20,"UnverifiedBasis"),
("bad-order","roof","roof","lining","ins","air","air","board",0.10,10.0,0.10,0.20,"UnverifiedBasis"),
("wrong-element","roof","wall","lining","air","ins","ins","board",0.10,10.0,0.10,0.20,"UnverifiedBasis"),
("duplicate-id","duplicate","roof","lining","air","ins","ins","board",0.10,10.0,0.10,0.20,"UnverifiedBasis"),
("unknown-boundary","roof","roof","lining","air","ins","ins","unknown",0.10,10.0,0.10,0.20,"UnverifiedBasis"),
]
db=sqlite3.connect(":memory:")
db.executescript("create table layers(id text,t real,mu real,lambda real);")
out="case\tstack\tlink\tlining\tcontrol\tinsulation-first\tinsulation-last\tlast-before-vent\tboard-sd\tcontrol-mu\tlining-r\tcontrol-r\tstatus\texterior-sd\tinterior-sd\troom-share\n"
for name,kind,link,lining,control,first,last,outer,sd,mu,room,air,status in rows:
 db.execute("delete from layers")
 values=[(lining,.1,0.,.1/room),("air",.1,mu,.1/air),("ins",.1,1.,.04),("board",.1,sd/.1,.5),("cover",.1,500.,.5)]
 if kind=="duplicate": values.append(("ins",.1,1.,.04))
 db.executemany("insert into layers values(?,?,?,?)",values)
 indexes={k:[i for (i,) in db.execute("select rowid from layers where id=?",(k,))] for k in (control,first,last,outer)}
 if kind!="roof" or link!="roof" or any(len(indices)!=1 for indices in indexes.values()):
  computed=None
 else:
  room_id,start,stop,end=(indexes[k][0] for k in (control,first,last,outer))
  computed=db.execute("""select coalesce(sum(case when rowid>? then t*mu end),0.0),sum(case when rowid<? then t*mu end),sum(case when rowid<? then t/lambda end)/sum(t/lambda) from layers where rowid<=?""",(stop,start,room_id,end)).fetchone() if 1<=room_id<start<=stop<=end else None
 if computed is None:
  assert status=="UnverifiedBasis"
 else:
  e,i,r=computed
  classified = db.execute("select round(?, 14)",(e,)).fetchone()[0]
  requirement=db.execute("select case when ?<=.1 then 1.0 when ?<=.3 then 2.0 when ?<=2.0 then 6.0*? end",(classified,classified,classified,classified)).fetchone()[0]
  assert status==("Pass" if requirement is not None and i>=requirement and r<=.2 else "Fail"),(name,computed)
 metrics = ("-", "-", "-") if computed is None else computed
 out+="\t".join(map(str,(name,kind,link,lining,control,first,last,outer,sd,mu,room,air,status,*metrics)))+"\n"
if fixture.exists(): assert fixture.read_text()==out
else:
 fixture.parent.mkdir(exist_ok=True)
 with fixture.open("x") as f: f.write(out)
print(out)
