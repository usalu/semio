"""🧪 Verify complete removal of worksheet-qualified names in workbook formulas."""

from io import BytesIO
import json
from pathlib import Path
import subprocess
import sys
import tempfile

ARTIFACT = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base")
FIXTURE = ARTIFACT / "🧪️tests/🧫️fixtures/📋️shared-formulas/🔣️.json"
SOURCE = ARTIFACT / "🧬️schema/🧮️calculation/📋️shared-formula/🦀️.rs"
GENERATED = Path(__file__).resolve().parent / "🗑️generated"
sys.path.insert(0, str(GENERATED / "openpyxl"))
from openpyxl import Workbook, load_workbook
from openpyxl.formula.tokenizer import Tokenizer
from openpyxl.workbook.defined_name import DefinedName

def oracle(cases):
    workbook = Workbook()
    for row, case in enumerate(cases, 1):
        name = case["from"].lower()
        prefixes = (name + "!", "'" + name.replace("'", "''") + "'!")
        tokens = Tokenizer("=" + case["formula"]).items
        result = "".join("#REF!" if token.type == "OPERAND" and token.subtype == "RANGE"
                         and token.value.lower().startswith(prefixes) else token.value
                         for token in tokens)
        assert result == case["expected"], (case["formula"], result)
        workbook.active.cell(row, 1, "=" + result)
    buffer = BytesIO()
    workbook.save(buffer)
    reopened = load_workbook(BytesIO(buffer.getvalue()), data_only=False)
    assert [row[0].value for row in reopened.active.iter_rows()] == ["=" + case["expected"] for case in cases]

def span_oracle(cases):
    workbook = Workbook()
    for row, case in enumerate(cases, 1):
        output = []
        order = case["sheets"]
        removed = case["removed"]
        for token in Tokenizer("=" + case["formula"]).items:
            value = token.value
            qualifier, sep, reference = value.partition("!")
            endpoints = qualifier.strip("'").split(":")
            if token.subtype == "RANGE" and sep and len(endpoints) == 2 and removed in endpoints and "[" not in qualifier:
                positions = [order.index(name) for name in endpoints]
                low, high = sorted(positions)
                survivors = [name for name in order[low:high + 1] if name != removed]
                if not survivors:
                    value = "#REF!"
                else:
                    if positions[0] > positions[1]:
                        survivors.reverse()
                    ends = survivors[:1] if len(survivors) == 1 else [survivors[0], survivors[-1]]
                    prefix = ":".join(ends).replace("'", "''")
                    if any(not name.replace("_", "").isalnum() for name in ends):
                        prefix = "'" + prefix + "'"
                    value = prefix + "!" + reference
            elif token.subtype == "RANGE" and sep and qualifier.strip("'") == removed:
                value = "#REF!"
            output.append(value)
        actual = "".join(output)
        assert actual == case["expected"], (case["formula"], actual)
        workbook.active.cell(row, 1, "=" + actual)
    buffer = BytesIO()
    workbook.save(buffer)
    reopened = load_workbook(BytesIO(buffer.getvalue()), data_only=False)
    assert [row[0].value for row in reopened.active.iter_rows()] == ["=" + case["expected"] for case in cases]

def workbook_oracle(case, fixture):
    workbook = Workbook()
    old = workbook.active
    old.title = fixture["inputName"]
    old["A1"] = fixture["inputValue"]
    result = workbook.create_sheet(fixture["remainingName"])
    result["A1"] = "=" + case["formula"]
    name = fixture["localName"]
    old.defined_names.add(DefinedName(name, attr_text=f"{old.title}!$A$1"))
    workbook.defined_names.add(DefinedName(name, attr_text=str(fixture["globalValue"])))
    assert fixture["cachedBefore"] == fixture["inputValue"] + fixture["globalValue"]

    before = BytesIO()
    workbook.save(before)
    reopened = load_workbook(BytesIO(before.getvalue()))
    old = reopened[fixture["inputName"]]
    result = reopened[fixture["remainingName"]]
    assert old.defined_names[name].attr_text == f"{old.title}!$A$1"
    assert result["A1"].value == "=" + case["formula"]
    reopened.remove(old)
    result["A1"] = "=" + case["expected"]
    after = BytesIO()
    reopened.save(after)
    reopened = load_workbook(BytesIO(after.getvalue()))
    assert reopened.sheetnames == [fixture["remainingName"]]
    assert reopened.defined_names[name].attr_text == str(fixture["globalValue"])
    assert reopened.active["A1"].value == "=" + case["expected"]

def excerpt(path):
    source = path.read_text(encoding="utf-8")
    return source[source.index("fn quoted_end("):source.index("struct Part {")]

def rust_text(value):
    return json.dumps(value, ensure_ascii=False)

def native(cases):
    common = """
const XLSX_MAX_COLUMN:u32=16383; const XLSX_MAX_ROW:u32=1048576;
fn column_index(value:&str)->Option<u32>{
    let mut result=0u32;
    for c in value.bytes(){if !c.is_ascii_alphabetic(){return None}
        result=result.checked_mul(26)?.checked_add(u32::from(c.to_ascii_uppercase()-b'A'+1))?;
    }
    result.checked_sub(1)
}
"""
    expressions = ",\n".join(
        f"({rust_text(c['formula'])},{rust_text(c.get('from', c.get('removed')))},{rust_text(c['expected'])},"
        f"&[{','.join(map(rust_text, c.get('sheets', [])))}])" for c in cases
    )
    baseline = GENERATED / "named-sheet-removal-before.rs"
    source = ("mod baseline {" + common + excerpt(baseline) + "}\n"
              + "mod current {" + common + excerpt(SOURCE) + "}\n"
              + "fn main(){\nlet mut differences=0;\nlet cases: &[(&str,&str,&str,&[&str])]=&[" + expressions + "];\nfor &(formula, sheet, expected, order) in cases {\n"
              + "    if baseline::rewrite_sheet_references(formula,sheet,None)!=expected{differences+=1;}\n"
              + '    assert_eq!(current::rewrite_sheet_references(formula,sheet,None,order),expected,"{formula}");\n'
              + '}\nassert!(differences>0);\nprintln!("Baseline failed {differences} fixture cases");\n}\n')
    with tempfile.TemporaryDirectory(prefix="named-", dir=GENERATED) as directory:
        path = Path(directory) / "law.rs"
        path.write_text(source, encoding="utf-8")
        binary = Path(directory) / "law.exe"
        subprocess.run(["repo", "tools", "exec", "--light", "rustc", "--", "--edition=2021", "-Awarnings",
                        str(path), "-o", str(binary)], check=True)
        subprocess.run([str(binary)], check=True)

if __name__ == "__main__":
    fixture = json.loads(FIXTURE.read_text(encoding="utf-8"))
    cases = fixture["sheetScopedRemovals"]
    oracle(cases)
    workbook = fixture["sheetScopedRemovalWorkbook"]
    workbook_oracle(cases[workbook["formulaCase"]], workbook)
    span_cases = fixture["sheetSpanRemovals"]
    span_oracle(span_cases)
    print(f"OpenPyXL tokenization and saved workbook: {len(cases) + len(span_cases)} cases passed", flush=True)
    if sys.argv[1:] != ["--reference-only"]:
        native(cases + span_cases)
        print(f"Current production Rust rewrite: {len(cases) + len(span_cases)} cases passed")
