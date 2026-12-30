from pathlib import Path
import json
import sqlite3
import subprocess

ticket = Path(__file__).parent
b = next(Path("✏️s/🔌️plugins/🪺️nest/🗿️artifacts").glob("*2d"))/"🏅️standards/🔖️1/🪆️subsets/✳️any"
mutations = b/"🧬️schema/🧬️mutations"
fixture = json.loads((mutations/"🧪️tests/🧫️fixtures/resize-stock.json").read_text())
with sqlite3.connect(":memory:") as db:
    db.execute("create table stock(id text primary key, width real check(width>0), height real check(height>0), quantity integer, label text)")
    db.execute("insert into stock values (?, ?, ?, ?, ?)", ("board", fixture["initial"]["width"], fixture["initial"]["height"], fixture["quantity"], fixture["label"]))
    def resize(expected, target):
        return db.execute("update stock set width=?,height=? where id='board' and width=? and height=?",
                          (target["width"], target["height"], expected["width"], expected["height"])).rowcount
    assert resize(fixture["initial"], fixture["resize"]) == 1
    assert db.execute("select quantity,label from stock").fetchone() == (fixture["quantity"],fixture["label"])
    assert resize(fixture["initial"], fixture["resize"]) == 0
    assert resize(fixture["resize"], fixture["initial"]) == 1
    try:
        resize(fixture["initial"], fixture["invalid"])
    except sqlite3.IntegrityError:
        pass
    else:
        raise AssertionError("invalid width was accepted")
    assert resize(fixture["initial"], fixture["concurrent"]) == 1
    assert resize(fixture["initial"], fixture["resize"]) == 0

owner = (mutations/"📏️resize-stock/🦀️.rs").read_text()
job = (b/"✏️editor/🎭️modes/✏️edit/🛠️tools/🪺️nest/🏃️job/🦀️.rs").read_text()
payload = owner[owner.index("pub struct ResizeStock"):owner.index("impl<Op> MutationKind")]
overlay = job[job.index("fn held_stock_preview("):job.index("/// 🏃️ The resident run job.")]
def rectangle(key):
    data = fixture[key]
    return f'Nest2dRectangle {{ width:{float(data["width"])}, height:{float(data["height"])} }}'
harness = f"""
use std::collections::BTreeMap;
use std::sync::Arc;
#[derive(Clone, Debug, PartialEq)]
pub struct Nest2dRectangle {{width:f64,height:f64}}
#[derive(Clone, Debug, PartialEq)]
pub enum Nest2dStockOutline {{ Rectangle(Nest2dRectangle), Other }}
#[derive(Clone, Debug, PartialEq)]
pub struct Nest2dStock {{ id:String, outline:Nest2dStockOutline, quantity:u32, label:String }}
#[derive(Clone, Debug, PartialEq)]
pub struct Nest2dSnapshot {{ stock:Vec<Nest2dStock> }}
#[derive(Debug)]
pub struct Nest2dRefusal;
impl Nest2dRefusal {{
  fn new(_: &str,_:&str,_:&str,_:&str)->Self {{Self}}
}}
fn validate_stock(row:&Nest2dStock)->Result<(),Nest2dRefusal> {{
  if matches!(&row.outline,Nest2dStockOutline::Rectangle(size) if size.width.is_finite() && size.height.is_finite() && size.width>0. && size.height>0.) {{Ok(())}} else {{Err(Nest2dRefusal)}}
}}
#[derive(Clone,Debug)]
{payload}
{overlay}
fn main() {{
 let initial={rectangle("initial")};
 let resize={rectangle("resize")};
 let concurrent={rectangle("concurrent")};
 let invalid={rectangle("invalid")};
 let head=Arc::new(Nest2dSnapshot{{stock:vec![Nest2dStock{{id:"board".into(),outline:Nest2dStockOutline::Rectangle(initial.clone()),quantity:{fixture["quantity"]},label:{json.dumps(fixture["label"])}.into()}}]}});
 let mutation=ResizeStock{{id:"board".into(),expected:initial.clone(),rectangle:resize.clone()}};
 let replacement=successor(&mutation,&head).unwrap();
 let held=BTreeMap::from([("board".into(),mutation.clone())]);
 let preview=held_stock_preview(&head,&held);
 assert_eq!(*preview,replacement);
 assert_eq!(preview.stock[0].quantity,{fixture["quantity"]});
 assert_eq!(preview.stock[0].label,{json.dumps(fixture["label"])});
 assert_eq!(head.stock[0].outline,Nest2dStockOutline::Rectangle(initial.clone()));
 assert!(Arc::ptr_eq(&held_stock_preview(&head,&BTreeMap::new()),&head));
 let inverse=ResizeStock{{id:"board".into(),expected:resize,rectangle:initial}};
 assert_eq!(successor(&inverse,&replacement).unwrap(),*head);
 assert!(successor(&inverse,&head).is_err());
 assert!(successor(&ResizeStock{{rectangle:invalid,..mutation.clone()}},&head).is_err());
 let mut later=(*head).clone();
 later.stock[0].outline=Nest2dStockOutline::Rectangle(concurrent);
 let later=Arc::new(later);
 assert!(successor(&mutation,&later).is_err());
 assert!(Arc::ptr_eq(&held_stock_preview(&later,&held),&later));
}}
"""
generated = ticket/"🗑️generated"
generated.mkdir(exist_ok=True)
code = generated/"planar-resize.rs"
binary = generated/"planar-resize"
code.write_text(harness)
rust = next(Path.home().glob(".rustup/toolchains/stable-*/bin/rustc"))
try:
    subprocess.run([str(rust), "--edition=2021", str(code), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
finally:
    code.unlink(missing_ok=True)
    binary.unlink(missing_ok=True)
print("Actual shape guard and held overlay matched the independent SQLite mutation laws.")
