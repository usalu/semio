import csv
from pathlib import Path
import re
import sqlite3
import subprocess
import sys

base = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base")
fixture = base / "🧬️schema/💡️inferences/🧭️cell-address/🪟️sheet-pane/top-left-fixture.tsv"
vocabulary = base / "🧬️schema/🗣️vocabulary"
source = (vocabulary / "🦀️.rs").read_text()
start = source.index("pub const XLSX_MAX_ROW:")
end = source.index("/// 🧩️ Carries the logical coordinate", start)
namespaces = "\n".join(line for line in source.splitlines() if re.match(r"pub const SML_NS(?:_STRICT)?:", line))
with fixture.open() as stream:
    cases = list(csv.reader(stream, delimiter="\t"))
with sqlite3.connect(":memory:") as db:
    for address, expected_row, expected_col in cases:
        match = re.fullmatch(r"([A-Za-z]+)([0-9]+)", address)
        actual = None
        if match:
            letters, digits = match.groups()
            column, = db.execute(
                "with recursive label(letters, n) as (select upper(?), 0 union all select substr(letters, 2), 26*n + unicode(substr(letters,1,1)) - 64 from label where length(letters)>0) select n from label where length(letters)=0",
                (letters,),
            ).fetchone()
            row = int(digits)
            if 2 <= row <= 1048576 and 2 <= column <= 16384:
                actual = (row - 1, column - 1)
        assert actual == (None if expected_row == "-" else (int(expected_row), int(expected_col))), (address, actual)
generated = Path(sys.argv[1])
harness = generated / "frozen-worksheet.rs"
binary = harness.with_suffix("")
quoted = lambda value: '"' + str(value) + '"'
harness.write_text(r'''
extern crate self as semio_s_artifact_stdio_xml;

pub mod schema {
    pub mod snapshot {
        pub struct XmlAttr { pub name: String, pub value: String }
        pub enum XmlNode {
            Element { name: String, attrs: Vec<XmlAttr>, children: Vec<XmlNode> },
            Text,
        }
    }
}
''' + namespaces + "\n" + source[start:end] + '\n#[path = ' + quoted((vocabulary / "🏷️qualified-names/🦀️.rs").resolve()) + ']\nmod qualified_names;\nuse qualified_names::*;\n#[path = ' + quoted((vocabulary / "🪟️worksheet-pane/🦀️.rs").resolve()) + ']\nmod pane;\n' + r'''
use schema::snapshot::{XmlAttr, XmlNode};
use pane::WorksheetPaneCursor;

fn element(name: &str, attrs: &[(&str, &str)], children: Vec<XmlNode>) -> XmlNode {
    XmlNode::Element {
        name: name.into(),
        attrs: attrs.iter().map(|(name, value)| XmlAttr { name: (*name).into(), value: (*value).into() }).collect(),
        children,
    }
}
fn worksheet(x: &str, y: &str, state: &str, address: Option<&str>) -> XmlNode {
    let mut attrs = vec![("state", state), ("xSplit", x), ("ySplit", y)];
    attrs.extend(address.map(|value| ("topLeftCell", value)));
    let pane = element("pane", &attrs, vec![]);
    let view = element("sheetView", &[("workbookViewId", "0")], vec![pane]);
    element("worksheet", &[("xmlns", SML_NS)], vec![element("sheetViews", &[], vec![view])])
}

fn main() {
    let cases = include_str!(''' + quoted(fixture.resolve()) + r''');
    for line in cases.lines() {
        let fields: Vec<_> = line.split('\t').collect();
        let root = worksheet("1", "1", "frozen", Some(fields[0]));
        let result = WorksheetPaneCursor::bounded_frozen_viewport(&root, [7;32], 0, 4096);
        if fields[1] == "-" {
            assert!(result.is_err(), "{line}");
        } else {
            let viewport = result.unwrap().unwrap();
            assert_eq!((viewport.row, viewport.column), (fields[1].parse().unwrap(), fields[2].parse().unwrap()), "{line}");
            assert_eq!((viewport.grid.rows, viewport.grid.columns), (1, 1));
        }
    }
    let root = worksheet("2.0", "3e0", "frozenSplit", None);
    let viewport = WorksheetPaneCursor::bounded_frozen_viewport(&root, [8;32], 0, 4096).unwrap().unwrap();
    assert_eq!((viewport.row, viewport.column), (3, 2));
    assert!(WorksheetPaneCursor::bounded_frozen_viewport(&root, [8;32], 0, 1).is_err());
    assert!(WorksheetPaneCursor::bounded_frozen_viewport(&root, [8;32], 1, 4096).unwrap().is_none());
    let split = worksheet("2", "3", "split", Some("C4"));
    assert!(WorksheetPaneCursor::bounded_frozen_viewport(&split, [8;32], 0, 4096).unwrap().is_none());
    for x in ["0.5", "-1", "16384", "NaN"] {
        let root = worksheet(x, "1", "frozen", None);
        assert!(WorksheetPaneCursor::bounded_frozen_viewport(&root, [8;32], 0, 4096).is_err(), "{x}");
    }
    let enormous = "1".repeat(4096);
    let root = worksheet(&enormous, "1", "frozen", None);
    assert!(WorksheetPaneCursor::bounded_frozen_viewport(&root, [8;32], 0, 4096).is_err());
}
''')
subprocess.run(["rustc", "--edition=2021", "--crate-name", "frozen_worksheet_cases", str(harness), "-o", str(binary)], check=True)
subprocess.run([str(binary)], check=True)
print(f"{len(cases)} frozen worksheet coordinates matched real Rust pane and SQLite; 9 budget/state checks passed")
