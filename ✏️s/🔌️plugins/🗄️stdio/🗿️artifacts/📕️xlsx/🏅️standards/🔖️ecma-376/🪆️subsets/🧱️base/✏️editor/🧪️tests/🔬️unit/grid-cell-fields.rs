//! 🧪️ Verifies the combined draft and presentation with the neutral worksheet fixture.

use super::{render_xlsx_cell_fields, Locale, SharedStringSource, XlsxCellValue};
use std::{borrow::Cow, cell::Cell};

struct CountingStrings<'a>(&'a str, Cell<usize>);

impl SharedStringSource for CountingStrings<'_> {
    fn text(&self, index: usize) -> Option<Cow<'_, str>> {
        self.1.set(self.1.get() + 1);
        (index == 0).then_some(Cow::Borrowed(self.0))
    }
}

#[test]
fn shared_literal_grid_fields_read_the_original_text_once() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🔢️number-format/📊️cell-presentation.json")).unwrap();
    let cases = fixture["cells"].as_array().unwrap().iter().filter(|case| case["kind"] == "shared");
    for case in cases {
        let input = case["input"].as_str().unwrap();
        for (locale, key) in [(Locale::En, "en"), (Locale::De, "de")] {
            let source = CountingStrings(input, Cell::new(0));
            let (draft, idle) = render_xlsx_cell_fields(&XlsxCellValue::SharedString(0), &source, None, locale);
            assert_eq!(draft, format!("'{input}"));
            assert_eq!(idle.as_deref(), case[key].as_str());
            assert_eq!(source.1.get(), 1);
        }
    }
    let source = CountingStrings("ordinary", Cell::new(0));
    assert_eq!(render_xlsx_cell_fields(&XlsxCellValue::SharedString(0), &source, None, Locale::En), ("ordinary".into(), None));
    assert_eq!(source.1.get(), 1);
}
