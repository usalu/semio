"""🏷️ Check the named-range fixture against the live XLSX calculator."""
import json
from pathlib import Path
from runpy import run_path
import subprocess

shared = run_path(str(Path(__file__).with_name("check-xlsx-sheet-move-source.py")))
base = shared["base"]
fixtures = shared["fixtures"]
sheet_source = shared["sheet_source"]
literal = shared["literal"]
cases = json.loads((fixtures / "🧮️formula-recalculation/🏷️defined-ranges.json").read_text())["cases"]
main = ["fn main() {"]
for case in cases:
    sheets = [sheet_source(sheet["name"], sheet["cells"]) for sheet in case["sheets"]]
    main.append("let book = XlsxWorkbook { sheets: vec![" + ",".join(sheets) + "], shared_strings: vec![] };")
    names = []
    for name in case["names"]:
        local = "Some(" + str(name["local_sheet"]) + ")" if "local_sheet" in name else "None"
        names.append("XlsxDefinedName { name: " + literal(name["name"]) + ".into(), expression: " + literal(name["expression"]) + ".into(), local_sheet: " + local + " }")
    main.append("let names = vec![" + ",".join(names) + "];")
    main.append("let (computed, incomplete) = calculation::recalculate_after_edit(&book, &book, &names, &names); assert!(!incomplete);")
    for address, expected in case["expected"].items():
        sheet, cell = address.rsplit("!", 1)
        main.append(f"let formula::Expr::Cell(target) = formula::parse_formula({literal(cell)}).unwrap() else {{ panic!() }};")
        main.append(f"let actual = computed.iter().find(|c| c.sheet == {literal(sheet)} && c.row == target.row && c.col == target.col).unwrap().cached.clone(); assert_eq!(actual, Some(number({float(expected)})), {literal(address)});")
    main.append("println!(" + literal(case["id"] + ": passed") + ");")
main.append('let book = XlsxWorkbook { sheets: vec![sheet("S", vec![("A1", XlsxCellValue::Formula { expr: "SUM(écycle)".into(), cached: None })])], shared_strings: vec![] };')
main.append('let names = vec![XlsxDefinedName { name: "Écycle".into(), expression: "ÉCYCLE".into(), local_sheet: None }];')
main.append('let (updates, incomplete) = calculation::recalculate_after_edit(&book, &book, &names, &names); assert!(incomplete && updates.is_empty()); println!("unicode name cycle: passed");')
main.append("}")
body = ["use standards::v_ecma_376::subsets::base::schema::inferences::workbook::XlsxDefinedName;", *main]
binary = shared["run_sources"](base, "named-ranges", body)
subprocess.run([str(binary)], check=True)
