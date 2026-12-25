exec(open("apply.py", encoding="utf-8").read())
T = X + "🖼️drawings/🧪️tests/"
put(T + "🧫️fixtures/📍️placement.json", """{
  "cases": [
    { "name": "beside the data, not beside the selection", "cells": ["A1", "B1", "C1", "D1", "A3", "D3"], "selection": "A1:C3", "row": 0, "column": 5 },
    { "name": "at the first row of the selection", "cells": ["A4", "B8"], "selection": "A4:B8", "row": 3, "column": 3 },
    { "name": "beside a selection that reaches past the data", "cells": ["A1", "B2"], "selection": "A1:E5", "row": 0, "column": 6 },
    { "name": "below data too wide for the window", "cells": ["A1", "P1", "A9"], "selection": "B2:C9", "row": 10, "column": 1 },
    { "name": "without a selection", "cells": ["A1", "C4"], "selection": null, "row": 0, "column": 4 }
  ]
}
""")
put(T + "🧵️placement.py", '''"""📍️ Checks the placement cases against openpyxl: the cells the chart goes beside are the used range openpyxl reports."""
import json, pathlib
import openpyxl
from openpyxl.utils import range_boundaries

CHART_COLUMNS, SEEN_COLUMNS = 8, 18
cases = json.loads((pathlib.Path(__file__).parent / "🧫️fixtures" / "📍️placement.json").read_text(encoding="utf-8"))["cases"]
for case in cases:
    sheet = openpyxl.Workbook().active
    for address in case["cells"]:
        sheet[address] = 1
    left, top, right, bottom = range_boundaries(case["selection"]) if case["selection"] else (1, 1, 0, 0)
    last_row, last_column = max(sheet.max_row, bottom), max(sheet.max_column, right)
    beside = last_column + 1
    row, column = (top - 1, beside) if beside + CHART_COLUMNS <= SEEN_COLUMNS else (last_row + 1, left - 1)
    assert (row, column) == (case["row"], case["column"]), (case["name"], row, column)
    assert all(not (c >= column and r >= row) for r, c in ((sheet[a].row - 1, sheet[a].column - 1) for a in case["cells"])), case["name"]
print(f"{len(cases)} cases ok")
''')
edit(T + "🦀️.rs", """/// 🎯️ Law: an inserted chart is the chosen object of the panel, which offers its title.
#[test]""", """/// 📍️ Law: a new chart goes beside or below the filled cells, never over them, in the size spreadsheet programs give it.
#[test]
fn a_new_chart_goes_beside_or_below_the_filled_cells() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/📍️placement.json")).unwrap();
    for case in cases["cases"].as_array().unwrap() {
        let filled = case["cells"].as_array().unwrap().iter()
            .map(|cell| parse_area(cell.as_str().unwrap()).unwrap())
            .map(|area| (i64::from(area.top) - 1, i64::from(area.left)))
            .reduce(|held, next| (held.0.max(next.0), held.1.max(next.1)));
        let corner = super::chart_corner(filled, case["selection"].as_str().and_then(parse_area));
        assert_eq!(corner, (case["row"].as_i64().unwrap(), case["column"].as_i64().unwrap()), "{}", case["name"]);
    }
    let snapshot = workbook();
    let pointer = Pointer { sheet: sheet_id(&snapshot), selection: parse_area("A1:B4") };
    let outcome = perform(&snapshot, Arguments { action: super::INSERT_CHART, window_id: "grid", name: "column", value: "" }, &pointer, None, Locale::En).unwrap();
    let XlsxMutation::SetSheetDrawing(change) = &outcome.mutations[0] else { panic!("a drawing change") };
    let anchor = change.anchor.as_ref().expect("placed");
    assert_eq!((anchor.mode.as_str(), anchor.width, anchor.height), ("oneCell", 480 * 9_525, 288 * 9_525));
}

/// 🎯️ Law: an inserted chart is the chosen object of the panel, which offers its title.
#[test]""")
