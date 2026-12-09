# 📐️ XLSX Scope Reclassification

Inputs: [inventory](xlsx-ui-inventory.md) and [framework API](framework-scope-api.md).

| Element | Before | After | Why |
| --- | --- | --- | --- |
| `set-cell`, `set-array-formula` | Table window actions | App commands (`ActionKind::Mutation`, category `document`, `in_palette(false)`), still bound from each grid cell | They change the workbook that every window shows |
| `create-array-formula` | Table window action plus a free-text `B2:B4 =…` line | App command that takes the selected cell range and a formula | Document effect; the range is now picked, not typed |
| Edit mode tools | None | `selectCells` (`v`, default) and `arrayFormula` (`a`) as mode-wide `ToolDefinition`s | Interactive tools that apply in every grid |
| Array input line | Always present on each grid | Present only while `arrayFormula` is active; it targets the selected rectangle in the displayed sheet and accepts only `=formula` | Interactive, so no typed ranges |
| Worksheet add, rename, move and remove | App commands with typed names | The same app commands, invoked from navigator rows with the row's identity bound (inline rename, drag or move to reorder, remove, add) | Interactive and fast |
| `set-worksheet-pin` | Window action plus measure | Window option: measure `xlsx-displayed-worksheet` writes `WorksheetPinOwner` (one window) | A setting of exactly one window |
| Navigator selection (`worksheets`) | Interaction | App-wide sheet focus that unpinned grids follow | Multi-window by design |
| `cells` selection (`broadcast: true`) | Interaction | Kept app-wide: cell IDs carry the relationship ID, so grids on the same sheet share it | It is the selection that app tools operate on |
| Details window | Tree editor plus Source editor | Two window kinds: Details (tree) and Source (raw XML with Apply and Discard) | Each window has one purpose |
| Activity | App panel | Unchanged (app-wide progress and cancellation) | — |
