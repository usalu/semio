from pathlib import Path
import json
import subprocess

ticket = Path(__file__).parent
scene = next(Path("✏️s/🔌️plugins/🪺️nest/🗿️artifacts").glob("*2d"))/"🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️scene"
fixture = json.loads((scene/"🧪️tests/🧫️fixtures/🔣️stock-hit.json").read_text())
source = (scene/"🦀️.rs").read_text()

def section(start, end):
    return source[source.index(start):source.index(end, source.index(start))]

def point(values):
    return "[" + ", ".join(repr(float(n)) for n in values) + "]"

def tuples(values):
    return ", ".join(f"({copy}, {x})" for copy,x in values)

outline = ", ".join(map(point, fixture["outline"]))
hole = ", ".join(map(point, fixture["hole"]))
cases = ", ".join(f'({point(row["point"])}, {str(row["hit"]).lower()})' for row in fixture["cases"])
preview = ", ".join(f'placement({row["copy"]}, {row["stockCopy"]}, {row["x"]})' for row in fixture["previewCases"])
sheet = "#[derive(Clone, Debug, PartialEq)]" + chr(10) + "pub struct Sheet"
code = f"""
use std::collections::{{BTreeMap,BTreeSet}};
type Contour = Vec<[f64;2]>;
fn ring(contour:&Contour)->Contour {{ contour.clone() }}
fn engine_contour(contour:&Contour)->&Contour {{ contour }}
fn stock_contour(stock:&Stock)->Contour {{ stock.outline.clone() }}
#[derive(Clone)]
struct Part {{id:String,quantity:u32}}
#[derive(Clone)]
struct Stock {{id:String,quantity:u32,outline:Contour,holes:Vec<Contour>}}
#[derive(Clone,Eq,PartialEq,Ord,PartialOrd)]
pub struct Nest2dInstanceKey {{part_id:String,copy:u32}}
#[derive(Clone)]
pub struct Nest2dPlacement {{part_id:String,copy:u32,stock_id:String,stock_copy:u32,x:i32,pinned:bool}}
impl Nest2dPlacement {{fn key(&self)->Nest2dInstanceKey {{Nest2dInstanceKey{{part_id:self.part_id.clone(),copy:self.copy}}}}}}
#[derive(Clone)]
pub struct Nest2dSnapshot {{parts:Vec<Part>,stock:Vec<Stock>,placements:Vec<Nest2dPlacement>}}
{section("pub fn contains(", "//#endregion 🔖️Geometry")}
{section(sheet, "/// 🟫️ Every drawn stock")}
{section("pub fn sheet_hit", "/// 🧩️ One placed copy")}
{section("pub fn with_preview", "/// 🗺️ One set of displayed stock")}
fn placement(copy:u32,stock_copy:u32,x:i32)->Nest2dPlacement {{Nest2dPlacement{{part_id:"a".into(),copy,stock_id:"board".into(),stock_copy,x,pinned:false}}}}
fn main() {{
    let held = placement(0,0,10);
    let doc = Nest2dSnapshot {{parts:vec![Part{{id:"a".into(),quantity:2}}],stock:vec![Stock{{id:"board".into(),quantity:1,outline:vec![{outline}],holes:vec![vec![{hole}]]}}],placements:vec![held.clone()]}};
    let sheet = Sheet {{stock:0, copy:0, offset:[100.,30.],local:[0.,0.,20.,20.]}};
    for ([x,y],hit) in [{cases}] {{
        assert_eq!(sheet_hit(&doc,std::slice::from_ref(&sheet),[x+100.,y+30.]).is_some(),hit);
        assert!(sheet_at(std::slice::from_ref(&sheet),[x+100.,y+30.]).is_some());
    }}
    let preview = [{preview}];
    assert!(matches!(with_preview(&doc,&[],&BTreeSet::new()),std::borrow::Cow::Borrowed(_)));
    let displayed = with_preview(&doc,&preview,&[held.key()].into());
    let found:Vec<_> = displayed.placements.iter().map(|row|(row.copy,row.x)).collect();
    assert_eq!(found,vec![{tuples(fixture["keptPoses"])}]);
    let mut pinned = doc.clone();
    pinned.placements[0].pinned = true;
    let shown = with_preview(&pinned,&preview,&BTreeSet::new());
    assert_eq!(shown.placements[0].x,10);
    assert!(shown.placements[0].pinned);
}}
"""
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
harness = generated / "planar-stock-hit.rs"
binary = generated / "planar-stock-hit"
harness.write_text(code)
rust = next(Path.home().glob(".rustup/toolchains/stable-*/bin/rustc"))
try:
    subprocess.run([str(rust), "--edition=2021", str(harness), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
finally:
    harness.unlink(missing_ok=True)
    binary.unlink(missing_ok=True)
print("Actual planar stock hit and preview merge helpers passed the shared fixture.")
