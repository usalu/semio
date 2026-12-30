"""🔎 Probe actual Find state and merge cursor with declared worksheet-text adapters."""
import json
import pathlib
import subprocess
import tempfile
from openpyxl import Workbook, load_workbook
from openpyxl.worksheet.cell_range import CellRange
from io import BytesIO

ticket = pathlib.Path(__file__).parent
existing = (ticket / "worksheet-merged-cells-probe.py").read_text()
context = {"__file__": str(ticket / "worksheet-merged-cells-probe.py")}
exec(existing[:existing.index("checks = []")], context)
base = context["base"]
find = base / "✏️editor/🔎️find"
fixture = json.loads((find / "🧪️tests/🧫️fixtures/merged-navigation.json").read_text())
source = (find / "scan.rs").read_text()
state = source[source.index("struct ScanState {"):source.index("/// 🔐 Retains a scan")]
matcher = (find / "matcher.rs").read_text().split("\n", 1)[1].split("#[cfg(test)]")[0]
quote = lambda value: json.dumps(value, ensure_ascii=False)
cells = ",".join(f'({row["position"][0]},{row["position"][1]},{quote(row["text"])})' for row in fixture["cells"])
pre = context["harness"].split("fn main() {")[0]
adapter = f'''
use merges::WorksheetMergeAnchorCursor;
static CELLS: &[(u32,u32,&str)] = &[{cells}];
struct XlsxSnapshot;
#[derive(Clone, Copy)] struct WorksheetCellPosition {{ row:u32, col:u32, path:[usize;3] }}
#[derive(Default)] struct WorksheetCellCursor {{ index:usize }}
enum WorksheetCellStatus {{ Cell(WorksheetCellPosition), Complete }}
impl WorksheetCellCursor {{
 fn advance(&mut self, _: &XmlNode, _:usize)->Result<(usize,WorksheetCellStatus), &'static str> {{
  if self.index == CELLS.len() {{ return Ok((1,WorksheetCellStatus::Complete)); }}
  let i=self.index; self.index+=1; let (row,col,_)=CELLS[i]; Ok((1,WorksheetCellStatus::Cell(WorksheetCellPosition{{row,col,path:[i,0,0]}})))
 }}
 fn sheet_data_index(&self,_:&XmlNode)->Result<usize,&'static str>{{Ok(0)}}
}}
#[derive(Default)] struct WorksheetCellTextCursor {{ index:usize }}
enum WorksheetCellTextStatus {{ Progress, Character(char), NeedPathBytes(usize), Complete }}
impl WorksheetCellTextCursor {{
 fn advance(&mut self,_:&XlsxSnapshot,_:&[u8],_:&XmlNode,cell:WorksheetCellPosition,_:&mut[u8],_:usize)->Result<(usize,WorksheetCellTextStatus),&'static str>{{
  let ch=CELLS[cell.path[0]].2.chars().nth(self.index); match ch {{Some(c)=>{{self.index+=1;Ok((1,WorksheetCellTextStatus::Character(c)))}},None=>Ok((1,WorksheetCellTextStatus::Complete))}}
 }}
 fn reset_cell(&mut self){{self.index=0}}
}}
'''
def opt(point):
    return "None" if point is None else f"Some(({point[0]},{point[1]}))"
checks = []
for case in fixture["find"]:
    checks.append(f'''{{ let pattern=Pattern::new({quote(case["query"])},false,false).unwrap(); let mut scan=ScanState::new(&pattern,{opt(case["start"])}); for _ in 0..100000 {{if scan.complete {{break}} scan.unit(&XlsxSnapshot,b"",&root,&mut []).unwrap();}} assert!(scan.complete); assert_eq!(scan.after.or(scan.wrapped).map(|p|(p.row,p.col)),{opt(case["hit"])}); }}''')
for case in fixture["goto"]:
    row, col = case["position"]
    checks.append(f'''{{ let mut cursor=WorksheetMergeAnchorCursor::new({row},{col}); for _ in 0..10000 {{cursor.advance(&root,1).unwrap(); if cursor.result().is_some() {{break}}}} let (anchor,_)=cursor.result().unwrap(); assert_eq!(anchor.unwrap_or(({row},{col})),{opt(case["anchor"])}.unwrap()); }}''')
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as work:
    directory = pathlib.Path(work)
    rust = directory / "navigation.rs"
    rust.write_text("\n".join((context["name_cursor"],context["range_cursor"],context["attribute"],context["merges"],pre,adapter,matcher,state,'fn main(){ for namespace in [REGULAR,STRICT] { let root=worksheet(namespace,&[Some("'+fixture["range"]+'")],None);',*checks,'} println!("actual ScanState, Matcher and merge cursor vectors passed in both namespaces");}')))
    binary = directory / "navigation"
    subprocess.run([pathlib.Path.home()/".cargo/bin/rustc","--edition=2024","-Awarnings","-o",binary,rust],check=True)
    subprocess.run([binary],check=True)

bounds = CellRange(fixture["range"])
def visible(position):
    row,col=position
    return not (bounds.min_row <= row <= bounds.max_row and bounds.min_col <= col+1 <= bounds.max_col) or position == [bounds.min_row,bounds.min_col-1]
for row in fixture["goto"]:
    point=row["position"]
    assert (point if visible(point) else [bounds.min_row,bounds.min_col-1]) == row["anchor"]
for case in fixture["find"]:
    start=case["start"]
    if start is not None and not visible(start): start=[bounds.min_row,bounds.min_col-1]
    hits=sorted(row["position"] for row in fixture["cells"] if visible(row["position"]) and case["query"].lower() in row["text"].lower())
    expected=next((point for point in hits if start is None or point>start),hits[0] if hits else None)
    assert expected==case["hit"]
book=Workbook(); sheet=book.active; sheet.merge_cells(fixture["range"]); sheet["B2"]="target anchor"
try: sheet["C2"]="target hidden"
except AttributeError: pass
else: raise AssertionError("covered child accepted content")
data=BytesIO(); book.save(data); data.seek(0); reopened=load_workbook(data).active
assert reopened["B2"].value=="target anchor" and reopened["C2"].value is None
print("openpyxl bounds, all fixture navigation vectors, and saved merged visibility passed")
