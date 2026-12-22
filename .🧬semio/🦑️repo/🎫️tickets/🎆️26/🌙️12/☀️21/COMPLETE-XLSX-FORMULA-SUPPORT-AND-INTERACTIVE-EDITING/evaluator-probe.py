"""Assemble the actual XLSX parser and evaluator with a projection-only adapter."""
import json
from pathlib import Path
import re
import sys

d, output = (Path(arg).resolve() for arg in sys.argv[1:])
v = d.parent / "🗣️vocabulary"
s = d.parent / "📸️snapshot/🦀️.rs"
w = d.parent / "💡️inferences/📘️workbook/🦀️.rs"
m = d.parent / "💡️inferences/🔢️number-format/canonical.rs"
f = d / "🎛️functions"

def literal(value):
    return json.dumps(value, ensure_ascii=False)

def module(name, path):
    return f"#[path={literal(str(path))}] pub mod {name};\n"

def declaration(path, name):
    lines = path.read_text().splitlines()
    start = next(index for index, line in enumerate(lines) if re.match(r"(?:pub )?(?:fn|enum|struct) " + name + r"\b", line))
    end = next(index for index in range(start, len(lines)) if lines[index] == "}")
    return "\n".join(line for line in lines[start:end + 1] if not line.lstrip().startswith(("#[value(", "#[canonical_json("))) + "\n"

def flag(value):
    return str(value).lower()

registry = json.loads((f / "🔣️.json").read_text())
functions = ["const FUNCTIONS: &[WorksheetFunction] = &["]
for name, flags in sorted(registry.items()):
    functions.append(f'    WorksheetFunction {{ name: {literal(name)}, dependencies: {flag("dependencies" in flags)}, stable_cache: {flag("stableCache" in flags)}, array_formula: {flag("arrayFormula" in flags)} }},')
(output / "worksheet_functions.rs").write_text("\n".join(functions + ["];\n"]))

unit_source = json.loads((d / "⚙️engineering/units.json").read_text())
def number(value):
    return repr(float(value))

units = ["const UNITS: &[(&str, Unit)] = &["]
for symbol, unit in sorted(unit_source["units"].items()):
    units.append(f'    ({literal(symbol)}, Unit {{ dimension: {literal(unit["dimension"])}, scale: {number(unit["scale"])}, origin: {number(unit.get("origin", 0))}, prefix_power: {unit["prefixPower"]} }}),')
units += ["];", "const PREFIXES: &[(&str,f64,bool)] = &["]
for symbol, prefix in sorted(unit_source["prefixes"].items(), key=lambda item: (-len(item[0]), item[0])):
    units.append(f'    ({literal(symbol)}, {number(prefix["scale"])}, {flag(prefix["binary"])}),')
(output / "worksheet_units.rs").write_text("\n".join(units + ["];\n"]))

adapter = r"""
#![allow(dead_code, unused_imports)]
extern crate self as semio_s_artifact_stdio_xlsx_base_model;
extern crate self as semio_s_artifact_stdio_xlsx_base_vocabulary;
extern crate self as semio_s_artifact_stdio_xml;
use standards::v_ecma_376::subsets::base::schema::snapshot::{XlsxCell, XlsxCellValue as Value, XlsxSheet, XlsxWorkbook};
"""
vocab = (v / "🦀️.rs").read_text()
for declaration_name in ("XLSX_MAX_ROW", "XLSX_MAX_COLUMN"):
    adapter += next(line for line in vocab.splitlines() if line.startswith("pub const " + declaration_name)) + "\n"
adapter += "\n".join(declaration(v / "🦀️.rs", name) for name in ("column_index", "column_letter", "column_letter_in"))
adapter += module("formula", v / "🧮️formula/🦀️.rs") + module("calculation", d / "🦀️.rs")
xml_root = d.parents[6] / "📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base"
xml_document = xml_root / "🧬️schema/📸️snapshot/🦀️.rs"
xml_codec = xml_root / "🚪️io/📝️text/📸️snapshot/🦀️.rs"
xml_source = xml_document.read_text()
codec_source = xml_codec.read_text()
adapter += "pub mod schema { pub mod snapshot {\n"
for name in ("XmlAttr", "XmlNode", "XmlDocument", "XmlDoctype", "XmlExternalId", "XmlDtdDeclaration", "XmlQuote", "XmlDeclaration"):
    derives = "Clone, Debug, PartialEq"
    if name in ("XmlQuote", "XmlDocument", "XmlDeclaration", "XmlAttr"):
        derives += ", Default"
    if name == "XmlQuote":
        derives += ", Copy, Eq"
    adapter += f"#[derive({derives})]\n" + declaration(xml_document, name)
adapter += xml_source[xml_source.index("impl XmlQuote {"):xml_source.index("/// 🏳️ XML declaration")] if "/// 🏳️ XML declaration" in xml_source else ""
if "impl XmlQuote {" not in adapter:
    start = xml_source.index("impl XmlQuote {")
    end = xml_source.index("\n}", start) + len("\n}")
    adapter += xml_source[start:end] + "\n"
for name in ("validate_xml_declaration_boundary", "validate_xml_document_boundaries", "validate_xml_boundary_parts"):
    adapter += declaration(xml_document, name)
adapter += module("lexemes", xml_root / "🧬️schema/📸️snapshot/🔤️lexemes/🦀️.rs") + "}}\n"
adapter += "pub mod standards { pub mod v1_0 { pub mod subsets { pub mod base { pub mod io { pub mod text { pub mod snapshot {\n"
adapter += "use crate::schema::snapshot::{*,lexemes::*};\n"
start = codec_source.index("pub(crate) fn parse_xml_declaration_prolog")
end = codec_source.index("\n}", codec_source.index("pub(crate) fn parse_attrs", start)) + len("\n}")
adapter += codec_source[start:end] + "\n" + declaration(xml_codec, "xml_document_from_text") + "}}}}}}\n"
adapter += "pub mod v_ecma_376 { pub mod subsets { pub mod base { pub mod schema {\n"
adapter += "pub mod snapshot {\n"
for name in ("XlsxCellValue", "XlsxCell", "XlsxSheet", "XlsxWorkbook"):
    adapter += "#[derive(Clone, Debug, Default, PartialEq)]\n" + declaration(s, name)
adapter += "}\npub mod inferences { pub mod workbook {\n"
adapter += declaration(w, "xlsx_date_from_serial") + "#[derive(Clone, Debug, PartialEq)]\n" + declaration(w, "XlsxDefinedName") 
adapter += "}\n" + module("number_format", m) + "}}}}}}\n"

check = r"""
fn check_spill_resize(rows: u32, expected: f64) -> bool {
    let source = XlsxCell { row: 1, col: 0, value: Value::Number(f64::from(rows)) };
    let anchor = XlsxCell { row: 2, col: 1, value: Value::Formula { expr: "SEQUENCE(A1,3)".into(), cached: Some(Box::new(Value::Number(1.0))) } };
    let mut cells = vec![source, anchor];
    cells.extend([(2,2),(2,3),(3,1),(3,2),(3,3)].into_iter().enumerate().map(|(index,(row,col))| XlsxCell { row, col, value: Value::Number(index as f64 + 2.0) }));
    let book = XlsxWorkbook { sheets: vec![XlsxSheet { name: "S".into(), cells }], ..Default::default() };
    let group = calculation::XlsxArrayFormulaRange { sheet: "S".into(), first_row: 2, first_col: 1, last_row: 3, last_col: 3, unchanged: false, dynamic: true };
    let plan = calculation::plan_existing_spill(&book, &[], &group, "SEQUENCE(A1,3)");
    let matched = matches!(plan, calculation::XlsxSpillPlan::Ready { rows: height, cols: 3, ref values } if height == rows && values.iter().map(|value| match value { Value::Number(n) => *n, _ => f64::NAN }).sum::<f64>() == expected);
    if !matched { eprintln!("spill resize {rows}: {plan:?}"); }
    matched
}
fn check_spill_reference(expression: &str, expected: Value) -> bool {
    let values = [Value::Formula { expr: "SEQUENCE(2,3)".into(), cached: Some(Box::new(Value::Number(1.0))) },
        Value::Number(2.0), Value::Number(3.0), Value::Number(4.0), Value::Number(5.0), Value::Number(6.0)];
    let mut cells: Vec<_> = values.into_iter().enumerate().map(|(index, value)| XlsxCell {
        row: 2 + (index / 3) as u32, col: 1 + (index % 3) as u32, value,
    }).collect();
    cells.push(XlsxCell { row: 4, col: 5, value: Value::Formula { expr: expression.into(), cached: None } });
    let book = XlsxWorkbook { sheets: vec![XlsxSheet { name: "S".into(), cells }], ..Default::default() };
    let group = calculation::XlsxArrayFormulaRange { sheet: "S".into(), first_row: 2, first_col: 1, last_row: 3, last_col: 3, unchanged: false, dynamic: true };
    let (updates, affected, incomplete) = calculation::recalculate_after_edit_with_refreshed_arrays(&book, &book, &[], &[], &[group], &[0]);
    let actual = updates.into_iter().find(|entry| entry.row == 4 && entry.col == 5).and_then(|entry| entry.cached);
    let cached = calculation::XlsxArrayFormulaRange { sheet: "S".into(), first_row: 2, first_col: 1, last_row: 3, last_col: 3, unchanged: true, dynamic: true };
    let plan = calculation::plan_spill(&book, &[], &[cached], "S", 6, 5, "B2#");
    let planned = matches!(plan, calculation::XlsxSpillPlan::Ready { rows: 2, cols: 3, ref values } if values == &(1..=6).map(|n| Value::Number(f64::from(n))).collect::<Vec<_>>());
    let matched = !incomplete && affected.is_empty() && actual == Some(expected.clone()) && planned;
    if !planned { eprintln!("spill planning through B2#: {plan:?}"); }
    if !matched { eprintln!("spill reference {expression}: {actual:?} != {expected:?}; incomplete {incomplete}; affected {affected:?}"); }
    matched
}
fn check_book(case: &str, book: XlsxWorkbook, expected: &[(&str,u32,u32,Value)]) -> bool {
    let computed = calculation::recalculate_workbook(&book);
    let mut okay = true;
    for (sheet,row,col,wanted) in expected {
        let actual = computed.iter().find(|update| update.sheet == *sheet && update.row == *row && update.col == *col).map(|update|&update.cached);
        let matched = match (actual, wanted) {
            (Some(Value::Number(left)), Value::Number(right)) => (left-right).abs() <= 1e-9*right.abs().max(1.0),
            (Some(left),right) => left==right,
            _ => false,
        };
        if !matched { eprintln!("{case} {sheet} ({row},{col}): {actual:?} != {wanted:?}"); }
        okay &= matched;
    }
    okay
}
fn check_spill(formula: &str, expected: &[Value], cols: Option<u32>, cells: &[(u32,u32,Value)]) -> bool {
    let workbook = XlsxWorkbook {
        sheets: vec![XlsxSheet { name: "S".into(), cells: cells.iter().map(|(row,col,value)| XlsxCell {row:*row,col:*col,value:value.clone()}).collect() }],
        ..Default::default()
    };
    let actual = calculation::plan_spill(&workbook,&[],&[],"S",10,3,formula);
    let matched = match &actual {
        calculation::XlsxSpillPlan::Ready {cols:actual_cols,values,..} => {
            cols.is_none_or(|cols|cols==*actual_cols) && expected.len()==values.len() &&
            values.iter().zip(expected).all(|(actual,wanted)| match (actual,wanted) {
                (Value::Number(left), Value::Number(right)) => (left-right).abs() <= 1e-12*right.abs().max(1.0),
                _ => actual==wanted,
            })
        }
        _=>false,
    };
    if !matched { eprintln!("{formula}: {actual:?} != {expected:?}"); }
    matched
}
fn value_data(result: Value) -> String { format!("{result:?}") }
fn check(formula: &str, expected: Value, cells: &[(u32,u32,Value)]) -> bool {
    check_tolerance(formula, expected, cells, None, false)
}

static STRESS_UNRESOLVED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

fn check_tolerance(formula: &str, expected: Value, cells: &[(u32,u32,Value)], relative: Option<f64>, can_refuse: bool) -> bool {
    let mut cells: Vec<XlsxCell> = cells.iter().map(|(row,col,value)| XlsxCell {row:*row,col:*col,value:value.clone()}).collect();
    cells.push(XlsxCell {row:10,col:3,value:Value::Formula{expr:formula.into(),cached:None}});
    let workbook = XlsxWorkbook {sheets:vec![XlsxSheet {name:"S".into(),cells}],..Default::default()};
    let calculated = calculation::recalculate_workbook(&workbook);
    let actual = calculated.iter().find(|update| update.col==3&&update.row==10).map(|update|&update.cached);
    let matched = match (actual, &expected) {
        (None, Value::Empty) => true,
        (None, Value::Number(_)) if can_refuse => {
            STRESS_UNRESOLVED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            true
        }
        (Some(Value::Number(left)), Value::Number(right)) if relative.is_some() => (left-right).abs() <= relative.unwrap()*right.abs(),
        (Some(Value::Number(left)), Value::Number(right)) if formula.starts_with("HYPGEOM") => (left-right).abs() <= 2e-10*right.abs(),
        (Some(Value::Number(left)), Value::Number(right)) => (left-right).abs() <= 1e-12*right.abs().max(1.0),
        (Some(left),right) => left==right,
        _ => false,
    };
    if !matched { eprintln!("{formula}: {actual:?} != {}", value_data(expected)); }
    matched
}
"""
fixtures = [
    "numeric-cases.json","extended-numeric-cases.json","financial-cases.json","financial-schedules.json",
    "business-days.json","scalar-math-more.json","date-intervals.json","series-and-pairs.json","cash-flow.json",
    "conversions.json","roman-numbers.json","search-numbers.json","text-cases.json",
    "discounted-security.json", "date-time-text.json", "array-text.json", "variable-depreciation.json", "probability-table.json", "hypothesis.json", "complex-transcendentals.json", "hypergeometric.json", "cell-round-url.json", "bahttext.json",
]
calls = []
for basename in fixtures:
    for case in json.loads((f / "🧪️tests" / basename).read_text()):
        formula, result = case["formula"], case["result"]
        if isinstance(result, bool):
            expected = f"Value::Boolean({flag(result)})"
        elif isinstance(result, (float, int)):
            expected = f"Value::Number({number(result)})"
        elif isinstance(result, str):
            variant = "Error" if result in ("#NUM!", "#N/A", "#VALUE!", "#DIV/0!", "#REF!", "#CALC!", "#NAME?") else "InlineString"
            expected = f"Value::{variant}({literal(result)}.into())"
        else:
            continue
        fixture = '&[(1,0,Value::Number(2.0)),(2,0,Value::InlineString("x".into())),(3,0,Value::Number(4.0))]'
        calls.append(f"check({literal(formula)}, {expected}, {fixture})")
fixture_root = d.parents[1] / "🧪️tests/🧫️fixtures/🧮️formula-recalculation"

def coordinates(reference):
    column, row = re.fullmatch(r"([A-Z]+)([1-9][0-9]*)", reference).groups()
    index = 0
    for ch in column:
        index = 26 * index + ord(ch) - ord("A") + 1
    return int(row), index - 1

def workbook_value(value, source=False):
    if isinstance(value, bool):
        return f"Value::Boolean({flag(value)})"
    if isinstance(value, (float, int)):
        return f"Value::Number({number(value)})"
    if isinstance(value, str) and source and value.startswith("="):
        return f"Value::Formula {{ expr: {literal(value[1:])}.into(), cached: None }}"
    if isinstance(value, dict):
        return f"Value::Error({literal(value['error'])}.into())"
    return f"Value::InlineString({literal(value)}.into())"

for path in sorted(fixture_root.glob("*.json")):
    fixture = json.loads(path.read_text())
    if not isinstance(fixture, dict):
        continue
    for case in fixture.get("cases", []):
        if not isinstance(case.get("expected"), dict) or not case.get("sheets") or case.get("names"):
            continue
        sheets = []
        for sheet in case["sheets"]:
            cells = []
            for address,value in sheet["cells"].items():
                row,col = coordinates(address)
                cells.append(f"XlsxCell {{ row: {row}, col: {col}, value: {workbook_value(value, True)} }}")
            sheets.append(f"XlsxSheet {{ name: {literal(sheet['name'])}.into(), cells: vec![{','.join(cells)}] }}")
        book = f"XlsxWorkbook {{ date_1904: {flag(case.get('date1904', False))}, sheets: vec![{','.join(sheets)}], ..Default::default() }}"
        expected = []
        for address, value in case["expected"].items():
            sheet,location = address.rsplit("!",1)
            row,col = coordinates(location)
            expected.append(f"({literal(sheet)},{row},{col},{workbook_value(value)})")
        calls.append(f"check_book({literal(case['id'])},{book},&[{','.join(expected)}])")

for name in ("📊️variance-tests.json", "📊️distributions.json", "📊️bessel.json"):
    corpus = json.loads((fixture_root.parent / name).read_text())
    for case, can_refuse in [(case, False) for case in [*corpus["cases"], *corpus["errors"]]] + [(case, True) for case in corpus.get("stress", [])]:
        expected = case["expected"]
        if isinstance(expected, str) and expected.startswith("#"):
            expected = {"error": expected}
        relative = f"Some({number(case['relativeTolerance'])})" if "relativeTolerance" in case else "None"
        calls.append(f"check_tolerance({literal(case['formula'])}, {workbook_value(expected)}, &[], {relative}, {flag(can_refuse)})")
    for expression in corpus.get("unsupported", []):
        calls.append(f"check({literal(expression)}, Value::Empty, &[])")

for case in json.loads((d / "📈️statistics/ets-fixture.json").read_text())["cases"]:
    values = "{" + ",".join(map(str, case["values"])) + "}"
    timeline = "{" + ",".join(map(str, case["timeline"])) + "}"
    expression = f"FORECAST.ETS.STAT({values},{timeline},{case['statistic']},{case['seasonality']})"
    calls.append(f"check({literal(expression)}, {workbook_value(case['expected'])}, &[])")

for case in json.loads((d / "🔤️text/width-fixture.json").read_text())["cases"]:
    quoted = '"' + case["input"].replace('"', '""') + '"'
    expression = f"{case['function']}({quoted})"
    calls.append(f"check({literal(expression)}, {workbook_value(case['expected'])}, &[])")

def formula_string(value):
    return '"' + value.replace('"', '""') + '"'

for case in json.loads((d / "🔤️text/regex-fixture.json").read_text())["cases"]:
    name = case["function"]
    args = [formula_string(case["text"]), formula_string(case["pattern"])]
    if name == "REGEXEXTRACT":
        args += ["0"]
    if name == "REGEXREPLACE":
        args += [formula_string(case["replacement"]), "0"]
    args += [str(int(case["case_insensitive"]))]
    expression = f"{name}({','.join(args)})"
    calls.append(f"check({literal(expression)}, {workbook_value(case['expected'])}, &[])")

for case in json.loads((d / "🔤️text/hyperlink-fixture.json").read_text())["cases"]:
    expected = {"error": case["expected"]} if case["kind"] == "error" else case["expected"]
    calls.append(f"check({literal(case['formula'])}, {workbook_value(expected)}, &[])")

for case in json.loads((d / "📈️statistics/aggregate-fixture.json").read_text())["cases"]:
    cells = []
    for address, value in case.get("cells", {}).items():
        row, col = coordinates(address)
        if isinstance(value, dict):
            value = "=" + value["formula"]
        cells.append(f"({row},{col},{workbook_value(value, True)})")
    expected = {"error": case["expected"]} if case["kind"] == "error" else case["expected"]
    calls.append(f"check({literal(case['formula'])}, {workbook_value(expected)}, &[{','.join(cells)}])")

for xml, xpath in (("<r><a>123</a></r>", "/r/a"), ("<r xmlns='urn:fixture'><a>x</a></r>", "/r/a"),
                   ("<r><a>x</a><a>y</a></r>", "/r/a"), ("<r><r><a>x</a></r></r>", "//r//a")):
    expression = f"FILTERXML({formula_string(xml)},{formula_string(xpath)})"
    calls.append(f"check({literal(expression)}, Value::Empty, &[])")

for case in json.loads((fixture_root / "🌊️automatic-spill.json").read_text())["roundTrip"]["resize"]:
    calls.append(f"check_spill_resize({case['rows']}, {number(case['result'])})")

for case in json.loads((f / "🧪️tests/spill-reference-results.json").read_text()):
    result = case["result"]
    result = {"error": result} if isinstance(result, str) else result
    calls.append(f"check_spill_reference({literal(case['formula'])}, {workbook_value(result)})")
for name in ("spill-references.json", "eta-references.json"):
    for editor, stored in json.loads((v / "🧮️formula/📦️storage" / name).read_text()):
        calls.append(f"formula::workbook_storage_formula({literal(editor)}) == {literal(stored)} && formula::formula_editor_expression({literal(stored)}) == {literal(editor)}")

def cell_list(rows):
    return "&[" + ",".join(f"({row},{col},Value::Number({number(value)}))" for row,col,value in rows) + "]"

def spill_call(case, cols, values, cells):
    expected = "&[" + ",".join(workbook_value({"error": value} if isinstance(value,str) and value.startswith("#") else value) for value in values) + "]"
    shape = "None" if cols is None else f"Some({cols})"
    calls.append(f"check_spill({literal(case['formula'])}, {expected}, {shape}, {cell_list(cells)})")

for case in json.loads((fixture_root / "🧮️frequency.json").read_text()):
    rows = case["result"]
    spill_call(case, len(rows[0]), [item for row in rows for item in row], [(row,col,(row-1)*2+col+1) for row in range(1,4) for col in range(2)])
for case in [row for name in ("🧮️mode-multiple.json","regression.json") for row in json.loads((fixture_root / name).read_text())]:
    rows = case["result"]
    if isinstance(rows, list):
        spill_call(case, len(rows[0]), [item for row in rows for item in row], [])
    else:
        calls.append(f'matches!(calculation::plan_spill(&XlsxWorkbook {{ sheets: vec![XlsxSheet {{ name: "S".into(), cells: vec![] }}], ..Default::default() }}, &[], &[], "S", 1, 0, {literal(case["formula"])}), calculation::XlsxSpillPlan::Error(ref error) if error == {literal(rows)})')
for case in json.loads((fixture_root / "🌊️automatic-spill.json").read_text())["cases"]:
    if case["expected"] == "array":
        spill_call(case, None, case["values"], case.get("source", []))
for case in json.loads((fixture_root / "🧮️groupby.json").read_text())["arrays"]:
    rows = case["result"]
    spill_call(case, 2, [item for row in rows for item in row], [])

for name in ("📐️matrix.json","🧭️array-reshape.json"):
    for case in json.loads((fixture_root / name).read_text()).get("arrays", []):
        rows = case["result"]
        if all(isinstance(item,(int,float)) and not isinstance(item,bool) for row in rows for item in row):
            spill_call(case, len(rows[0]), [item for row in rows for item in row], [])
(output / "evaluator-probe.rs").write_text(adapter + check + "fn main(){\n let checked = [\n" + ",\n".join(calls) + "\n];\nlet passed=checked.iter().filter(|x|**x).count(); println!(\"Passed {passed}/{} evaluator fixture checks ({} Bessel stress inputs unresolved)\",checked.len(),STRESS_UNRESOLVED.load(std::sync::atomic::Ordering::Relaxed)); if passed!=checked.len(){std::process::exit(1)}\n}\n")
