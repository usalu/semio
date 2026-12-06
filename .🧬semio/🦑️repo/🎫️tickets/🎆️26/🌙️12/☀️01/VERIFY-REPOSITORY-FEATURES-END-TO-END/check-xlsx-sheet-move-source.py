"""Compile the live XLSX calculation and reference sources against neutral fixture witnesses."""
import json
from pathlib import Path
import subprocess
import sys

relative_base = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base")
base = relative_base.resolve()
schema = base / "🧬️schema"
vocabulary = (schema / "🗣️vocabulary/🦀️.rs").read_text()
column_functions = vocabulary[vocabulary.index("pub fn column_letter("):vocabulary.index("/// 🔤️ Splits an A1-style")]
constants = "\n".join(line for line in vocabulary.splitlines() if line.startswith(("pub const XLSX_MAX_COLUMN:", "pub const XLSX_MAX_ROW:")))
literal = lambda value: json.dumps(value, ensure_ascii=False)
modules = {
    "formula": schema / "🗣️vocabulary/🧮️formula/🦀️.rs",
    "calculation": schema / "🧮️calculation/🦀️.rs",
    "rewrite": schema / "🧮️calculation/📋️shared-formula/🦀️.rs",
}
model = """
extern crate self as semio_s_artifact_stdio_xlsx_base_model;
extern crate self as semio_s_artifact_stdio_xlsx_base_vocabulary;
pub mod standards { pub mod v_ecma_376 { pub mod subsets { pub mod base { pub mod schema {
    pub mod snapshot {
        #[derive(Clone, Debug, PartialEq)] pub struct XlsxCell { pub row: u32, pub col: u32, pub value: XlsxCellValue }
        #[derive(Clone, Debug, PartialEq)] pub struct XlsxSheet { pub name: String, pub cells: Vec<XlsxCell> }
        #[derive(Clone, Debug, PartialEq)] pub struct XlsxWorkbook { pub sheets: Vec<XlsxSheet>, pub shared_strings: Vec<String> }
        #[derive(Clone, Debug, PartialEq)] pub enum XlsxCellValue {
            Empty, Number(f64), SharedString(usize), InlineString(String), Boolean(bool), Error(String),
            Formula { expr: String, cached: Option<Box<XlsxCellValue>> },
        }
    }
    pub mod inferences { pub mod workbook {
        #[derive(PartialEq)] pub struct XlsxDefinedName { pub local_sheet: Option<usize>, pub name: String, pub expression: String }
    } }
} } } } }
use standards::v_ecma_376::subsets::base::schema::snapshot::*;
fn sheet(name: &str, values: Vec<(&str, XlsxCellValue)>) -> XlsxSheet {
    let cells = values.into_iter().map(|(address, value)| {
        let formula::Expr::Cell(cell) = formula::parse_formula(address).unwrap() else { panic!("bad test address") };
        XlsxCell { row: cell.row, col: cell.col, value }
    }).collect();
    XlsxSheet { name: name.into(), cells }
}
fn number(value: f64) -> XlsxCellValue { XlsxCellValue::Number(value) }
fn check(book: &XlsxWorkbook, sheet: &str, address: &str, expected: f64) {
    let formula::Expr::Cell(reference) = formula::parse_formula(address).unwrap() else { panic!("bad test address") };
    let computed = calculation::recalculate_workbook(book);
    let cell = computed.iter().find(|cell| cell.sheet == sheet && (cell.row,cell.col) == (reference.row,reference.col)).unwrap_or_else(|| panic!("{sheet}!{address} absent"));
    let XlsxCellValue::Number(value) = cell.cached else { panic!("{sheet}!{address} {:?}", cell.cached) };
    assert!((value-expected).abs() <= 1e-12, "{sheet}!{address}: {value} != {expected}");
}
"""
def cell_value(value):
    if type(value) is bool:
        return "XlsxCellValue::Boolean(" + literal(value) + ")"
    if isinstance(value, (int, float)):
        return f"number({float(value)})"
    if value.startswith("="):
        return "XlsxCellValue::Formula { expr: " + literal(value[1:]) + ".into(), cached: None }"
    return "XlsxCellValue::InlineString(" + literal(value) + ".into())"

def sheet_source(name, cells):
    items = ",".join(f"({literal(address)},{cell_value(value)})" for address,value in cells.items())
    return f"sheet({literal(name)}, vec![{items}])"

fixtures = base / "🧪️tests/🧫️fixtures"
cases = json.loads((fixtures / "🧮️formula-recalculation/📚️sheet-span.json").read_text())["cases"]
moves = json.loads((fixtures / "↕️sheet-span/🔣️.json").read_text())
main = ["fn main() {"]
for case in cases:
    sheets = [sheet_source(sheet["name"], sheet["cells"]) for sheet in case["sheets"]]
    main.append("let book = XlsxWorkbook { sheets: vec![" + ",".join(sheets) + "], shared_strings: vec![] };")
    for address, expected in case["expected"].items():
        sheet, cell = address.rsplit("!", 1)
        main.append(f"check(&book,{literal(sheet)},{literal(cell)},{float(expected)});")
    main.append(f'println!({literal(case["id"] + ": " + str(len(case["expected"])) + " calculations passed")});')
order = [sheet["name"] for sheet in moves["sheets"]]
for case in moves["cases"]:
    main.append(f"let expr = rewrite::rewrite_moved_sheet_references({literal(case['formula'])},{literal(case['move'])},{case['index']},&{literal(order)});")
    main.append(f"assert_eq!(expr,{literal(case['expected'])},{literal(case['id'])});")
    sheets_by_name = {sheet["name"]: sheet["value"] for sheet in moves["sheets"]}
    sheets = [sheet_source(name, {"A1":sheets_by_name[name]}) for name in case["order"]]
    sheets.append('sheet("Result",vec![("A1",XlsxCellValue::Formula {expr,cached:None})])')
    main.append("let book = XlsxWorkbook { sheets: vec![" + ",".join(sheets) + "], shared_strings: vec![] };")
    main.append(f'check(&book,"Result","A1",{float(case["after"])});')
    main.append(f'println!({literal(case["id"]+" passed")});')
main.append("}")
generated = Path(__file__).parent / "🗑️generated"

def run_sources(root, tag, body):
    """🦀 Compile the selected workbook law against the exact live modules."""
    includes = [f"#[path={literal(str(root / path.relative_to(base)))}] mod {name};" for name,path in modules.items()]
    source = generated / f"xlsx-span-{tag}.rs"
    source.write_text("\n".join([model, constants, column_functions, *includes, *body]))
    binary = generated / f"xlsx-span-{tag}"
    subprocess.run(["repo","tools","exec","--light","rustc","--","--edition=2024","-Adead_code",str(source),"-o",str(binary)],check=True)
    return binary

if __name__ == "__main__":
    subprocess.run([str(run_sources(base, "focused", main))], check=True)

    if len(sys.argv) > 1:
        baseline = run_sources(Path(sys.argv[1]) / relative_base, "baseline", main)
        result = subprocess.run([str(baseline)], capture_output=True, text=True)
        print(result.stdout, end="", flush=True)
        assert result.returncode != 0 and "local-sheet-span: 12 calculations passed" in result.stdout, result.stderr
        if "Summary!Z9 absent" in result.stderr:
            print("The prior parser did not compute SUM(A:A).", flush=True)
        else:
            assert "#REF!" in result.stderr, result.stderr
            print("The prior calculator did not resolve the accented worksheet qualifier.", flush=True)
