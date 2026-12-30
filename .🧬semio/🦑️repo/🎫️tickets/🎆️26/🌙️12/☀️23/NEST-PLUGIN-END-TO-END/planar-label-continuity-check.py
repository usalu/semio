from pathlib import Path
import json, sqlite3, subprocess, tempfile
root=Path.cwd()
tool=next(root.glob("✏️s/*/🪺️nest/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🪺️nest"))
engine=next(root.glob("✏️s/*/🪺️nest/⚙️engine"))
fixture=json.loads((tool/"🧪️tests/🧫️fixtures/label-continuity.json").read_text())
session=(tool/"🧠️session/🦀️.rs").read_text()
a=session.index("fn same_part_problem(");b=session.index("/// 🗺️ Where each part",a);helpers=session[a:b]
original=(Path(__file__).parent/"retained-sheet-session-check.py").read_text()
source=original.split("source.write_text(r"+chr(39)*3,1)[1]
source=source.split(chr(39)*3+".replace("+chr(39)+"SESSION",1)[0]
assert "pub struct Nest2dPart" in source and "pub struct Nest2dStock" in source
source=source.replace("use schema::snapshot::*;", "use schema::snapshot::*;\n"+helpers,1)
with sqlite3.connect(":memory:") as db:
 db.execute("create table fields(owner text,name text,solver integer)")
 for owner in ("part","stock"):
  for group,solver in (("display",0),("solver",1)):
   db.executemany("insert into fields values(?,?,?)",[(owner,n,solver) for n in fixture[owner][group]])
 checks=[]
 for owner,name,solver in db.execute("select owner,name,solver from fields order by owner,name"):
  ty="Nest2dPart" if owner=="part" else "Nest2dStock"
  fn="same_part_problem" if owner=="part" else "same_stock_problem"
  edit={"id":"b.id.push('x')","label":"b.label=Some(\"label\".into())","priority":"b.priority+=1","outline":"b.outline+=1.0" if owner=="stock" else "b.outline+=1"}.get(name,"b."+name+"+=1")
  checks.append(f"{{let a={ty}::default();let mut b=a.clone();{edit};assert_eq!({fn}(&a,&b),{str(not solver).lower()},\"{owner}.{name}\");}}")
probe="""
    let mut continuity = session::Nest2dNestSession::new_retained(Arc::new(doc.clone()), &[]);
    assert!(!continuity.has_pending_base());
    continuity.step(&mut || true);
    let first=continuity.preparation_progress().unwrap();
    let mut changed=doc.clone();changed.parts[0].label=Some("new label".into());changed.stock[0].label=Some("target".into());
    let fresh=Arc::new(changed.clone());continuity.rebind(Arc::clone(&fresh));assert!(continuity.has_pending_base());
    continuity.step(&mut || true);assert!(!continuity.has_pending_base());assert!(Arc::ptr_eq(continuity.base(),&fresh));
    assert!(continuity.preparation_progress().unwrap()>first);
    while continuity.preparation_progress().is_some_and(|p|p<4){continuity.step(&mut || true);}
    let before=continuity.preparation_progress().unwrap();changed.parts[0].label=Some("another".into());
    continuity.rebind(Arc::new(changed));continuity.step(&mut || true);
    assert!(continuity.preparation_progress().is_none_or(|p|p>before));
    while continuity.preparation_progress().is_some(){continuity.step(&mut || true);}
    for _ in 0..5{continuity.step(&mut || true);}
    let work=continuity.metrics().work_units;let mut next=doc.clone();next.stock[0].label=Some("shown".into());
    let fresh=Arc::new(next);continuity.rebind(Arc::clone(&fresh));continuity.step(&mut || true);
    assert!(Arc::ptr_eq(continuity.base(),&fresh));assert!(continuity.metrics().work_units>=work);
"""
needle="    let mut run = session::Nest2dNestSession::new_retained(Arc::new(doc.clone()), &[]);"
assert needle in source
source=source.replace(needle,"".join(checks)+"\n"+probe+needle).replace("SESSION",str((tool/"🧠️session/🦀️.rs").resolve()))
generated=Path(__file__).parent/"🗑️generated";generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as scratch:
 path=Path(scratch);rustc=["rustup","run","stable","rustc","--edition","2021","-L",f"dependency={path}"];crates={}
 for folder,name in [("🏛️foundation","foundation"),("🔷️geometry","geometry"),("◻️planar","planar")]:
  crate="semio_s_plugin_nest_"+name;output=path/("lib"+crate+".rlib");deps=[v for n,l in crates.items() for v in ("--extern",f"{n}={l}")]
  subprocess.run(rustc+["--crate-type","rlib","--crate-name",crate,str(engine/folder/"🦀️.rs"),*deps,"-o",str(output)],check=True);crates[crate]=output
 src=path/"check.rs";src.write_text(source);deps=[v for n,l in crates.items() for v in ("--extern",f"{n}={l}")];out=path/"check"
 subprocess.run(rustc+[str(src),*deps,"-o",str(out)],check=True);subprocess.run([str(out)],check=True)
print("Actual planar session preserves label-only setup and source revision; SQLite classifies all stock and part fields")
