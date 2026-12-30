from pathlib import Path
import json
import sqlite3
import subprocess

ticket = Path(__file__).parent
nest = Path("✏️s/🔌️plugins/🪺️nest")
branch = next((nest/"🗿️artifacts").glob("*2d"))/"🏅️standards/🔖️1/🪆️subsets/✳️any"
editor = branch/"✏️editor"
law = json.loads((editor/"🧪️tests/🧫️fixtures/linear-inventory.json").read_text())
group, quantity = law["group"], law["quantity"]
target, length = float(law["targetLength"]), float(law["elementLength"])
with sqlite3.connect(":memory:") as db:
    db.execute("create table copies(id integer primary key, size real)")
    db.executemany("insert into copies values (?, ?)", [(i, length) for i in range(quantity)])
    placed, = db.execute("select count(*) from (select sum(size) over(order by id) as end from copies) where end <= ?", (target,)).fetchone()
    assert placed == law["placed"]
    highest, = db.execute("select max(id) from copies").fetchone()
    assert f"linear:copy:{group}#{highest}" == law["unplaced"]
    db.execute("delete from copies where id in (select id from copies order by id limit -1 offset 1)")
    assert db.execute("select id from copies").fetchall() == [(0,)]
source = (editor/"🧭️dispatch/🦀️.rs").read_text()
group_cases = source[source.index('        "linearNewGroup"'):source.index('        "linearElements"')]
engine = json.dumps(str((nest/"⚙️engine/📏️linear/🦀️.rs").resolve()), ensure_ascii=False)
code = f"""
extern crate self as semio_s_plugin_nest_foundation;
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct InstanceId {{pub part:u32,pub copy:u32}}
#[path={engine}]
mod engine;
#[derive(Clone)]
struct Nest2dLinearElement {{part_id:String,copy:u32,start:[f64;2],end:[f64;2],pinned_distance:Option<f64>}}
#[derive(Clone)]
struct Plan {{elements:Vec<Nest2dLinearElement>}}
#[derive(Clone)]
struct Rules {{linear:Option<Plan>}}
fn refusal(_: &str, message: &'static str)->&'static str {{message}}
fn number(value:&str)->Result<usize,&'static str>{{value.parse().map_err(|_|"invalid number")}}
fn finite(value:&str)->Result<f64,&'static str>{{value.parse::<f64>().ok().filter(|n|n.is_finite()).ok_or("invalid coordinate")}}
fn prepare(rules:&Rules)->Result<engine::Nester,&'static str>{{
    use engine::*;
    let point=|[x,y]:[f64;2]| Point{{x,y}};
    let elements=rules.linear.as_ref().unwrap().elements.iter().map(|row|Element{{instance:InstanceId{{part:0,copy:row.copy}},start:point(row.start),end:point(row.end)}}).collect();
    Nester::new(Problem{{curve:vec![point([0.0,0.0]),point([{target},0.0])],elements,gap:0.0}}).map_err(|_|"invalid problem")
}}
fn edit(mut rules:Rules,field:&str,value:&str)->Result<Rules,&'static str>{{
    match field {{
{group_cases}
        _ => return Err("unsupported"),
    }}
    prepare(&rules)?;
    Ok(rules)
}}
fn main(){{
    use engine::Step;
    let rules=edit(Rules{{linear:Some(Plan{{elements:Vec::new()}})}},"linearNewGroup",{json.dumps(group)}).unwrap();
    let rules=edit(rules,"linearGroupQuantity:{group}","{quantity}").unwrap();
    let elements=&rules.linear.as_ref().unwrap().elements;
    assert_eq!(elements.iter().map(|row|row.copy).collect::<Vec<_>>(),(0..{quantity}).collect::<Vec<_>>());
    assert!(elements.iter().all(|row|row.end[0]=={length}&&row.pinned_distance.is_none()));
    let mut solver=prepare(&rules).unwrap();
    let mut placed=0;
    let mut unplaced=Vec::new();
    loop{{match solver.advance(){{Step::Placed(_)=>placed+=1,Step::Unplaced(id)=>unplaced.push(id.copy),Step::Done=>break}}}}
    assert_eq!(placed,{law["placed"]});
    assert_eq!(format!("linear:copy:{group}#{{}}",unplaced.last().unwrap()),{json.dumps(law["unplaced"])});
    let reduced=edit(rules.clone(),"linearGroupQuantity:{group}","1").unwrap();
    assert_eq!(reduced.linear.unwrap().elements[0].copy,0);
    assert!(edit(rules.clone(),"linearGroupEndX:{group}","0").is_err());
    assert!(edit(rules,"linearGroupQuantity:{group}","20001").is_err());
}}
"""
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
harness = generated / "linear-inventory-smoke.rs"
binary = generated / "linear-inventory-smoke"
harness.write_text(code)
rust = next(Path.home().glob(".rustup/toolchains/stable-*/bin/rustc"))
try:
    subprocess.run([str(rust), "--edition=2021", "-Awarnings", str(harness), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
finally:
    harness.unlink(missing_ok=True)
    binary.unlink(missing_ok=True)
print("Linear group edit branches and production engine agreed with the independent SQLite inventory fixture.")
