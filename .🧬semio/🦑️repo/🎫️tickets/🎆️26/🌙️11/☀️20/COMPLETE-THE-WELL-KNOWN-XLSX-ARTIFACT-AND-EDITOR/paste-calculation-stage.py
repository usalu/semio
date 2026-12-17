from pathlib import Path
import hashlib,json,subprocess,sys
ticket=Path(sys.argv[1]); x=Path(sys.argv[2]); output=ticket/"🗑️generated/paste-calculation"
base=Path("/Users/ueli/.lv/o/3f08/st-agent-fe948b").resolve()/x/"🧬️schema/🧮️calculation"
def once(s,a,b):
    if s.count(a)!=1: raise RuntimeError(a)
    return s.replace(a,b)
files={
 "calc":"🦀️.rs", "cursor":"cursor.rs", "dependency":"dependency-chain.rs",
 "conditional":"📊️conditional-aggregate/🦀️.rs", "product":"✖️range-product/🦀️.rs",
 "arrays":"📋️array-calculation/🦀️.rs",
}
data={k:(base/n).read_text() for k,n in files.items()}
source=data.copy()
s=data["calc"]
s=once(s,"mod cursor;","mod cursor;\nmod cell_overlay;\npub use cell_overlay::XlsxCalculationCellEdit;\nuse cell_overlay::{CellMap, Coordinate, EditMap, WorksheetEdits};\nuse std::ops::Bound;")
s=once(s,"    before_cells: Vec<BTreeMap<(u32, u32), &'a XlsxCellValue>>,","    before_cells: Vec<CellMap<'a>>,\n    edits: Option<WorksheetEdits<'a>>,")
s=once(s,"arrays, refreshed, cells, before_cells, memo:","arrays, refreshed, cells, before_cells, edits: None, memo:")
a="self.cells[sheet].get(&(row, col)).copied()"; assert s.count(a)==4
s=s.replace(a,"self.stored_cell(sheet, row, col)")
s=once(s,"return match self.cells[sheet].get(&(row, col))","return match self.stored_cell(sheet, row, col)")
s=once(s,"Self::area_entries(&self.cells[sheet], (first_row, last_row), (first_col, last_col))","self.current_area_entries(sheet, (first_row, last_row), (first_col, last_col))")
a="Self::area_entries(&self.cells[sheet], rows, cols)";assert s.count(a)==2
s=s.replace(a,"self.current_area_entries(sheet, rows, cols)")
idx=s.index("    fn area_entries<'b>")
s=s[:idx]+"""    fn current_table(&self, sheet: usize) -> (&CellMap<'a>, Option<&EditMap<'a>>) {
        match &self.edits {
            Some(edits) => (&self.before_cells[sheet], edits.get(&sheet)),
            None => (&self.cells[sheet], None),
        }
    }

    fn stored_cell(&self, sheet: usize, row: u32, col: u32) -> Option<&'a XlsxCellValue> {
        let (original, edits) = self.current_table(sheet);
        cell_overlay::value_at(original, edits, (row, col))
    }

    fn current_entries<'b>(&'b self, sheet: usize, bounds: (Bound<Coordinate>, Bound<Coordinate>))
        -> impl Iterator<Item = (Coordinate, Option<&'a XlsxCellValue>)> + 'b {
        let (original, edits) = self.current_table(sheet);
        cell_overlay::merge(original, edits, bounds)
    }

    fn current_area_entries(&self, sheet: usize, rows: (u32, u32), cols: (u32, u32))
        -> impl Iterator<Item = (Coordinate, &'a XlsxCellValue)> + use<'_, 'a> {
        self.current_entries(sheet, (Bound::Included((rows.0, cols.0)), Bound::Included((rows.1, cols.1))))
            .filter_map(move |((row, col), value)| {
                value.filter(|_| (cols.0..=cols.1).contains(&col)).map(|value| ((row, col), value))
            })
    }

"""+s[idx:]
data["calc"]=s
s=data["cursor"]
s=once(s,"use super::*;","""use super::*;

struct CellEdits<'a> {
    ordered: &'a [XlsxCalculationCellEdit<'a>],
    indexed: WorksheetEdits<'a>,
    next: usize,
    invalid: Option<usize>,
}""")
s=once(s,"    previous: bool,","    sparse: Option<CellEdits<'a>>,\n    previous: bool,")
s=once(s,"cells: Vec::new(), previous: true","cells: Vec::new(), sparse: None, previous: true")
idx=s.index("    /// ⏭ Indexes at most one cell")
s=s[:idx]+"""    /// 🧩 Shares the original cell index and applies the accepted edits in their provided order.
    pub fn with_cell_edits(original: &'a XlsxWorkbook, ordered: &'a [XlsxCalculationCellEdit<'a>]) -> Self {
        let mut index = Self::new(original, original);
        index.sparse = Some(CellEdits { ordered, indexed: BTreeMap::new(), next: 0, invalid: None });
        index
    }

    /// 🚧 Identifies an edit that could not be applied to the logical workbook.
    pub fn invalid_edit(&self) -> Option<usize> {
        self.sparse.as_ref().and_then(|edits| edits.invalid)
    }

"""+s[idx:]
s=once(s,"        let book = if self.previous","""        if let Some(edits) = self.sparse.as_mut().filter(|_| !self.previous) {
            if edits.invalid.is_some() { return true; }
            let Some(edit) = edits.ordered.get(edits.next) else { return true; };
            if edit.sheet >= self.before.sheets.len() || !(1..=XLSX_MAX_ROW).contains(&edit.row) || edit.column > XLSX_MAX_COLUMN {
                edits.invalid = Some(edits.next);
                return true;
            }
            edits.indexed.entry(edit.sheet).or_default().insert((edit.row, edit.column), edit.value);
            edits.next += 1;
            return false;
        }
        let book = if self.previous""")
s=once(s,"pub fn is_complete(&self) -> bool { !self.previous && self.sheet == self.workbook.sheets.len() }","""pub fn is_complete(&self) -> bool {
        !self.previous && self.sparse.as_ref().map_or_else(
            || self.sheet == self.workbook.sheets.len(),
            |edits| edits.invalid.is_some() || edits.next == edits.ordered.len(),
        )
    }""")
s=once(s,"    group: usize,","    group: usize,\n    last_position: Option<Coordinate>,")
s=once(s,"if !index.is_complete() {","if !index.is_complete() || index.invalid_edit().is_some() {")
s=once(s,"cells: index.cells, before_cells: index.before_cells, memo:","cells: index.cells, before_cells: index.before_cells, edits: index.sparse.map(|edits| edits.indexed), memo:")
s=once(s,"sheet: 0, cell: 0, group: 0 })","sheet: 0, cell: 0, group: 0, last_position: None })")
idx=s.index("        let Some(cell) = sheet.cells.get(self.cell)")
end=s.index("        let (computed, incomplete)",idx)
s=s[:idx]+"""        let (row, col, value) = if self.calc.edits.is_some() {
            let start = self.last_position.map_or(Bound::Unbounded, Bound::Excluded);
            let next = self.calc.current_entries(self.sheet, (start, Bound::Unbounded)).next();
            let Some(((row, col), value)) = next else {
                self.sheet += 1;
                self.last_position = None;
                return XlsxCalculationStep::Skipped;
            };
            self.last_position = Some((row, col));
            (row, col, value)
        } else {
            let Some(cell) = sheet.cells.get(self.cell) else {
                self.sheet += 1;
                self.cell = 0;
                return XlsxCalculationStep::Skipped;
            };
            self.cell += 1;
            (cell.row, cell.col, Some(&cell.value))
        };
        let Some(XlsxCellValue::Formula { expr, cached }) = value else { return XlsxCalculationStep::Skipped; };
        if self.calc.array_at(self.sheet, row, col).is_some() { return XlsxCalculationStep::Skipped; }
"""+s[end:]
idx=s.index("        let (computed, incomplete)")
s=s[:idx]+s[idx:].replace("cell.row, cell.col","row, col").replace("row: cell.row, col: cell.col,","row, col,")
data["cursor"]=s
data["dependency"]=once(data["dependency"],"self.cells[sheet].get(&(row, col)).copied()","self.stored_cell(sheet, row, col)")
s=data["conditional"]
s=once(s,"Self::area_entries(&self.cells[values.first_sheet], values.rows, values.cols)","self.current_area_entries(values.first_sheet, values.rows, values.cols)")
s=once(s,"self.cells[area.first_sheet].get(&position).copied()","self.stored_cell(area.first_sheet, position.0, position.1)")
s=once(s,"Self::area_entries(&self.cells[area.first_sheet], area.rows, area.cols)","self.current_area_entries(area.first_sheet, area.rows, area.cols)")
data["conditional"]=s
data["product"]=once(data["product"],"Self::area_entries(&self.cells[area.first_sheet], area.rows, area.cols)","self.current_area_entries(area.first_sheet, area.rows, area.cols)")
s=data["arrays"]
s=once(s,"    let anchor = workbook.sheets[home].cells.iter().find(|cell| cell.row == target.first_row && cell.col == target.first_col)?;\n    let XlsxCellValue::Formula { expr, .. } = &anchor.value else { return None };","""    let anchor = if calc.edits.is_some() {
        calc.stored_cell(home, target.first_row, target.first_col)?
    } else {
        &workbook.sheets[home].cells.iter().find(|cell| cell.row == target.first_row && cell.col == target.first_col)?.value
    };
    let XlsxCellValue::Formula { expr, .. } = anchor else { return None };""")
data["arrays"]=s
rustfmt=subprocess.check_output(["rustup","which","rustfmt"],text=True).strip()
files["cell-overlay"]="cell_overlay.rs"
data["cell-overlay"]=(output/"cell-overlay.rs").read_text()
manifest={}
for key,s in data.items():
    f=base/files[key]
    subprocess.run([rustfmt,"--edition","2024","--emit","stdout","--config","skip_children=true"],input=s,text=True,stdout=subprocess.DEVNULL,check=True)
    (output/(key+".candidate")).write_text(s)
    if key in source: (output/(key+".preimage")).write_text(source[key])
    manifest[key]={"path":str(f),"preimage":hashlib.sha256(source[key].encode()).hexdigest() if key in source else None,"sha256":hashlib.sha256(s.encode()).hexdigest()}
(output/"candidate-sources.json").write_text(json.dumps(manifest,indent=2,ensure_ascii=False)+"\n")
print("seven sparse calculation files parsed against the current isolated base")
