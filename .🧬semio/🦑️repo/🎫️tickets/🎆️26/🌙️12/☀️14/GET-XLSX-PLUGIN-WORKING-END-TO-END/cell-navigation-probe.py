"""🧭 Compile the worksheet address parser and target against the real cell pick wire."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile

root = Path(sys.argv[1])
editor = root / "✏️editor"
find = editor / "🔎️find"
fixture = json.loads((find / "🧪️tests/🔬️unit/goto.json").read_text())
keys = json.loads(Path(sys.argv[2]).read_text())
ui = Path("🧰️framework/🔨️modules/🖱️ui/🧬️contract/📊️table-cell-pick")

def definition(file, name):
    text = file.read_text()
    start = text.index(name)
    return text[start:text.index("\n}", start) + 2]

source = r'''
#![allow(dead_code)]
extern crate self as semio_framework_value;
extern crate self as semio_plugin;
extern crate self as semio_s_artifact_stdio_contract;
extern crate self as semio_s_artifact_stdio_xlsx_base_model;

type DslValue = std::collections::BTreeMap<&'static str, String>;
#[derive(Debug, PartialEq, Eq)] enum XlsxEditorCommand {
    GoTo { sheet_name: String, sheet_id: String, row: u32, column: u32 },
}
#[derive(Debug)] pub struct Fault(&'static str);
impl From<&'static str> for Fault {
    fn from(message: &'static str) -> Self { Self(message) }
}
fn window_kit_required_text_argument(args: Option<&DslValue>, key: &str) -> Result<String, Fault> {
    args.and_then(|args| args.get(key)).cloned().ok_or(Fault("missing argument"))
}

pub const TREE_WINDOW_PATH_SEPARATOR: &str = "␟";
const XLSX_MAX_ROW: u32 = 1_048_576;
const XLSX_MAX_COLUMN: u32 = 16_383;
const CELLS_DOMAIN: &str = "cells";
const CELL_GRANULARITY: &str = "cell";
struct InteractionWrite { domain: String, targets: [String; 2] }
impl InteractionWrite {
    fn replace(domain: &str, _: &str, targets: [String; 2]) -> Self {
        Self { domain: domain.into(), targets }
    }
}
'''
pick_source = (ui / "🦀️.rs").read_text()
source += "\nmod app {\n" + pick_source[pick_source.index("/// 🎯 A cell selection"):].split("#[cfg(test)]", 1)[0] + "\n}"
range_root = root / "🧬️schema/💡️inferences/🧮️array-formula"
range_source = (range_root / "📐️range/🦀️.rs").read_text()
source += '\nmod range {\n' + range_source.split("#[cfg(test)]", 1)[0] + '\n}\n'
source += 'use range::ArrayRangeCursor;\n' + definition(range_root / "🦀️.rs", "pub fn array_formula_bounds")
source += r'''
pub mod standards { pub mod v_ecma_376 { pub mod subsets { pub mod base { pub mod schema {
    pub mod inferences { pub mod array_formula { pub use crate::array_formula_bounds; }}
}}}}}
'''
vocabulary = root / "🧬️schema/🗣️vocabulary/🦀️.rs"
for name in ["pub fn column_letter(", "fn column_letter_in(", "pub fn column_index("]:
    source += "\n" + definition(vocabulary, name)
source += "\n" + definition(editor / "📋️clipboard/🦀️.rs", "pub fn cell_id(")
source += "\n" + definition(editor / "📋️clipboard/🦀️.rs", "pub fn parse_id(")
source += "\nmod worksheet_pin { pub mod windows {\n"
windows = root / "📌️worksheet-pin/🪟️windows.rs"
for name in ["pub fn editor_grid_key(", "pub fn viewer_grid_key(", "fn grid_key("]:
    source += "\n" + definition(windows, name)
source += "\n}}\n"
source += "\nmod selection { use super::*;\n"
for name in ["pub fn destination(", "pub fn write("]:
    source += "\n" + definition(find / "selection.rs", name)
source += "\n}\nmod job { use super::*;\n" + definition(find / "job.rs", "pub fn parse_goto(") + "\n}\n"
source += r'''
fn arguments(input: &str) -> DslValue {
    [("sheetId", "rId2"), ("sheetName", "Daten"), ("value", input), ("locale", "de")]
        .into_iter().map(|(key,value)| (key,value.to_owned())).collect()
}
fn main() {
'''
literal = lambda value: json.dumps(value, ensure_ascii=False)
for case in fixture["valid"]:
    row, col = case["target"]
    source += f'assert_eq!(job::parse_goto(Some(&arguments({literal(case["input"])}))).unwrap(), XlsxEditorCommand::GoTo {{ sheet_name:"Daten".into(),sheet_id:"rId2".into(),row:{row},column:{col} }});\n'
for case in fixture["invalid"]:
    source += f'assert!(job::parse_goto(Some(&arguments({literal(case)}))).is_err());\n'
row = fixture["publication"]
source += f'let write=selection::write({row["operation"]},{literal(row["window"])},{literal(row["sheet"])},{row["row"]},{row["column"]});\n'
source += f'assert_eq!(write.domain,{literal(row["cellDomain"])});\nassert_eq!(write.targets[0],{literal(row["scope"])});\n'
source += f'assert_eq!(app::TableCellPick::parse(&write.targets[1]).unwrap().window,{literal(row["window"])});\n'
source += f'assert_eq!(parse_id(&write.targets[1]),Some(({literal(row["sheet"])},{row["row"]},{row["column"]})));\n'
source += f'assert_eq!(app::TableCellPick::parse(&write.targets[1]).unwrap().table,{literal(row["table"])});\n'
for item in keys["sheets"]:
    source += f'assert_eq!(worksheet_pin::windows::editor_grid_key({literal(item["id"])}),{literal(item["editorGrid"])});\n'
    source += f'assert_eq!(worksheet_pin::windows::viewer_grid_key({literal(item["id"])}),{literal(item["viewerGrid"])});\n'
for item in keys["escaped"]:
    source += f'assert_eq!(worksheet_pin::windows::editor_grid_key({literal(item["id"])}),{literal(item["key"])});\n'
source += 'println!("4 accepted addresses, 10 refusals and one targeted publication and eight grid identities passed");\n}'

output = Path(__file__).parent / "🗑️generated"
output.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=output) as directory:
    work = Path(directory)
    unit = work / "navigation.rs"
    unit.write_text(source)
    binary = work / "navigation"
    rustc = Path.home() / ".cargo" / "bin" / "rustc"
    subprocess.run([rustc, "--edition=2024", "-o", binary, unit], check=True)
    subprocess.run([binary], check=True)
