"""🧪 Exercise actual metered sheet-ID parsing and an independent XML Schema oracle."""

import json
import pathlib
import re
import struct
import subprocess
import sys
import tempfile

from lxml import etree

ticket = pathlib.Path(__file__).parent
owner = pathlib.Path(sys.argv[1]).resolve()
cases = json.loads((owner / "sheet-id-cases.json").read_text())
schema = etree.XMLSchema(etree.fromstring(b"""
<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema">
  <xs:element name="sheet">
    <xs:complexType><xs:attribute name="sheetId" type="xs:unsignedLong" use="required"/></xs:complexType>
  </xs:element>
</xs:schema>
"""))
for case in cases:
    field = case["lexeme"]
    valid = schema.validate(etree.Element("sheet", sheetId=field))
    valid = valid and re.fullmatch(r"\+?[0-9]+", field) is not None
    if valid:
        value = struct.unpack(">Q", struct.pack(">Q", int(field)))[0]
    else:
        value = None
    assert (str(value) if value is not None else None) == case["id"], (case, schema.error_log)

source = r"""
#[path = "sheet-id.rs"]
mod sheet_id;

use std::io::{self, BufRead};
use sheet_id::{parse_sheet_id, SheetIdCursor, SheetIdStatus};

fn main() {
    for line in io::stdin().lock().lines() {
        let line = line.unwrap();
        let (want, field) = line.split_once('\t').unwrap();
        let expected = want.parse::<u64>().ok();
        assert_eq!(parse_sheet_id(field).ok(), expected);
        assert_eq!(field.parse::<u64>().ok(), expected);
        let status = expected.map_or(SheetIdStatus::Invalid, SheetIdStatus::Value);
        for maximum in [1, 2, 7, 64] {
            let mut cursor = SheetIdCursor::default();
            assert_eq!(cursor.advance(field, 0), (0, SheetIdStatus::Pending));
            let (work, actual) = (0..4096).find_map(|_| {
                let (work, state) = cursor.advance(field, maximum);
                assert!(work <= maximum);
                (state != SheetIdStatus::Pending).then_some((work, state))
            }).expect("stream terminates");
            assert!(work <= maximum);
            assert_eq!(actual, status, "{field:?}");
            assert_eq!(cursor.advance(field, maximum), (0, status));
        }
    }
}
"""
rustc = subprocess.check_output(["rustup", "which", "rustc"], text=True).strip()
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as scratch:
    path = pathlib.Path(scratch) / "probe.rs"
    path.write_text(source.replace('"sheet-id.rs"', json.dumps(str(owner / "sheet-id.rs"), ensure_ascii=False)))
    binary = path.parent / "probe"
    subprocess.run([rustc, "--edition=2021", str(path), "-o", str(binary)], check=True)
    data = "\n".join(f"{case['id'] or '-'}\t{case['lexeme']}" for case in cases) + "\n"
    subprocess.run([str(binary)], input=data, text=True, check=True)
print(f"Actual metered Rust parser, unsigned parsing and lxml XML Schema matched {len(cases) * 4} cases")
