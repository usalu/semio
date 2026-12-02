"""🔡 Compare product Xstring encodings of adjacent fragments using Calamine."""

import json
from math import isqrt
from pathlib import Path
import subprocess
import sys
from xml.etree import ElementTree
from xml.sax.saxutils import escape
from zipfile import ZipFile


ROOT = Path(__file__).resolve().parent / "🗑️generated"
SOURCE = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🗣️vocabulary/🔤️escaped-text/🦀️.rs").resolve()
sys.path.insert(0, str(ROOT / "calamine"))
from python_calamine import CalamineWorkbook


HARNESS = r'''
use codec::{decode_cell_text, encode_cell_text};
const FRAGMENTS: &[&str] = &[
    "", "_x", "x0041_", "0041", "_", "_x0041", "_x0041_", "_x005F_",
    "_xD83D_", "_xDE42_", "_x1100_", "_x0066_", "中文🙂", "\r", "\n",
    "\t", "\0", "\u{8}", "\u{B}", "\u{1f}", "\u{fffe}", "\u{ffff}", "<&>",
];

fn hex(text: &str) -> String {
    text.as_bytes().iter().map(|byte| format!("{byte:02x}")).collect()
}

fn main() {
    for left in FRAGMENTS {
        for middle in FRAGMENTS {
            for right in FRAGMENTS {
                let expected = format!("Q{left}{middle}{right}Z");
                assert_eq!(decode_cell_text(&encode_cell_text(&expected)), expected);
            }
            let expected = format!("Q{left}{middle}Z");
            let encoded = encode_cell_text(&expected);
            println!("{}\t{}", hex(&expected), hex(&encoded));
        }
    }
}
'''


def product_encodings():
    """🧪 Compile the exact source and exercise the product codec on the fragment cross product."""
    harness = ROOT / "xlsx-codec-composition.rs"
    executable = ROOT / ("xlsx-codec-composition.exe" if sys.platform == "win32" else "xlsx-codec-composition")
    harness.write_text(f"#[path = {json.dumps(str(SOURCE), ensure_ascii=False)}]\nmod codec;\n{HARNESS}", encoding="utf-8")
    subprocess.run(["rustc", "--crate-name", "xlsx_codec_composition", "--edition=2021", str(harness), "-o", str(executable)], check=True)
    lines = subprocess.check_output([str(executable)], text=True).splitlines()
    return [tuple(bytes.fromhex(value).decode() for value in line.split("\t")) for line in lines]


def check(profile, pairs):
    """📗 Independently import the product's exact encoded cells and compare all logical values."""
    baseline = ROOT / f"schema-{profile}-escaped-text.xlsx"
    output = ROOT / f"schema-{profile}-codec-composition.xlsx"
    part = "xl/worksheets/sheet1.xml"
    with ZipFile(baseline) as source, ZipFile(output, "w") as saved:
        namespace = ElementTree.fromstring(source.read(part)).tag[1:].split("}", 1)[0]
        rows = [f'<row r="{row}"><c r="A{row}" t="inlineStr"><is><t>{escape(encoded)}</t></is></c></row>' for row, (_, encoded) in enumerate(pairs, 1)]
        worksheet = f'<worksheet xmlns="{namespace}"><sheetData>{"".join(rows)}</sheetData></worksheet>'.encode()
        for entry in source.infolist():
            saved.writestr(entry, worksheet if entry.filename == part else source.read(entry))
    workbook = CalamineWorkbook.from_path(str(output))
    cells = workbook.get_sheet_by_index(0).to_python()
    assert len(cells) == len(pairs)
    undecoded_noncharacters = 0
    differences = []
    for row, (cell, (expected, encoded)) in enumerate(zip(cells, pairs, strict=True), 1):
        if cell == [expected]:
            continue
        if "\ufffe" in expected or "\uffff" in expected:
            undecoded_noncharacters += 1
        else:
            differences.append((row, expected, encoded, cell))
    print(f"{profile}: Calamine matched {len(cells) - undecoded_noncharacters - len(differences)}/{len(cells)} exact; {undecoded_noncharacters} noncharacter escape differences")
    assert not differences, (profile, differences[:10])


if __name__ == "__main__":
    encodings = product_encodings()
    print(f"Rust verified {isqrt(len(encodings)) ** 3} three-fragment round trips")
    for conformance in ("strict", "transitional"):
        check(conformance, encodings)
