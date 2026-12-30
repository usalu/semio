from pathlib import Path
import json, sqlite3, subprocess, tempfile

root = Path.cwd()
subset = next(root.glob("✏️s/*plugins/*nest/*artifacts/*2d/*standards/*1/*subsets/*any"))
mutation = next(subset.glob("*schema/*mutations/*change-part/*.rs")).read_text()
diff = next(subset.glob("*schema/*mutations/*change-part/*diff/*.rs")).read_text()
inverse = next(subset.glob("*schema/*mutations/*change-part/*inverse/*.rs")).read_text()
fixture = json.loads(next(subset.glob("*schema/*mutations/*tests/*fixtures/part-field-guard.json")).read_text())
with sqlite3.connect(":memory:") as db:
    db.execute("create table item (priority integer, spacing real, label text)")
    db.execute("insert into item values (?, ?, ?)", (fixture["priority"],fixture["spacing"],fixture["label"]))
    db.execute("update item set priority=? where priority=?", (fixture["nextPriority"],fixture["priority"]))
    db.execute("update item set spacing=? where spacing=?", (fixture["nextSpacing"],fixture["spacing"]))
    assert db.execute("select priority,spacing from item").fetchone()==(fixture["nextPriority"],fixture["nextSpacing"])
    assert db.execute("update item set priority=? where priority=?", (fixture["stalePriority"],fixture["priority"])).rowcount==0
    db.execute("update item set priority=? where priority=?", (fixture["priority"],fixture["nextPriority"]))
    db.execute("update item set label=null where label=?", (fixture["label"],))
    assert db.execute("select priority,spacing,label from item").fetchone()==(fixture["priority"],fixture["nextSpacing"],None)

def block(source, marker):
    start = source.index(marker)
    brace = source.index("{", start)
    depth, end = 1, brace + 1
    while depth:
        depth += (source[end] == "{") - (source[end] == "}")
        end += 1
    return source[start:end]

code = r"""
#[derive(Clone,Debug,PartialEq)] struct Nest2dContour(i32);
#[derive(Clone,Debug,PartialEq)] enum Nest2dOrientation { Fixed, Free }
#[derive(Clone,Debug,PartialEq)] struct Nest2dPart { id:String,label:Option<String>,outline:Nest2dContour,holes:Vec<Nest2dContour>,quantity:u32,priority:i32,value:f64,orientation:Nest2dOrientation,mirrorable:bool,grain_degrees:Option<f64>,material:Option<String>,thickness:Option<f64>,spacing:Option<f64>,allowed_stock_ids:Vec<String>,group:Option<String>,minimum_grade:Option<u32> }
#[derive(Clone,Debug,PartialEq)] struct Nest2dSnapshot {parts:Vec<Nest2dPart>}
#[derive(Debug)] struct Nest2dRefusal;
impl Nest2dRefusal {fn new(_: &str,_:&str,_:&str,_:&str)->Self{Self}}
fn part<'a>(base:&'a Nest2dSnapshot,id:&str)->Option<&'a Nest2dPart>{base.parts.iter().find(|p|p.id==id)}
fn missing_part(_: &str)->Nest2dRefusal {Nest2dRefusal}
fn validate_part(p:&Nest2dPart)->Result<(),Nest2dRefusal>{if p.spacing.is_some_and(|x|x<0.){Err(Nest2dRefusal)}else{Ok(())}}
fn insert_part(base:&mut Nest2dSnapshot,p:Nest2dPart){base.parts.push(p);base.parts.sort_by(|a,b|a.id.cmp(&b.id));}
mod semio_framework_value {pub type ValueError=();}
#[derive(Clone,Debug,PartialEq)] ENUM
IMPL_EDIT
#[derive(Clone,Debug,PartialEq)] STRUCT
IMPL_CHANGE
SUCCESSOR
INVERSE
fn main(){
 let initial=Nest2dPart{id:"part".into(),label:Some("old".into()),outline:Nest2dContour(0),holes:vec![],quantity:2,priority:PRIORITY,value:0.,orientation:Nest2dOrientation::Fixed,mirrorable:false,grain_degrees:None,material:None,thickness:None,spacing:Some(SPACING),allowed_stock_ids:vec![],group:None,minimum_grade:None};
 let base=Nest2dSnapshot{parts:vec![initial.clone()]};
 let mut changed=initial.clone();changed.priority=NEXT_PRIORITY;let priority=ChangePart::between(&initial,&changed,"priority").unwrap();
 changed=initial.clone();changed.spacing=Some(NEXT_SPACING);let spacing=ChangePart::between(&initial,&changed,"spacing").unwrap();
 let first=successor(&priority,&base).unwrap();let merged=successor(&spacing,&first).unwrap();
 assert_eq!(merged,successor(&priority,&successor(&spacing,&base).unwrap()).unwrap());
 assert!(successor(&priority,&first).is_err());
 let undo=inverse::<ChangePart>(&priority,&base).unwrap().pop().unwrap();let undone=successor(&undo,&merged).unwrap();
 assert_eq!(undone.parts[0].priority,PRIORITY);assert_eq!(undone.parts[0].spacing,Some(NEXT_SPACING));
 changed=initial.clone();changed.label=None;let clear=ChangePart::between(&initial,&changed,"label").unwrap();assert_eq!(successor(&clear,&merged).unwrap().parts[0].label,None);
 macro_rules! field_case { ($name:literal,$field:ident,$value:expr) => {{ let mut after=initial.clone();after.$field=$value;let event=ChangePart::between(&initial,&after,$name).unwrap();let next=successor(&event,&base).unwrap();assert_eq!(next.parts[0],after);let undo=inverse::<ChangePart>(&event,&base).unwrap().pop().unwrap();assert_eq!(successor(&undo,&next).unwrap(),base);assert!(successor(&event,&next).is_err()); }}; }
 field_case!("label",label,None);field_case!("outline",outline,Nest2dContour(1));field_case!("holes",holes,vec![Nest2dContour(2)]);
 field_case!("priority",priority,8);field_case!("value",value,8.0);field_case!("orientation",orientation,Nest2dOrientation::Free);field_case!("mirrorable",mirrorable,true);
 field_case!("grainDegrees",grain_degrees,Some(12.0));field_case!("material",material,Some("wood".into()));field_case!("thickness",thickness,Some(3.0));field_case!("spacing",spacing,Some(5.0));
 field_case!("allowedStockIds",allowed_stock_ids,vec!["sheet".into()]);field_case!("group",group,Some("group".into()));field_case!("minimumGrade",minimum_grade,Some(2));
 println!("Actual typed field successor/inverse passed both orders, stale conflict, sibling-preserving undo and clear");
}
"""
code=code.replace("ENUM",block(mutation,"pub enum PartFieldEdit"))
code=code.replace("IMPL_EDIT",block(mutation,"impl PartFieldEdit"))
code=code.replace("STRUCT",block(mutation,"pub struct ChangePart"))
code=code.replace("IMPL_CHANGE",block(mutation,"impl ChangePart"))
code=code.replace("SUCCESSOR",block(diff,"pub fn successor(").replace("super::ChangePart","ChangePart"))
code=code.replace("INVERSE",block(inverse,"pub fn inverse<Op>").replace("super::ChangePart","ChangePart").replace("super::diff::successor","successor"))
for key,value in [("NEXT_PRIORITY",fixture["nextPriority"]),("NEXT_SPACING",fixture["nextSpacing"]),("PRIORITY",fixture["priority"]),("SPACING",fixture["spacing"])]: code=code.replace(key,str(value))
generated=Path(__file__).parent/"🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="part-field-",dir=generated) as work:
    source=Path(work)/"check.rs";binary=Path(work)/"check";source.write_text(code)
    subprocess.run(["rustup","run","stable","rustc","--edition=2021","-Awarnings",str(source),"-o",str(binary)],check=True)
    subprocess.run([str(binary)],check=True)
print("SQLite independent guarded-field reference passed")
