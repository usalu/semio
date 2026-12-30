from pathlib import Path
import json
import sqlite3

w=Path(__file__).parent / "🗑️generated"
r=Path("🧰️framework/🔨️modules/🖱️ui")
axis=r/"🧬️contract/📊️table-cell-pick"
engine=r/"🎯️targets/🧊️wgpu/⚙️engine"
fixture=json.loads((axis/"🧪️tests/🧫️fixtures/table-cell-pick.json").read_text())
database=sqlite3.connect(":memory:")
projections=[]
for case in fixture["cases"]:
    wire=database.execute("""
      SELECT printf('table-cell:%s:%d:%d:%d:%d:%s%s%s', ?1, ?2, ?3,
                    length(cast(?4 AS blob)), length(cast(?5 AS blob)), ?4, ?5, ?6)
    """, (case["operation"],case["row"],case["column"],case["window"],case["table"],case["scope"])).fetchone()[0]
    assert wire==case["id"], (wire,case)
    def literal(key):
        return json.dumps(case[key],ensure_ascii=False)
    projections.append(
        f"    let id = {literal('id')};\n"
        "    let pick = TableCellPick::parse(id).expect(\"canonical table cell\");\n"
        f"    assert_eq!((pick.operation, pick.row, pick.column), ({case['operation']}, {case['row']}, {case['column']}));\n"
        f"    assert_eq!((pick.window, pick.table, pick.scope), ({literal('window')}, {literal('table')}, {literal('scope')}));\n"
        "    assert_eq!(pick.id(), id);"
    )
for invalid in fixture["invalid"]:
    projections.append(f"    assert!(TableCellPick::parse({json.dumps(invalid,ensure_ascii=False)}).is_none());")
for line in (engine/"band-reveal-fixture.tsv").read_text().splitlines():
    name,*fields=line.split("\t")
    total,offset,length,fixed,target=map(int,fields[:5])
    expected=fields[5:]
    option="None" if expected[0]=="-" else f"Some(({expected[0]}, {expected[1]}))"
    projections.append(f"    assert_eq!(reveal_columns_banded({total}, {offset}, {length}, {fixed}, {target}), {option}, \"{name}\");")

def path(p):
    return json.dumps(str(p.resolve()),ensure_ascii=False)

src=f'''#[path = {path(axis/'🦀️.rs')}]
mod table_cell_pick;
#[path = {path(engine/'band-reveal.rs')}]
mod band_reveal;
extern crate self as ui_contract;
pub use table_cell_pick::TableBandAxis;
use table_cell_pick::TableCellPick;
use band_reveal::reveal_columns_banded;
fn main() {{
    let axis = TableBandAxis::new(1, 20, 3, 100).unwrap();
    assert_eq!((0..3).map(|i| axis.materialized_to_logical(i).unwrap()).collect::<Vec<_>>(), [0,20,21]);
    assert_eq!([0,20,21].map(|i| axis.logical_to_materialized(i)), [Some(0),Some(1),Some(2)]);
    assert!(TableBandAxis::new(2, 1, 3, 100).is_none());
    assert!(TableBandAxis::new(1, u32::MAX, 2, u32::MAX).is_none());
'''
(w/"table-cell-operation-rust-probe.rs").write_text(src+"\n".join(projections)+"\n}\n")
print(f"SQLite agrees with all {len(fixture['cases'])} canonical Unicode wire cases.")
