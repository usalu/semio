from pathlib import Path
import json
import runpy
import sqlite3
import subprocess
import tempfile

ticket = Path(__file__).parent
native = runpy.run_path(str(ticket / "nest2d-native-contour-source-check.py"))
path = native["subset"] / "🧬️schema/💡️inferences/🔄️conversion"
fixture = json.loads((path / "🧪️tests/🧫️fixtures/problem-setup.json").read_text())
with sqlite3.connect(":memory:") as db:
    db.execute("create table stock (position integer, id text)")
    db.executemany("insert into stock values (?, ?)", enumerate(row["id"] for row in fixture["stock"]))
    assert db.execute("select distinct position from stock where id in (?,?,?) order by position",
                      fixture["parts"][0]["allowedStockIds"]).fetchall() == [(0,), (1,)]
    db.execute("create table part (position integer, kind text)")
    db.executemany("insert into part values (?, ?)", enumerate(row["group"] for row in fixture["parts"]))
    assert db.execute("select dense_rank() over (order by first_pos) - 1 from (select position, min(position) over (partition by kind) first_pos from part) order by position").fetchall() == [(0,), (0,), (1,)]

schema = (native["subset"] / "🧬️schema/📸️snapshot/🦀️.rs").read_text()
conversion = (path / "🦀️.rs").read_text()
block = native["block"]
decls = []
copy = {"Nest2dStepOrientation", "Nest2dRectangle", "Nest2dQualityZone", "Nest2dZoneKind", "Nest2dObjective", "Nest2dCorner", "Nest2dMargin"}
for kind, name in (
    ("struct","Nest2dStepOrientation"), ("struct","Nest2dListOrientation"), ("enum","Nest2dOrientation"),
    ("struct","Nest2dRectangle"), ("enum","Nest2dStockOutline"), ("struct","Nest2dQualityZone"),
    ("enum","Nest2dZoneKind"), ("struct","Nest2dZone"), ("struct","Nest2dMargin"),
    ("struct","Nest2dPart"), ("struct","Nest2dStock"), ("enum","Nest2dObjective"),
    ("enum","Nest2dCorner"), ("struct","Nest2dRules"),
):
    declaration = block(schema, f"pub {kind} {name} {{")
    declaration = "\n".join(line for line in declaration.splitlines() if not line.lstrip().startswith("#["))
    if name in copy:
        declaration = "#[derive(Clone,Copy)]\n" + declaration
    decls.append(declaration)
code = native["source"].split("fn main(){")[0]
code += "\nuse problem::{Corner,Margins,Objective,PlanarPart,PlanarProblem,PlanarRules,PlanarStock,Rotation,Zone};\n"
code += "use std::collections::{BTreeMap,BTreeSet};\n"
code += "\n".join(decls)
code += "\nstruct Nest2dLinearSnapshot;\nstruct Nest2dSnapshot { parts: Vec<Nest2dPart>, stock: Vec<Nest2dStock>, rules: Nest2dRules }\n"
code += "\n".join(block(conversion, marker) for marker in ("pub fn stock_contour(", "fn rotation(", "fn engine_rules("))
preparation = (path / "⏳️preparation/🦀️.rs").read_text().split("#[cfg(test)]")[0].replace("//! ⏳️ Resumable conversion of authored sheet geometry into the planar problem.\n", "").replace("use super::*;", "", 1)
preparation = preparation.replace('#[path = "🧹️retirement/🦀️.rs"]', '#[path = ' + json.dumps(str((path / "⏳️preparation/🧹️retirement/🦀️.rs").resolve()), ensure_ascii=False) + ']')
code += "\nmod conversion { use super::*;\n" + preparation + "\n}\n"
code += r"""
fn main(){
 let contour=INVENTORY_CONTOUR;
 let stock=[("stock-a", true),("stock-b",false)].into_iter().map(|(id, patterned)| Nest2dStock {
    id:id.into(), label:None, outline:if patterned {Nest2dStockOutline::Contour(contour.clone())}else{Nest2dStockOutline::Rectangle(Nest2dRectangle{width:120.,height:45.})},
    holes:if patterned{vec![contour.clone()]}else{Vec::new()}, zones:if patterned{vec![
        Nest2dZone{id:"zone-1".into(),kind:Nest2dZoneKind::Quality(Nest2dQualityZone{grade:4}),outline:contour.clone()},
        Nest2dZone{id:"zone-2".into(),kind:Nest2dZoneKind::Defect,outline:contour.clone()}
    ]}else{Vec::new()}, quantity:2,cost:3.,material:None,thickness:None,grain_degrees:Some(90.),remnant:patterned,
    margin:Nest2dMargin{left:1.,right:2.,bottom:3.,top:4.}
 }).collect();
 let parts=[("profile-a","joined",vec!["stock-b","stock-a","stock-b"]),("profile-b","joined",vec!["stock-b"]),("profile-c","separate",Vec::new())]
   .into_iter().map(|(id,group,allowed)| Nest2dPart{
    id:id.into(),label:None,outline:contour.clone(),holes:if id=="profile-a"{vec![contour.clone()]}else{Vec::new()},
    quantity:2,priority:3,value:1.,orientation:Nest2dOrientation::List(Nest2dListOrientation{degrees:vec![0.,45.]}),
    mirrorable:true,grain_degrees:Some(90.),material:None,thickness:None,spacing:Some(2.),allowed_stock_ids:allowed.into_iter().map(str::to_string).collect(),
    group:Some(group.into()),minimum_grade:Some(1),
   }).collect();
 let document=std::sync::Arc::new(Nest2dSnapshot{parts,stock,rules:Nest2dRules{spacing:0.1,kerf:0.2,objective:Nest2dObjective::MinimiseExtent,
    part_in_hole:true,common_line:false,guillotine:false,start_corner:Nest2dCorner::TopLeft,work_limit:Some(20),seed:4,search_lanes:Some(2),curve_tolerance:Some(0.3),linear:None}});
 let expected=conversion::batch_problem(&document);
 assert_eq!(expected.parts.iter().map(|row| row.group).collect::<Vec<_>>(),[Some(0),Some(0),Some(1)]);
 assert_eq!(expected.parts[0].allowed_stock.as_deref(),Some([0,1].as_slice()));
 assert_eq!(expected.stock[0].zones[0].grade,4);
 assert_eq!(expected.stock[0].defects.len(),1);
 assert_eq!(expected.rules.lanes,2);
 for budget in [1,2,7]{
    let mut preparation=conversion::ProblemPreparation::new(std::sync::Arc::clone(&document));
    let mut turns=0;
    assert!(preparation.advance(0).is_none());
    let done=loop { turns+=1; if let Some(done)=preparation.advance(budget){break done} assert!(turns<100); };
    assert!(turns>1);
    assert_eq!(done,expected);
    assert!(preparation.advance(1).is_none());
 }
 for cut in [0,1,2,7,20,50,100]{
    let owners=std::sync::Arc::strong_count(&document);
    let mut preparation=conversion::ProblemPreparation::new(std::sync::Arc::clone(&document));
    for _ in 0..cut { if preparation.advance(1).is_some() { break; } }
    let mut retirement=preparation.into_retirement();
    assert!(std::sync::Arc::ptr_eq(retirement.source(),&document));
    assert_eq!(retirement.advance(0),(0,false));
    loop { let (spent,done)=retirement.advance(3); assert!(spent<=3); if done {break} assert!(spent>0); }
    assert_eq!(retirement.advance(1),(0,true));
    assert_eq!(conversion::batch_problem(&document),expected);
    assert!(std::sync::Arc::ptr_eq(retirement.source(),&document));
    assert_eq!(std::sync::Arc::strong_count(&document),owners+1);
    drop(retirement);
    assert_eq!(std::sync::Arc::strong_count(&document),owners);
 }
 let mut document=std::sync::Arc::try_unwrap(document).ok().unwrap();
 document.parts[0].outline.segments=native_segments(20_000);
 let mut interrupted=conversion::ProblemPreparation::new(&document);
 for _ in 0..10_000 { assert!(interrupted.advance(1).is_none()); }
 let mut retirement=interrupted.into_retirement();
 let mut retired=0;
 loop { let (spent,done)=retirement.advance(1); retired+=spent; if done {break} assert_eq!(spent,1); }
 assert!(retired>=9_990);
 assert_eq!(retirement.advance(1),(0,true));
 let mut preparation=conversion::ProblemPreparation::new(&document);
 for _ in 0..20_000 { assert!(preparation.advance(1).is_none()); }
 assert_eq!(preparation.advance(usize::MAX).unwrap(),conversion::batch_problem(&document));
}
fn native_segments(n:usize)->Vec<Nest2dSegment>{(0..n).map(|i|Nest2dSegment::Line(Line{to:[i as f64,3.]})).collect()}
""".replace("INVENTORY_CONTOUR", native["source"].split(" let native=",1)[1].split(";let engine=",1)[0])
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="problem-setup-",dir=generated) as work:
    file, binary = Path(work)/"check.rs", Path(work)/"check"
    file.write_text(code)
    subprocess.run(["rustup","run","stable","rustc","--edition=2021","-Awarnings",str(file),"-o",str(binary)],check=True)
    subprocess.run([str(binary)],check=True)
print("Actual conversion and planar problem structs agree for retained geometry, including a 20,000-edge contour; SQLite confirms stock and group ordering")
