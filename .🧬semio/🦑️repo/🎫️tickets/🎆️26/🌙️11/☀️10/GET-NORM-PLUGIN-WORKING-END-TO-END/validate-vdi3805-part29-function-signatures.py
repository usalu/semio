from pathlib import Path
import re, sqlite3
ticket=Path(__file__).parent
txt=ticket/"🗑️generated/vdi3805-29-042026.txt"
r=next(Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts").glob("*vdi3805"))
d=next(x for x in r.rglob("⚖️checks") if x.is_dir())
fixture=d/"🧪️tests/🔣️part29-functions.tsv"
db=sqlite3.connect(":memory:")
db.execute("create table a(c text,s text,position integer,p text,u text,r text,w integer,primary key(c,position))")
for block in re.split(r"^PAGE [2-5]\n",txt.read_text(),flags=re.M)[1:]:
 correction=re.search(r"^29-000[1-4]$",block,re.M).group()
 only=" ".join(block.split())
 signature=re.search(r"CHARACTER\((\d+)\) FUNCTION (P29_\w+)\s*\(([^)]*)\)",only)
 width,symbol,args=signature.groups()
 for order,name in enumerate(map(str.strip,args.split(",")),1):
  inputs,outputs=block.split("Parameter Ausgabe",1)
  input_def=re.search(r"^"+re.escape(name)+r" REAL\s",inputs,re.M)
  output_def=re.search(r"^"+re.escape(name)+r" REAL\s",outputs,re.M)
  assert bool(input_def)!=bool(output_def),(symbol,name)
  data=inputs if input_def else outputs
  definition=re.search(r"^"+re.escape(name)+r" REAL\s+([^\n]*(?:\n(?!\w+ REAL|Parameter |PAGE |VDI3805)[^\n]*)*)",data,re.M).group(1)
  unit=re.search(r"(?:^|\s)(°C|hPa|mm/m|a)(?:\s|$)",definition)
  assert unit,(symbol,name,definition)
  db.execute("insert into a values(?,?,?,?,?,?,?)",(correction,symbol,order,name,unit.group(1),"in" if input_def else "out",int(width)))
assert db.execute("select count(*) from a").fetchone()[0]==15
assert db.execute("select p from a where c='29-0003' order by position").fetchall()==[("LifeTime",),("MaxPressure",),("MaxTemp",)]
assert db.execute("select position,p from a where c='29-0004' and r='out'").fetchall()==[(2,"MaxPressure")]
assert db.execute("select c,count(*) from a where r='out' group by c").fetchall()==[(f"29-000{i}",1) for i in range(1,5)]
header="correction\tsymbol\tposition\tparameter\tunit\tdirection\treturn-characters\n"
out=header+"".join("\t".join(map(str,row))+"\n" for row in db.execute("select * from a order by c,position"))
if fixture.exists(): assert fixture.read_text()==out
else:
 fixture.parent.mkdir(exist_ok=True)
 with fixture.open("x") as f:f.write(out)
print(out)
