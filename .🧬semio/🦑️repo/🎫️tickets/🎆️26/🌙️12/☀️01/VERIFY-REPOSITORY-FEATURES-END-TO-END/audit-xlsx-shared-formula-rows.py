"""📋 Verify live XLSX shared-formula translation against the registered oracle fixture."""

import argparse
import json
import os
from pathlib import Path
import re
import subprocess


ROOT = Path(__file__).resolve().parent
BASE = Path.cwd() / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base"
VOCABULARY = BASE / "🧬️schema/🗣️vocabulary/🦀️.rs"
TRANSLATION = BASE / "🧬️schema/🧮️calculation/📋️shared-formula/🦀️.rs"
UNIT_TEST = TRANSLATION.parent / "🧪️tests/🔬️unit/🦀️.rs"
CLIPBOARD = BASE / "✏️editor/📋️clipboard"
FIXTURE = BASE / "🧪️tests/🧫️fixtures/📋️shared-formulas/🔣️.json"

HARNESS = r'''
use std::io::{BufRead, stdin};
fn main() {
    references_pushed_off_the_grid_become_ref_errors();
    for case in stdin().lock().lines() {
        let case = case.unwrap();
        let fields: Vec<&str> = case.split('\t').collect();
        let actual = translate_formula(fields[0], fields[1].parse().unwrap(), fields[2].parse().unwrap());
        println!("{actual}");
    }
}
'''


def coordinates(cell):
    """🔢 Resolve an A1 fixture address to row and column ordinals."""
    letters, row = re.fullmatch(r"([A-Z]+)(\d+)", cell).groups()
    column = 0
    for letter in letters:
        column = column * 26 + ord(letter) - ord("A") + 1
    return int(row), column


def main():
    """🧪 Compile and compare the production translator for all declared cases."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--clipboard", action="store_true")
    args = parser.parse_args()
    vocab = VOCABULARY.read_text(encoding="utf-8")
    declarations = re.findall(r"^pub const XLSX_MAX_(?:ROW|COLUMN): .+;$", vocab, re.MULTILINE)
    functions = [re.search(rf"^pub fn {name}\b.*?^\}}", vocab, re.MULTILINE | re.DOTALL).group() for name in ("column_index", "column_letter")]
    limits = re.search(r"^fn references_pushed_off_the_grid_become_ref_errors\b.*?^}", UNIT_TEST.read_text(encoding="utf-8"), re.MULTILINE | re.DOTALL).group()
    clipboard = ""
    if args.clipboard:
        source = (CLIPBOARD / "🦀️.rs").read_text(encoding="utf-8")
        clipboard = source[source.index("pub mod shift"):source.index("/// 🕹️ The framework interaction domain")]
        clipboard += "\nuse shift::shift_formula as paste_formula;\n"
    generated = ROOT / "🗑️generated"
    source = generated / "xlsx-shared-formula-rows.rs"
    binary = generated / ("xlsx-shared-formula-rows.exe" if os.name == "nt" else "xlsx-shared-formula-rows")
    source.write_text(
        '#![allow(dead_code, unused_imports)]\n'
        'extern crate self as semio_s_artifact_stdio_xlsx_base_model;\n'
        'extern crate self as semio_s_artifact_stdio_xlsx_base_mutations;\n' 
        'mod standards { pub mod v_ecma_376 { pub mod subsets { pub mod base { pub mod schema { pub mod vocabulary {\n'
        + "\n".join(declarations + functions)
        + "\n} pub mod shared_formula { pub use crate::shared_formula::translate_formula; } pub mod mutations { pub mod cell_address { pub use super::super::vocabulary::{XLSX_MAX_ROW, XLSX_MAX_COLUMN}; } }"
        + "\n} } } } }\n"
        + "use shared_formula::translate_formula;\n"
        + clipboard
        + f'#[path = {json.dumps(str(TRANSLATION), ensure_ascii=False)}] mod shared_formula;\n'
        + limits + (HARNESS.replace("let actual = translate_formula", "let actual = paste_formula") if args.clipboard else HARNESS),
        encoding="utf-8",
    )
    if args.clipboard:
        fixture = json.loads((CLIPBOARD / "🧪️tests/🧫️fixtures/🔣️.json").read_text(encoding="utf-8"))
        cases = [{**case, "master": case["formula"][1:], "expected": case["expected"][1:]} for case in fixture["shift"] + fixture["shiftOffGrid"]]
    else:
        cases = json.loads(FIXTURE.read_text(encoding="utf-8"))["translations"]
    inputs = []
    for case in cases:
        if "rows" in case:
            inputs.append(f'{case["master"]}\t{case["rows"]}\t{case["columns"]}')
            continue
        row, column = coordinates(case["from"])
        target_row, target_column = coordinates(case["to"])
        inputs.append(f'{case["master"]}\t{target_row - row}\t{target_column - column}')
    subprocess.run(["rustc", "--crate-name", "xlsx_shared_formula_rows", "--edition=2021", str(source), "-o", str(binary)], check=True)
    actual = subprocess.run([str(binary)], input="\n".join(inputs), capture_output=True, encoding="utf-8", check=True).stdout.splitlines()
    assert len(actual) == len(cases)
    mismatches = [(case["master"], case["expected"], result) for case, result in zip(cases, actual) if result != case["expected"]]
    for formula, expected, result in mismatches:
        print(f"{formula}: expected {expected}, got {result}")
    assert not mismatches, f"{len(mismatches)} translation mismatches"
    print(f"{len(cases)} shared-formula oracle cases and the registered grid limits passed")


if __name__ == "__main__":
    main()
