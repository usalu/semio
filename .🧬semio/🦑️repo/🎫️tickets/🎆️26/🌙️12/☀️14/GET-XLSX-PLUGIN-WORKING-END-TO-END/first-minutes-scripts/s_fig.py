exec(open("apply.py", encoding="utf-8").read())
V = I + "🧮️cell-grid/🖼️view/🟦️.tsx"
edit(V, 'className="flex min-h-0 min-w-0 flex-1 flex-col outline-none"\n          onKeyDown={onKeyDown}', 'className="isolate flex min-h-0 min-w-0 flex-1 flex-col outline-none"\n          onKeyDown={onKeyDown}')
FT = I + "🧮️cell-grid/🖼️figures/🟦️.ts"
edit(FT, "readonly editable: boolean; readonly items: readonly TableFigureRecordV1[]; readonly sparks: readonly TableSparkV1[] };", "readonly editable: boolean; readonly selected: number | null; readonly items: readonly TableFigureRecordV1[]; readonly sparks: readonly TableSparkV1[] };")
edit(FT, 'editable: list.editable === true, items:', 'editable: list.editable === true, selected: typeof list.selected === "number" ? list.selected : null, items:')
L = I + "🧮️cell-grid/🗽️figure-layer/🟦️.tsx"
edit(L, "  const rectOf = (figure: TableFigureRecordV1) =>", """  const held = list.items.find((figure) => figure.id === list.selected);
  useEffect(() => {
    if (!held) return;
    setSelected(held.id);
    reveal(tableFigureRectV1(held, rows, columns));
  }, [held?.id]);

  const rectOf = (figure: TableFigureRecordV1) =>""")
W_ = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits/📊️table/🖼️figures/🦀️.rs"
edit(W_, "    pub items: Vec<TableDrawing>,\n    pub sparks: Vec<TableSpark>,\n}", "    pub items: Vec<TableDrawing>,\n    pub sparks: Vec<TableSpark>,\n    /// 🎯️ The figure the window's panel holds; the grid marks it and brings it into view.\n    pub selected: Option<u32>,\n}")
edit(W_, '"editable": self.action.is_some(), "items": items', '"editable": self.action.is_some(), "selected": self.selected, "items": items')
G = X + "🖼️drawings/figures.rs"
edit(G, "TableDrawings { scope: sheet_id.to_string(), revision: revision.to_string(), action: action.map(str::to_string), items, sparks }\n}", """TableDrawings { scope: sheet_id.to_string(), revision: revision.to_string(), action: action.map(str::to_string), items, sparks, selected: None }
}

/// 🎯️ Marks the figure the panel holds and lists it even where the shown part does not reach it, so that the grid can bring it
/// into view.
pub fn select(drawn: &mut TableDrawings, document: &XlsxSnapshot, objects: &[DrawingObject], selected: u32, locale: Locale) {
    let Some(object) = objects.iter().find(|object| object.id == selected) else { return };
    drawn.selected = Some(object.id);
    if !drawn.items.iter().any(|item| item.id == object.id) {
        drawn.items.push(TableDrawing { id: object.id, name: object.name.clone(), description: object.description.clone(), anchor: anchor(object), content: content(document, object, locale) });
    }
}""")
edit(G, "items: Vec::new(), sparks: super::sparks::cells(document, sheet_id, rows, columns, locale) };", "items: Vec::new(), sparks: super::sparks::cells(document, sheet_id, rows, columns, locale), selected: None };")
M_ = X + "🎭️modes/✏️edit/🪟️windows/🪟️main/🦀️.rs"
edit(M_, "        drawings::chart_edit::preview(self.document, self.drawing_session, self.sheet_id, self.controls.locale, &mut drawn);\n", """        drawings::chart_edit::preview(self.document, self.drawing_session, self.sheet_id, self.controls.locale, &mut drawn);
        if let Some(session) = self.drawing_session.filter(|session| session.sheet == self.sheet_id) {
            drawings::figures::select(&mut drawn, self.document, &self.figures, session.selected, self.controls.locale);
        }
""")
D = X + "🖼️drawings/🦀️.rs"
edit(D, "data_region::xml::{child, read};", "data_region::xml::{child, elements, read};")
edit(D, """            let beside = pointer.selection.map_or(column, |area| i64::from(area.right) + 1);
            let anchor = Anchor { mode: "twoCell".into(), row, column: beside, to_row: row + 15, to_column: beside + 8, ..Default::default() };
""", """            let address = address()?;
            let (row, column) = chart_corner(filled_corner(snapshot, &address.part_path), pointer.selection);
            let anchor = Anchor { mode: "oneCell".into(), row, column, width: CHART_SIZE.0 * EMU, height: CHART_SIZE.1 * EMU, ..Default::default() };
""")
edit(D, "chart: Some(chart), ..mutation(address()?, \"insertChart\") }));", "chart: Some(chart), ..mutation(address, \"insertChart\") }));")
edit(D, "/// 🚦️ One action: what it writes and what the panel shows afterwards.\n", """/// 📐️ The size a new chart gets in pixels, as spreadsheet programs give it, and the columns of default width it covers.
pub const CHART_SIZE: (i64, i64) = (480, 288);
const CHART_COLUMNS: i64 = 8;
/// 🔭️ The columns of default width a window of ordinary width shows; a chart that would reach past them goes below the data.
const SEEN_COLUMNS: i64 = 18;

/// 🧱️ The zero-based last row and last column of the sheet that hold something; `None` for an empty sheet.
fn filled_corner(snapshot: &XlsxSnapshot, part: &str) -> Option<(i64, i64)> {
    let data = child(snapshot.xml_part(part)?.document.root.as_ref()?, "sheetData")?;
    elements(data, "row")
        .flat_map(|row| elements(row, "c"))
        .filter(|cell| child(cell, "v").is_some() || child(cell, "f").is_some() || child(cell, "is").is_some())
        .filter_map(|cell| parse_area(read(cell, "r")?))
        .map(|area| (i64::from(area.top) - 1, i64::from(area.left)))
        .reduce(|held, next| (held.0.max(next.0), held.1.max(next.1)))
}

/// 🧭️ The zero-based row and column of a new chart: right of the filled cells and the selection with one column between them, from
/// the selection's first row on; where that lies out of view, below them with one row between, from the selection's first column on.
pub fn chart_corner(filled: Option<(i64, i64)>, selection: Option<Area>) -> (i64, i64) {
    let (top, left, bottom, right) = selection.map_or((0, 0, -1, -1), |area| (i64::from(area.top) - 1, i64::from(area.left), i64::from(area.bottom) - 1, i64::from(area.right)));
    let (last_row, last_column) = filled.map_or((bottom, right), |(row, column)| (row.max(bottom), column.max(right)));
    let beside = if last_column < 0 { 0 } else { last_column + 2 };
    if beside + CHART_COLUMNS <= SEEN_COLUMNS { (top, beside) } else { (last_row + 2, left) }
}

/// 🚦️ One action: what it writes and what the panel shows afterwards.
""")
