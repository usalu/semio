from pathlib import Path
import json, sqlite3, subprocess, tempfile
root=Path("✏️s/🔌️plugins/🪺️nest/🗿️artifacts/🧊️3d")
session=next(root.glob("**/🪺️nest/🧠️session/🦀️.rs")).read_text()
fixture=json.loads(next(root.glob("**/display-metadata.json")).read_text())
a=session.index("fn same_part_problem(")
b=session.index("fn same_problem(",a)
helpers=session[a:b]
assert "same_part_problem" in session[b:] and "same_container_problem" in session[b:]
db=sqlite3.connect(":memory:")
db.execute("create table fields(owner text,name text,solver integer)")
for owner in ("part","container"):
 for group,solver in (("display",0),("solver",1)):
  db.executemany("insert into fields values(?,?,?)",[(owner,name,solver) for name in fixture[owner][group]])
checks=[]
for owner,name,solver in db.execute("select owner,name,solver from fields order by owner,name"):
 ty="Part3d" if owner=="part" else "Container3d"
 func="same_part_problem" if owner=="part" else "same_container_problem"
 checks.append(f"{{let a={ty}::default(); let mut b=a.clone(); b.{name}=1; assert_eq!({func}(&a,&b),{str(not solver).lower()},\"{owner}.{name}\");}}")
def ty(name,owner):
 return "#[derive(Clone,Default)] struct "+name+" {"+",".join(f"{field}:u32" for group in ("display","solver") for field in fixture[owner][group])+"}"
source=ty("Part3d","part")+"\n"+ty("Container3d","container")+"\n"+helpers+"\nfn main(){"+"".join(checks)+"}"
generated=Path(__file__).parent/"🗑️generated";generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as d:
 src=Path(d)/"main.rs";out=Path(d)/"check";src.write_text(source)
 subprocess.run(["rustup","run","stable","rustc","--edition=2021",str(src),"-o",str(out)],check=True)
 subprocess.run([str(out)],check=True)
print("Actual problem identity helpers match independent SQLite field classification")
