import sqlite3,json,sys
from pathlib import Path
d=json.loads(Path(sys.argv[1]).read_text())
p=next(x["path"] for x in d["inputs"] if "🖼️assets" in x["path"])
model=json.loads(Path(p).read_text())
walls=sorted(key.encode() for key in model["walls"])
db=sqlite3.connect(":memory:")
db.execute("create table placement (identity blob primary key, ordinal integer)")
db.executemany("insert into placement values(?,?)",[(key,index) for index,key in enumerate(walls)])
def bounded(key):
    low,high,cursor=0,len(walls),0
    while low<high:
        mid=(low+high)//2
        a=walls[mid][cursor] if cursor<len(walls[mid]) else -1
        b=key[cursor] if cursor<len(key) else -1
        if a<b: low,cursor=mid+1,0
        elif a>b: high,cursor=mid,0
        elif a==-1: return (mid,)
        else: cursor+=1
    return None
openings=model["openings"]
choices=[row["host"].encode() for row in openings.values()] + walls + [b"",b"w-",b"w-b-south/unknown"] + ["w-ä".encode()]
for key in choices:
    assert bounded(key)==db.execute("select ordinal from placement where identity=?",(key,)).fetchone()
print(f"{len(choices)} bounded placement lookups match SQLite, including {len(openings)} shipped House opening references")
