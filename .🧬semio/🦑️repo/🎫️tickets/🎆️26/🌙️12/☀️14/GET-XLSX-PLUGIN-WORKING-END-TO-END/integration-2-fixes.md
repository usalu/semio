# Fixes for `Z/integration-2` (found while reviewing it for integration-3)

Apply each entry to `Z/integration-2/tree/<file>`, in order. Every "old" text occurs exactly once when its turn comes. All are already applied in `Z/integration-3`. None was compiled.

## 1. `copy` uses `shown` before it is declared (E0425): the array loop now follows the visible rows

File: `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/📋️clipboard/🦀️.rs`

Old:

```rust
    let mut arrays = Vec::new();
    for group in array_formula_groups(sheet.source().1).map_err(invalid)? {
        if range.top > group.last_row || range.bottom < group.first_row || range.left > group.last_col || range.right < group.first_col { continue; }
        if !range.contains(group.first_row, group.first_col) || !range.contains(group.last_row, group.last_col) {
            return Err(ClipboardError::Refused(Fault::new(semio_plugin::FaultOrigin::App, ARRAY_COPY_RANGE_REQUIRED, ARRAY_COPY_RANGE_REQUIRED_EN)));
        }
        let Some(XlsxCellValue::Formula { expr, .. }) = cells.get(&(group.first_row, group.first_col)).copied() else { return Err(invalid("array formula anchor is missing")); };
        let (Ok(top), Ok(bottom)) = (shown.binary_search(&group.first_row), shown.binary_search(&group.last_row)) else {
            return Err(ClipboardError::Refused(Fault::new(semio_plugin::FaultOrigin::App, ARRAY_COPY_RANGE_REQUIRED, ARRAY_COPY_RANGE_REQUIRED_EN)));
        };
        if bottom - top != (group.last_row - group.first_row) as usize {
            return Err(ClipboardError::Refused(Fault::new(semio_plugin::FaultOrigin::App, ARRAY_COPY_RANGE_REQUIRED, ARRAY_COPY_RANGE_REQUIRED_EN)));
        }
        arrays.push(serde_json::json!({ "top": top, "left": group.first_col - range.left, "bottom": bottom, "right": group.last_col - range.left, "formula": expr }));
    }
    let empty = XlsxCellValue::Empty;
    let filtered = row_visibility(snapshot, sheet.source().0).filtered;
    let shown: Vec<u32> = (range.top..=range.bottom).filter(|row| !filtered.contains(row)).collect();
    if shown.is_empty() {
        return Err(ClipboardError::EmptySelection);
    }

```

New:

```rust
    let empty = XlsxCellValue::Empty;
    let filtered = row_visibility(snapshot, sheet.source().0).filtered;
    let shown: Vec<u32> = (range.top..=range.bottom).filter(|row| !filtered.contains(row)).collect();
    if shown.is_empty() {
        return Err(ClipboardError::EmptySelection);
    }
    let mut arrays = Vec::new();
    for group in array_formula_groups(sheet.source().1).map_err(invalid)? {
        if range.top > group.last_row || range.bottom < group.first_row || range.left > group.last_col || range.right < group.first_col { continue; }
        if !range.contains(group.first_row, group.first_col) || !range.contains(group.last_row, group.last_col) {
            return Err(ClipboardError::Refused(Fault::new(semio_plugin::FaultOrigin::App, ARRAY_COPY_RANGE_REQUIRED, ARRAY_COPY_RANGE_REQUIRED_EN)));
        }
        let Some(XlsxCellValue::Formula { expr, .. }) = cells.get(&(group.first_row, group.first_col)).copied() else { return Err(invalid("array formula anchor is missing")); };
        let (Ok(top), Ok(bottom)) = (shown.binary_search(&group.first_row), shown.binary_search(&group.last_row)) else {
            return Err(ClipboardError::Refused(Fault::new(semio_plugin::FaultOrigin::App, ARRAY_COPY_RANGE_REQUIRED, ARRAY_COPY_RANGE_REQUIRED_EN)));
        };
        if bottom - top != (group.last_row - group.first_row) as usize {
            return Err(ClipboardError::Refused(Fault::new(semio_plugin::FaultOrigin::App, ARRAY_COPY_RANGE_REQUIRED, ARRAY_COPY_RANGE_REQUIRED_EN)));
        }
        arrays.push(serde_json::json!({ "top": top, "left": group.first_col - range.left, "bottom": bottom, "right": group.last_col - range.left, "formula": expr }));
    }

```
